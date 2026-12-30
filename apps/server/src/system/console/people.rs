//! The commands about accounts and personal access tokens.

use super::*;

/// `users list`.
pub(super) async fn users_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state, subject, spec, ..
    } = run;
    let (_, Json(users)) =
        crate::system::list_users(subject.clone(), State(state.clone()), Query(crate::ListPage::default())).await?;
    let summary = format!("{} account(s).", users.len());
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &[
                "email",
                "display_name",
                "is_system_admin",
                "is_app_admin",
                "is_cairn_admin",
                "two_step",
                "active_sessions",
                "deactivated_at",
                "last_connected_at",
                "id",
            ],
        },
        to_json(users)?,
    ))
}

/// `users cairn-admin`.
pub(super) async fn users_cairn_admin(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let enabled = match arguments[1].to_lowercase().as_str() {
        "on" => true,
        "off" => false,
        other => {
            return Err(ApiError::bad_request(format!(
                "users cairn-admin takes on or off, not {other}."
            )))
        }
    };
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(
            spec,
            if enabled {
                format!("Would make {name} a CAIRN administrator: they could administer CAIRN's models, limits and settings, not the server.")
            } else {
                format!("Would remove {name} from the CAIRN administrators. System administrators stay CAIRN administrators by right.")
            },
        ));
    }
    crate::system::set_cairn_admin(
        as_session(subject.clone())?,
        State(state.clone()),
        Path(user.id),
        Json(crate::system::SystemAdminRequest { enabled }),
    )
    .await?;
    Ok(applied(
        spec,
        if enabled {
            format!("Made {name} a CAIRN administrator.")
        } else {
            format!("Removed {name} from the CAIRN administrators.")
        },
        View::Text,
        Value::Null,
    ))
}

/// `users reset-link`.
pub(super) async fn users_reset_link(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would create a one-time link, valid for 24 hours, for {name} to choose a new password."),
        ));
    }
    let issued =
        crate::access::issue_password_reset(as_session(subject.clone())?, State(state.clone()), Path(user.id)).await?;
    let issued = to_json(issued.1 .0)?;
    Ok(applied(
        spec,
        format!(
            "Reset link for {name}, valid until {}: {}  (add your web address in front of it, and pass it on yourself).",
            issued["expires_at"].as_str().unwrap_or("-"),
            issued["path"].as_str().unwrap_or("-")
        ),
        View::Text,
        issued,
    ))
}

/// `tokens list`.
pub(super) async fn tokens_list(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        line,
        ..
    } = run;
    let owner = match line.flag("user") {
        Some(email) => {
            crate::system::require_full_system_admin(subject)?;
            find_account(state, &email).await?.id
        }
        None => subject.user_id.clone(),
    };
    let tokens = state
        .storage
        .list_personal_tokens(&owner)
        .await
        .map_err(map_storage_error)?;
    let summary = format!("{} personal access token(s).", tokens.len());
    Ok(answer(
        spec,
        summary,
        View::Table {
            columns: &["name", "scope", "prefix", "created_at", "expires_at", "last_used_at"],
        },
        to_json(tokens)?,
    ))
}

/// `users unlock`.
pub(super) async fn users_unlock(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(spec, format!("Would lift every sign-in lockout of {name}.")));
    }
    let cleared = crate::system::unlock_user(subject.clone(), State(state.clone()), Path(user.id))
        .await?
        .0;
    Ok(applied(
        spec,
        format!("Lifted {} lockout(s) of {name}.", cleared["cleared"]),
        View::Text,
        cleared,
    ))
}

/// `users signout`.
pub(super) async fn users_signout(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    let yourself = if user.id == subject.user_id {
        " This includes you, on this device too."
    } else {
        ""
    };
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would sign {name} out of every device.{yourself}"),
        ));
    }
    crate::system::end_user_sessions(subject.clone(), State(state.clone()), Path(user.id)).await?;
    Ok(applied(
        spec,
        format!("Signed {name} out of every device."),
        View::Text,
        Value::Null,
    ))
}

/// `users deactivate`.
pub(super) async fn users_deactivate(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would deactivate {name}: they could no longer sign in or use a token, their sessions and tokens would end and the invitations they sent would be withdrawn. What they wrote stays."
            ),
        ));
    }
    let ended = crate::system::deactivate_user(subject.clone(), State(state.clone()), Path(user.id))
        .await?
        .0;
    Ok(applied(
        spec,
        format!(
            "Deactivated {name}: revoked {} personal access token(s) and withdrew {} invitation(s).",
            ended["personal_tokens_revoked"], ended["invitations_withdrawn"]
        ),
        View::Text,
        ended,
    ))
}

/// `users reactivate`.
pub(super) async fn users_reactivate(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!("Would let {name} sign in again with their password."),
        ));
    }
    crate::system::reactivate_user(subject.clone(), State(state.clone()), Path(user.id)).await?;
    Ok(applied(
        spec,
        format!("Reactivated {name}. They sign in again with their password."),
        View::Text,
        Value::Null,
    ))
}

/// `users anonymize`.
pub(super) async fn users_anonymize(run: Run<'_>) -> Result<ConsoleResponse, ApiError> {
    let Run {
        state,
        subject,
        spec,
        arguments,
        line,
    } = run;
    let user = find_account(state, &arguments[0]).await?;
    let name = user.email.clone().unwrap_or_else(|| user.display_name.clone());
    if !line.yes {
        return Ok(dry_run(
            spec,
            format!(
                "Would remove the address, name, password, picture, memberships, notices and conversations of {name} for good. What they wrote would stay, credited to \"Former member\". This cannot be undone."
            ),
        ));
    }
    let removed = crate::system::anonymize_user(
        subject.clone(),
        State(state.clone()),
        Path(user.id),
        Json(crate::system::AnonymizeRequest { confirm: name.clone() }),
    )
    .await?
    .0;
    Ok(applied(
        spec,
        format!(
            "Anonymized {name}: removed {} membership(s), {} notice(s) and {} conversation(s).",
            removed["memberships_removed"], removed["notices_removed"], removed["conversations_removed"]
        ),
        View::Text,
        removed,
    ))
}
