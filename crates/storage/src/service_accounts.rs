//! Accounts for programs (V0.12.179): a member of workspaces like any other, that works only through its tokens. Its address says
//! what it is, so nothing that reads accounts has to know of a new field.

use crate::*;

/// What its name ends with, so that it shows as a program wherever a name does.
const NAMED: &str = " (program)";

impl StorageEngine {
    /// Makes an account with no password, under an address nobody can have.
    pub async fn create_service_account(&self, name: &str) -> Result<SharedUser> {
        let name = helpers::require_title(name, "Name")?;
        if name.chars().count() > repomemo_domain::limits::SHORT_NAME_CHARS {
            repomemo_domain::bail_invalid!("The name of a program can have 80 characters.");
        }
        let id = Uuid::new_v4().to_string();
        let words: Vec<String> = name
            .to_ascii_lowercase()
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        let email = format!("{}-{}{SERVICE_ADDRESS_SUFFIX}", words.join("-"), &id[..8]);
        let email = email.trim_start_matches('-').to_owned();
        let display_name = format!("{name}{NAMED}");
        // `!` is the hash of no password.
        self.db
            .write(
                "INSERT INTO users (id, email, display_name, password_hash, created_at, updated_at) \
                 VALUES (?1, ?2, ?3, '!', ?4, ?4)",
            )
            .bind(&id)
            .bind(&email)
            .bind(&display_name)
            .bind(Utc::now().to_rfc3339())
            .execute()
            .await?;
        Ok(SharedUser {
            id,
            email: Some(email),
            display_name,
        })
    }

    /// Refuses what a program's account cannot have: a role on the server, or a way to get a password.
    pub(crate) async fn refuse_service_account(&self, user_id: &str) -> Result<()> {
        let email: Option<String> = self
            .db
            .read("SELECT email FROM users WHERE id = ?1")
            .bind(user_id)
            .scalar_optional()
            .await?;
        if email.is_some_and(|email| is_service_address(&email)) {
            repomemo_domain::bail_invalid!(
                "This account is for a program: it has no password and cannot administer the server."
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    crate::tests_postgres::on_both! {
        async fn a_program_has_an_account_without_a_password_or_a_role_on_the_server(storage) {
            let program = storage.create_service_account("Nightly import").await.unwrap();
            assert_eq!(program.display_name, "Nightly import (program)");
            let address = program.email.unwrap();
            assert!(address.starts_with("nightly-import-") && is_service_address(&address), "{address}");
            assert!(storage.create_service_account("\u{5bfc}\u{5165}").await.is_ok());
            assert!(storage.create_service_account(" ").await.is_err());
            assert!(storage.set_system_admin(&program.id, true).await.is_err());
            assert!(storage.set_app_admin(&program.id, true).await.is_err());
            assert!(storage.set_cairn_admin(&program.id, true).await.is_err());
            assert!(storage.create_password_reset(&program.id, &program.id, 1).await.is_err());
            // Nobody takes such an address.
            assert!(storage.create_user("me@service.invalid", "Me", "hash").await.is_err());
        }
    }
}
