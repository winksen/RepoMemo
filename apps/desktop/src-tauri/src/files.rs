//! Saving a file the person asked for (V0.4.52): a native save dialog, then the bytes written where the person chose. A blob
//! download is not the same in every webview (some save nothing, some save without asking), so the client hands the bytes to the
//! shell instead. The shell writes nowhere the person did not point at, and takes the name only as a suggestion.

use std::{
    fs,
    io::{self, Write},
    path::Path,
};

use tauri::{
    ipc::{InvokeBody, Request},
    AppHandle,
};
use tauri_plugin_dialog::DialogExt;

/// The header that carries the suggested file name, percent-encoded (`encodeURIComponent`).
const NAME_HEADER: &str = "x-file-name";
const FALLBACK_NAME: &str = "download";
const MAX_NAME_CHARS: usize = 120;

/// Writes a file the app reads back, whole or not at all: beside it first, then moved over it, so a cut in the middle
/// leaves what was there.
pub(crate) fn write_whole(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let mut beside = path.as_os_str().to_owned();
    beside.push(".new");
    let mut file = fs::File::create(&beside)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&beside, path)
}

/// Makes a folder that only its owner can read, or closes one an earlier version left open. Windows keeps a person's
/// local folder to them already.
pub(crate) fn owner_only(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(folder, fs::Permissions::from_mode(0o700))?;
    }
    Ok(())
}

/// Reads `%XX` escapes as UTF-8; `None` for a bad escape or bytes that are not UTF-8.
pub(crate) fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' {
            let pair = text.get(index + 1..index + 3)?;
            decoded.push(u8::from_str_radix(pair, 16).ok()?);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(decoded).ok()
}

/// A file name that is safe to suggest: no folders, no characters a file system refuses, no name Windows reserves, not empty, not
/// long. The person can still type anything in the dialog; this is only what it starts with.
pub fn safe_file_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|character| {
            if character.is_control() || r#"<>:"/\|?*"#.contains(character) {
                '-'
            } else {
                character
            }
        })
        .collect();
    let trimmed = cleaned.trim().trim_matches('.').trim();
    let mut name: String = trimmed.chars().take(MAX_NAME_CHARS).collect();
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = ["CON", "PRN", "AUX", "NUL"].contains(&stem.as_str())
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.ends_with(|c: char| c.is_ascii_digit()));
    if name.is_empty() || name.chars().all(|c| c == '-') {
        name = FALLBACK_NAME.to_owned();
    } else if reserved {
        name = format!("{FALLBACK_NAME}-{name}");
    }
    name
}

/// Asks where to save, and writes the bytes there. Answers the path chosen, or nothing when the person cancelled.
#[tauri::command]
pub async fn save_file(app: AppHandle, request: Request<'_>) -> Result<Option<String>, String> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("The file's bytes were not sent.".to_owned());
    };
    let suggested = request
        .headers()
        .get(NAME_HEADER)
        .and_then(|value| value.to_str().ok())
        .and_then(percent_decode)
        .map(|name| safe_file_name(&name))
        .unwrap_or_else(|| FALLBACK_NAME.to_owned());
    let Some(chosen) = app.dialog().file().set_file_name(&suggested).blocking_save_file() else {
        return Ok(None);
    };
    let path = chosen.into_path().map_err(|error| error.to_string())?;
    fs::write(&path, bytes).map_err(|error| format!("The file could not be saved to {}: {error}", path.display()))?;
    Ok(Some(path.display().to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_settings_file_is_replaced_whole() {
        let folder = std::env::temp_dir().join(format!("repomemo-whole-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        let file = folder.join("local.json");
        write_whole(&file, b"first").unwrap();
        write_whole(&file, b"second").unwrap();
        assert_eq!(fs::read(&file).unwrap(), b"second");
        assert_eq!(fs::read_dir(&folder).unwrap().count(), 1, "nothing is left beside it");
        fs::remove_dir_all(folder).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_data_folder_is_closed_to_others() {
        use std::os::unix::fs::PermissionsExt;
        let folder = std::env::temp_dir().join(format!("repomemo-own-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&folder).unwrap();
        fs::set_permissions(&folder, fs::Permissions::from_mode(0o755)).unwrap();
        owner_only(&folder).unwrap();
        assert_eq!(fs::metadata(&folder).unwrap().permissions().mode() & 0o777, 0o700);
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn the_name_arrives_percent_encoded_and_a_bad_escape_is_refused() {
        assert_eq!(
            percent_decode("workspace%20archive%20%C3%A9.zip").as_deref(),
            Some("workspace archive é.zip")
        );
        assert_eq!(percent_decode("plain.md").as_deref(), Some("plain.md"));
        assert_eq!(percent_decode("100%"), None);
        assert_eq!(percent_decode("%zz"), None);
        assert_eq!(percent_decode("%FF%FE"), None, "not UTF-8");
    }

    #[test]
    fn a_suggested_name_has_no_folders_and_no_forbidden_characters() {
        assert_eq!(safe_file_name("../../etc/passwd"), "-..-etc-passwd");
        assert_eq!(safe_file_name("C:\\Windows\\evil.exe"), "C--Windows-evil.exe");
        assert_eq!(safe_file_name("a<b>c:d\"e|f?g*h.txt"), "a-b-c-d-e-f-g-h.txt");
        assert_eq!(safe_file_name("tab\there\u{7}.md"), "tab-here-.md");
        assert_eq!(safe_file_name("  report.pdf  "), "report.pdf");
    }

    #[test]
    fn nothing_empty_reserved_or_endless_is_suggested() {
        assert_eq!(safe_file_name(""), "download");
        assert_eq!(safe_file_name("   "), "download");
        assert_eq!(safe_file_name("..."), "download");
        assert_eq!(safe_file_name("///"), "download");
        assert_eq!(safe_file_name("CON"), "download-CON");
        assert_eq!(safe_file_name("nul.txt"), "download-nul.txt");
        assert_eq!(safe_file_name("com1.log"), "download-com1.log");
        assert_eq!(safe_file_name("console.log"), "console.log");
        assert_eq!(safe_file_name(&"x".repeat(500)).chars().count(), MAX_NAME_CHARS);
    }
}
