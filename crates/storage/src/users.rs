use super::*;

/// How long after a refresh token was rotated the same token may be presented again without it
/// counting as theft: the other tab of the same browser, a retry, a request that crossed the first.
const ROTATION_GRACE_SECONDS: i64 = 30;

/// A refresh token's user, expiry, revocation time, revocation reason and rotation time.
type RefreshRow = (String, String, Option<String>, Option<String>, Option<String>);

/// What presenting a refresh token came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RefreshOutcome {
    /// The token was good and is used up; the user it belongs to. A new one is to be issued.
    Rotated(String),
    /// Unknown, expired or revoked. A revoked one that was not rotated moments ago is reuse: every
    /// refresh token of its user has been revoked.
    Refused,
    /// The token was rotated less than 30 seconds ago (or while this request was being served), most
    /// likely by another tab of the same browser. Nothing is revoked; the caller should try again
    /// with the cookie it now holds.
    JustRotated,
}

impl StorageEngine {
    /// Ends every session of every user (access tokens stop being accepted,
    /// refresh tokens are revoked). Returns how many accounts were affected.
    pub async fn end_all_sessions(&self) -> Result<u64> {
        let mut tx = self.db.begin().await?;
        let accounts = tx
            .query("UPDATE users SET session_version = session_version + 1")
            .execute()
            .await?;
        tx.query("UPDATE refresh_tokens SET revoked_at = ?1 WHERE revoked_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        tx.commit().await?;
        Ok(accounts)
    }

    pub async fn create_user(&self, email: &str, display_name: &str, password_hash: &str) -> Result<SharedUser> {
        let id = Uuid::new_v4().to_string();
        let now = Utc::now().to_rfc3339();
        let email = normalize_new_email(email)?;

        self.db
            .write("INSERT INTO users (id, email, display_name, password_hash, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
            .bind(&id)
            .bind(&email)
            .bind(display_name.trim())
            .bind(password_hash)
            .bind(&now)
            .bind(&now)
            .execute()
            .await?;

        Ok(SharedUser {
            id,
            email: Some(email),
            display_name: display_name.trim().to_owned(),
        })
    }

    pub async fn find_user_for_auth(&self, email: &str) -> Result<Option<StoredUser>> {
        let email = normalize_email(email)?;
        let row = self
            .db
            .read("SELECT id, email, display_name, password_hash FROM users WHERE email = ?1")
            .bind(email)
            .fetch_optional()
            .await?;

        Ok(row
            .map(|row| UserRow::from_row(&row))
            .transpose()?
            .map(StoredUser::from))
    }

    pub async fn find_user(&self, user_id: &str) -> Result<Option<SharedUser>> {
        let row = self
            .db
            .read("SELECT id, email, display_name, password_hash FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?;

        Ok(row
            .map(|row| UserRow::from_row(&row))
            .transpose()?
            .map(|row| StoredUser::from(row).user))
    }

    pub async fn find_user_by_email(&self, email: &str) -> Result<Option<SharedUser>> {
        let email = normalize_email(email)?;
        let row = self
            .db
            .read("SELECT id, email, display_name, password_hash FROM users WHERE email = ?1")
            .bind(email)
            .fetch_optional()
            .await?;
        Ok(row
            .map(|row| UserRow::from_row(&row))
            .transpose()?
            .map(|row| StoredUser::from(row).user))
    }

    pub async fn get_user_profile(&self, user_id: &str) -> Result<Option<UserProfile>> {
        let row = self
            .db
            .read("SELECT id, email, display_name, created_at, updated_at, last_connected_at FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?;
        Ok(row
            .map(|row| UserProfileRow::from_row(&row))
            .transpose()?
            .map(UserProfile::from))
    }

    /// Stores (or replaces) the user's profile picture. The caller has already
    /// validated the image.
    pub async fn set_user_avatar(&self, user_id: &str, content_type: &str, data: &[u8]) -> Result<()> {
        self.db
            .write("INSERT INTO user_avatars (user_id, content_type, data, updated_at) VALUES (?1, ?2, ?3, ?4) ON CONFLICT(user_id) DO UPDATE SET content_type = excluded.content_type, data = excluded.data, updated_at = excluded.updated_at")
            .bind(user_id)
            .bind(content_type)
            .bind(data)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(())
    }

    /// The user's profile picture as `(content type, bytes)`, if they have one.
    pub async fn get_user_avatar(&self, user_id: &str) -> Result<Option<(String, Vec<u8>)>> {
        let row = self
            .db
            .read("SELECT content_type, data FROM user_avatars WHERE user_id = ?1")
            .bind(user_id)
            .fetch_optional()
            .await?;
        Ok(row
            .map(|row| Ok::<_, sqlx::Error>((row.get(0)?, row.get(1)?)))
            .transpose()?)
    }

    pub async fn delete_user_avatar(&self, user_id: &str) -> Result<()> {
        self.db
            .write("DELETE FROM user_avatars WHERE user_id = ?1")
            .bind(user_id)
            .execute()
            .await?;
        Ok(())
    }

    /// Whether `viewer` may see `target`'s picture: themselves, or someone who
    /// shares an organization or a workspace with them.
    pub async fn users_share_a_group(&self, viewer: &str, target: &str) -> Result<bool> {
        let shared: i64 = self
            .db
            .read("SELECT CAST(CASE WHEN EXISTS (SELECT 1 FROM organization_memberships a JOIN organization_memberships b ON b.organization_id = a.organization_id WHERE a.user_id = ?1 AND b.user_id = ?2) OR EXISTS (SELECT 1 FROM workspace_memberships a JOIN workspace_memberships b ON b.workspace_id = a.workspace_id WHERE a.user_id = ?1 AND b.user_id = ?2 AND (a.expires_at IS NULL OR a.expires_at > ?3) AND (b.expires_at IS NULL OR b.expires_at > ?3)) THEN 1 ELSE 0 END AS BIGINT)")
            .bind(viewer)
            .bind(target)
            .bind(Utc::now().to_rfc3339())
            .scalar()
            .await?;
        Ok(shared != 0)
    }

    pub async fn update_user_display_name(&self, user_id: &str, display_name: &str) -> Result<SharedUser> {
        let display_name = require_name(display_name, "Display name")?;
        let now = Utc::now().to_rfc3339();
        let changed = self
            .db
            .write("UPDATE users SET display_name = ?1, updated_at = ?2 WHERE id = ?3")
            .bind(&display_name)
            .bind(now)
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("User was not found.");
        }
        self.find_user(user_id)
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("User was not found."))
    }

    /// A person's IANA time zone (V0.11.423), or `None` while they have none.
    pub async fn user_time_zone(&self, user_id: &str) -> Result<Option<String>> {
        Ok(self
            .db
            .read("SELECT time_zone FROM users WHERE id = ?1")
            .bind(user_id)
            .scalar_optional::<Option<String>>()
            .await?
            .flatten())
    }

    /// Sets a person's time zone; with `only_if_unset`, only while they have none (the browser's zone at sign-in).
    /// The caller checks the name.
    pub async fn set_user_time_zone(&self, user_id: &str, time_zone: &str, only_if_unset: bool) -> Result<()> {
        let sql = if only_if_unset {
            "UPDATE users SET time_zone = ?1 WHERE id = ?2 AND time_zone IS NULL"
        } else {
            "UPDATE users SET time_zone = ?1 WHERE id = ?2"
        };
        self.db.write(sql).bind(time_zone).bind(user_id).execute().await?;
        Ok(())
    }

    pub async fn update_user_password(&self, user_id: &str, password_hash: &str) -> Result<()> {
        let changed = self
            .db
            .write("UPDATE users SET password_hash = ?1, updated_at = ?2 WHERE id = ?3")
            .bind(password_hash)
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        if changed == 0 {
            repomemo_domain::bail_not_found!("User was not found.");
        }
        Ok(())
    }

    /// Issues a new opaque refresh token for the user and returns the raw value (only its hash is stored).
    pub async fn create_refresh_token(&self, user_id: &str, ttl_days: i64) -> Result<String> {
        let raw = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
        let now = Utc::now();
        self.db
            .write("INSERT INTO refresh_tokens (token_hash, user_id, created_at, expires_at) VALUES (?1, ?2, ?3, ?4)")
            .bind(hash_refresh_token(&raw))
            .bind(user_id)
            .bind(now.to_rfc3339())
            .bind((now + chrono::Duration::days(ttl_days)).to_rfc3339())
            .execute()
            .await?;
        Ok(raw)
    }

    /// Consumes a refresh token: its user when it is good, otherwise why not (see [`RefreshOutcome`]).
    /// Presenting a token that was revoked for any reason but a rotation less than 30 seconds ago is
    /// reuse, and revokes every refresh token of that user. When the token had been rotated, someone holds
    /// a copy of it, so the session version moves on too and every access token already issued stops working
    /// (V0.11.243).
    pub async fn consume_refresh_token(&self, raw: &str) -> Result<RefreshOutcome> {
        let hash = hash_refresh_token(raw);
        let now = Utc::now();
        let row = self
            .db
            .read("SELECT user_id, expires_at, revoked_at, revoked_reason, replaced_at FROM refresh_tokens WHERE token_hash = ?1")
            .bind(&hash)
            .fetch_optional()
            .await?;
        let row: Option<RefreshRow> = row
            .map(|row| Ok::<_, sqlx::Error>((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)))
            .transpose()?;
        let Some((user_id, expires_at, revoked_at, revoked_reason, replaced_at)) = row else {
            return Ok(RefreshOutcome::Refused);
        };
        if revoked_at.is_some() {
            // A session its owner ended (V0.11.37): that device is signed out, and the others stay.
            if revoked_reason.as_deref() == Some("ended") {
                return Ok(RefreshOutcome::Refused);
            }
            let recent = (now - chrono::Duration::seconds(ROTATION_GRACE_SECONDS)).to_rfc3339();
            let just_rotated = revoked_reason.as_deref() == Some("rotated")
                && replaced_at.as_deref().is_some_and(|at| at >= recent.as_str());
            if just_rotated {
                return Ok(RefreshOutcome::JustRotated);
            }
            if revoked_reason.as_deref() == Some("rotated") {
                // Once for each copied token: marked first, so presenting it again signs nobody out a second time.
                let marked = self
                    .db
                    .write("UPDATE refresh_tokens SET revoked_reason = 'reuse' WHERE token_hash = ?1 AND revoked_reason = 'rotated'")
                    .bind(&hash)
                    .execute()
                    .await?;
                if marked > 0 {
                    self.db
                        .write("UPDATE users SET session_version = session_version + 1 WHERE id = ?1")
                        .bind(&user_id)
                        .execute()
                        .await?;
                }
            }
            self.revoke_user_refresh_tokens(&user_id, "reuse").await?;
            return Ok(RefreshOutcome::Refused);
        }
        // Conditional update makes concurrent rotation of the same token race-safe: the request that
        // loses it was presented the same token a moment after the winner, which is the grace case.
        let rotated_at = now.to_rfc3339();
        let changed = self
            .db
            .write("UPDATE refresh_tokens SET revoked_at = ?1, revoked_reason = 'rotated', replaced_at = ?1 WHERE token_hash = ?2 AND revoked_at IS NULL")
            .bind(&rotated_at)
            .bind(&hash)
            .execute()
            .await?;
        if changed == 0 {
            return Ok(RefreshOutcome::JustRotated);
        }
        if expires_at < rotated_at {
            return Ok(RefreshOutcome::Refused);
        }
        Ok(RefreshOutcome::Rotated(user_id))
    }

    /// The user a refresh token belongs to while it is still usable, without
    /// using it up. For telling the account's own device apart at sign-in.
    pub async fn refresh_token_user(&self, raw: &str) -> Result<Option<String>> {
        let now = Utc::now().to_rfc3339();
        Ok(self
            .db
            .read("SELECT user_id FROM refresh_tokens WHERE token_hash = ?1 AND revoked_at IS NULL AND expires_at > ?2")
            .bind(hash_refresh_token(raw))
            .bind(now)
            .scalar_optional()
            .await?)
    }

    pub async fn revoke_refresh_token(&self, raw: &str) -> Result<()> {
        self.db
            .write("UPDATE refresh_tokens SET revoked_at = ?1, revoked_reason = 'signed_out' WHERE token_hash = ?2 AND revoked_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(hash_refresh_token(raw))
            .execute()
            .await?;
        Ok(())
    }

    /// Revokes every refresh token of a user that is still usable, noting why (`reuse`, `ended`, …).
    pub async fn revoke_user_refresh_tokens(&self, user_id: &str, reason: &str) -> Result<()> {
        self.db
            .write("UPDATE refresh_tokens SET revoked_at = ?1, revoked_reason = ?3 WHERE user_id = ?2 AND revoked_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .bind(reason)
            .execute()
            .await?;
        Ok(())
    }

    /// The version stamped on the user's access tokens, or `None` when the
    /// user no longer exists or is deactivated.
    pub async fn user_session_version(&self, user_id: &str) -> Result<Option<i64>> {
        Ok(self
            .db
            .read("SELECT session_version FROM users WHERE id = ?1 AND deactivated_at IS NULL")
            .bind(user_id)
            .scalar_optional()
            .await?)
    }

    /// Ends every session of a user: access tokens issued so far stop being
    /// accepted and every refresh token is revoked. Returns the new session
    /// version, to stamp on a session issued right after.
    pub async fn end_user_sessions(&self, user_id: &str) -> Result<i64> {
        let mut tx = self.db.begin().await?;
        let version = tx
            .query("UPDATE users SET session_version = session_version + 1 WHERE id = ?1 RETURNING session_version")
            .bind(user_id)
            .scalar_optional::<i64>()
            .await?
            .ok_or_else(|| repomemo_domain::not_found!("User was not found."))?;
        tx.query("UPDATE refresh_tokens SET revoked_at = ?1, revoked_reason = 'ended' WHERE user_id = ?2 AND revoked_at IS NULL")
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        tx.commit().await?;
        Ok(version)
    }

    pub async fn count_users(&self) -> Result<i64> {
        Ok(self.db.read("SELECT COUNT(*) FROM users").scalar().await?)
    }

    /// The sessions of an account that can still be renewed, newest first (V0.11.37): an id for ending one, when it was last
    /// renewed, when it lapses, and whether it is the one `current` (a refresh token) belongs to.
    pub async fn list_refresh_sessions(
        &self,
        user_id: &str,
        current: Option<&str>,
    ) -> Result<Vec<(i64, String, String, bool)>> {
        let current_hash = current.map(hash_refresh_token).unwrap_or_default();
        let id = dialect::row_number(self.db.backend(), "token_hash");
        let rows = self
            .db
            .read(format!(
                "SELECT {id}, created_at, expires_at, CAST(CASE WHEN token_hash = ?3 THEN 1 ELSE 0 END AS BIGINT) FROM refresh_tokens WHERE user_id = ?1 AND revoked_at IS NULL AND expires_at > ?2 ORDER BY created_at DESC"
            ))
            .bind(user_id)
            .bind(Utc::now().to_rfc3339())
            .bind(current_hash)
            .fetch_all()
            .await?;
        rows.iter()
            .map(|row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get::<i64>(3)? != 0)))
            .collect()
    }

    /// Ends one session of this account; `false` when the account has no such live session, another account's included.
    pub async fn end_refresh_session(&self, user_id: &str, session_id: i64) -> Result<bool> {
        let id = dialect::row_number(self.db.backend(), "token_hash");
        Ok(self
            .db
            .write(format!(
                "UPDATE refresh_tokens SET revoked_at = ?1, revoked_reason = 'ended' WHERE {id} = ?2 AND user_id = ?3 AND revoked_at IS NULL"
            ))
            .bind(Utc::now().to_rfc3339())
            .bind(session_id)
            .bind(user_id)
            .execute()
            .await?
            == 1)
    }

    /// Deletes refresh tokens that expired before `cutoff`. Revoked tokens are
    /// kept until they expire, because presenting one again is how a stolen
    /// token is detected.
    pub async fn purge_expired_refresh_tokens(&self, cutoff: &str) -> Result<u64> {
        Ok(self
            .db
            .write("DELETE FROM refresh_tokens WHERE expires_at < ?1")
            .bind(cutoff)
            .execute()
            .await?)
    }

    pub async fn touch_user_connection(&self, user_id: &str) -> Result<()> {
        self.db
            .write("UPDATE users SET last_connected_at = ?1 WHERE id = ?2")
            .bind(Utc::now().to_rfc3339())
            .bind(user_id)
            .execute()
            .await?;
        Ok(())
    }
}
