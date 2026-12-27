//! The filters a search may carry in its words (V0.14.158), as the search box reads them, so a script that sends
//! `type:pdf in:Contracts renewal` to the search route gets what the page shows.

use repomemo_domain::ArtifactType;

use crate::requests::SearchWorkspaceRequest;
use crate::{map_core_error, map_storage_error, ApiError, AppState};

const NAMES: [&str; 11] = [
    "type", "lang", "in", "from", "by", "label", "is", "after", "before", "name", "has",
];

/// Takes `name:value` and `name:"a value"` out of the text; a phrase in quotes stays whole.
fn take_filters(text: &str) -> (String, Vec<(String, String)>) {
    let mut words = Vec::new();
    let mut filters = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        // A quote opened inside this piece takes the spaces up to its partner with it.
        let mut quoted = false;
        let end = rest
            .find(|letter: char| {
                quoted ^= letter == '"';
                !quoted && letter.is_whitespace()
            })
            .unwrap_or(rest.len());
        let (piece, after) = rest.split_at(end);
        let filter = piece.split_once(':').and_then(|(name, value)| {
            let name = name.to_ascii_lowercase();
            let value = value.replace('"', "").trim().to_owned();
            (NAMES.contains(&name.as_str()) && !value.is_empty()).then_some((name, value))
        });
        match filter {
            Some(filter) => filters.push(filter),
            None => words.push(piece),
        }
        rest = after.trim_start();
    }
    (words.join(" "), filters)
}

/// A kind by its name in the API or by the label the page shows.
fn artifact_type(value: &str) -> Option<ArtifactType> {
    let name = match value.to_ascii_lowercase().replace([' ', '-'], "_").as_str() {
        "code" => "code_file".to_owned(),
        "markdown" => "markdown_doc".to_owned(),
        "shared_note" => "note".to_owned(),
        other => other.to_owned(),
    };
    serde_json::from_value(name.into()).ok()
}

/// Moves the filters typed in the query into the fields of the request; a field already given wins. A filter whose value
/// is not known stays among the words.
pub(crate) async fn read_filters(
    state: &AppState,
    workspace_id: &str,
    request: &mut SearchWorkspaceRequest,
) -> Result<(), ApiError> {
    let (mut text, filters) = take_filters(&request.query);
    if filters.is_empty() {
        return Ok(());
    }
    let is = |a: &str, b: &str| a.eq_ignore_ascii_case(b);
    // Each list is read once, however often its filter is typed.
    let (mut folders, mut files, mut labels) = (None, None, None);
    for (name, value) in filters {
        let known = match name.as_str() {
            "type" => artifact_type(&value)
                .map(|kind| request.artifact_types.push(kind))
                .is_some(),
            "lang" => {
                request.languages.push(value.clone());
                true
            }
            "in" => {
                if folders.is_none() {
                    let listed = state.storage.list_folders(workspace_id).await;
                    folders = Some(listed.map_err(map_storage_error)?);
                }
                match folders.iter().flatten().find(|folder| is(&folder.name, &value)) {
                    Some(folder) => {
                        request.folder_id.get_or_insert_with(|| folder.id.clone());
                        true
                    }
                    None => false,
                }
            }
            "from" => {
                if files.is_none() {
                    let listed = state.core.list_artifacts(workspace_id.to_owned()).await;
                    files = Some(listed.map_err(map_core_error)?);
                }
                match files.iter().flatten().find(|file| is(&file.source_name, &value)) {
                    Some(file) => {
                        request.source_ids.push(file.source_id.clone());
                        true
                    }
                    None => false,
                }
            }
            "label" => {
                if labels.is_none() {
                    let listed = state.storage.workspace_artifact_labels(workspace_id).await;
                    labels = Some(listed.map_err(map_storage_error)?);
                }
                match labels.iter().flatten().find(|(_, _, key)| is(key, &value)) {
                    Some((_, id, _)) => {
                        request.label_id.get_or_insert_with(|| id.clone());
                        true
                    }
                    None => false,
                }
            }
            "is" => {
                request
                    .lifecycle_statuses
                    .push(value.to_ascii_lowercase().replace('-', "_"));
                true
            }
            "by" => {
                request.author.get_or_insert(value.clone());
                true
            }
            "after" => {
                request.modified_after.get_or_insert(value.clone());
                true
            }
            "before" => {
                request.modified_before.get_or_insert(value.clone());
                true
            }
            "name" => {
                request.name.get_or_insert(value.clone());
                true
            }
            _ => {
                request.has.get_or_insert(value.clone());
                true
            }
        };
        if !known {
            text = format!("{text} {name}:{value}").trim().to_owned();
        }
    }
    request.query = text;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_are_taken_out_and_phrases_stay() {
        let (text, filters) = take_filters(r#"renewal  "type:of fee" type:pdf in:"Release notes" url:x"#);
        assert_eq!(text, r#"renewal "type:of fee" url:x"#);
        assert_eq!(
            filters,
            [
                ("type".to_owned(), "pdf".to_owned()),
                ("in".to_owned(), "Release notes".to_owned())
            ]
        );
    }
}
