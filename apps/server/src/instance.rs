//! What this installation calls itself: a logo, a name and a description that system administrators set and the sign-in page
//! shows. It is public on purpose, so it holds nothing but what they typed. Kept as one system setting.

use base64::Engine;

use crate::{avatars::validate_logo, system::audit, system::require_full_system_admin, *};

pub(crate) const KEY: &str = "instance_branding";
const NAME_MAX: usize = 60;
const DESCRIPTION_MAX: usize = 300;

#[derive(Debug, Default, Serialize, Deserialize)]
pub(crate) struct Branding {
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    /// A `data:image/...;base64,` address, so the page needs no second request.
    #[serde(default)]
    logo: Option<String>,
}

pub(crate) async fn get_branding(State(state): State<AppState>) -> Result<Json<Branding>, ApiError> {
    let stored = state.storage.list_system_settings().await.map_err(map_storage_error)?;
    Ok(Json(
        stored
            .into_iter()
            .find(|setting| setting.key == KEY)
            .and_then(|setting| serde_json::from_value(setting.value).ok())
            .unwrap_or_default(),
    ))
}

pub(crate) async fn put_branding(
    SessionSubject(subject): SessionSubject,
    State(state): State<AppState>,
    Json(mut branding): Json<Branding>,
) -> Result<Json<Branding>, ApiError> {
    require_full_system_admin(&subject)?;
    branding.name = branding.name.trim().to_owned();
    branding.description = branding.description.trim().to_owned();
    if branding.name.chars().count() > NAME_MAX || branding.description.chars().count() > DESCRIPTION_MAX {
        return Err(ApiError::bad_request(format!(
            "The name can be {NAME_MAX} characters and the description {DESCRIPTION_MAX}."
        )));
    }
    if let Some(logo) = &branding.logo {
        check_logo(logo)?;
    }
    let value = serde_json::to_value(&branding).map_err(ApiError::internal)?;
    state
        .storage
        .set_system_setting(KEY, &value, Some(&subject.user_id))
        .await
        .map_err(map_storage_error)?;
    audit(
        &state,
        &subject,
        "system_settings_changed",
        "Changed the instance's logo, name or description.".to_owned(),
    )
    .await;
    Ok(Json(branding))
}

/// The declared type must be the one the bytes are.
fn check_logo(address: &str) -> Result<(), ApiError> {
    let invalid = || ApiError::bad_request("The logo must be a PNG, JPEG or WebP image.");
    let (declared, encoded) = address
        .strip_prefix("data:")
        .and_then(|rest| rest.split_once(";base64,"))
        .ok_or_else(invalid)?;
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| invalid())?;
    if validate_logo(&bytes)? != declared {
        return Err(invalid());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::check_logo;

    #[test]
    fn a_logo_is_an_image_of_the_type_it_says() {
        // The header of a 128 x 32 PNG: a wide logo is accepted.
        let png = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAIAAAAAg";
        assert!(check_logo(png).is_ok());
        assert!(check_logo(&png.replace("image/png", "image/jpeg")).is_err());
        assert!(check_logo("data:image/svg+xml;base64,PHN2Zy8+").is_err());
        assert!(check_logo("https://example.com/logo.png").is_err());
    }
}
