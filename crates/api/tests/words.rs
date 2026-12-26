//! The words a file is found by beside the ones written in it (V0.14.74 and after).

use repomemo_api::RepoMemoCore;
use repomemo_domain::SearchRequest;

struct Shelf {
    core: RepoMemoCore,
    workspace: String,
    directory: std::path::PathBuf,
}

impl Shelf {
    async fn new(name: &str, language: Option<&str>, files: &[(&str, &str)]) -> Self {
        let directory = std::env::temp_dir().join(format!("repomemo-words-{name}-{}", std::process::id()));
        let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
        let workspace = core.create_workspace("Words".to_owned()).await.unwrap().id;
        if let Some(language) = language {
            let chosen = serde_json::json!(language);
            let key = repomemo_storage::WORKSPACE_LANGUAGE;
            core.storage()
                .set_workspace_setting(&workspace, key, chosen)
                .await
                .unwrap();
        }
        for (name, text) in files {
            let file = core.import_upload(workspace.clone(), (*name).to_owned(), text.as_bytes().to_vec(), None);
            core.index_artifact(file.await.unwrap().id).await.unwrap();
        }
        Self {
            core,
            workspace,
            directory,
        }
    }

    /// The names of the files a search finds, the best first.
    async fn find(&self, query: &str) -> Vec<String> {
        let request = SearchRequest {
            workspace_id: self.workspace.clone(),
            query: query.to_owned(),
            ..Default::default()
        };
        let found = self.core.search_workspace(request).await.unwrap();
        let mut titles: Vec<String> = found.into_iter().map(|hit| hit.title).collect();
        titles.dedup();
        titles
    }

    async fn close(self) {
        self.core.storage().close().await;
        let _ = std::fs::remove_dir_all(self.directory);
    }
}

#[tokio::test]
async fn a_word_is_found_by_its_other_endings() {
    let files = [
        ("rules.md", "The retry policy of the port."),
        ("other.md", "The police came."),
    ];
    let english = Shelf::new("en", None, &files).await;
    assert_eq!(english.find("policies").await, ["rules.md"]);
    assert_eq!(english.find("retrying").await, ["rules.md"]);
    english.close().await;
    let french = Shelf::new("fr", Some("fr"), &[("choix.md", "Une décision du port.")]).await;
    assert_eq!(french.find("décisions").await, ["choix.md"]);
    french.close().await;
}

#[tokio::test]
async fn each_file_is_read_in_its_own_language() {
    let french =
        "Le comité a pris une décision après de longues discussions avec les équipes du port. Les responsables ont \
                  demandé que les travaux commencent dès le printemps.";
    let english =
        "The committee kept the old policy after a long discussion with the teams of the harbour, and the managers \
                   asked for the work to begin in the spring.";
    let shelf = Shelf::new("mixed", None, &[("comite.md", french), ("committee.md", english)]).await;
    assert_eq!(shelf.find("décisions").await, ["comite.md"]);
    assert_eq!(shelf.find("policies").await, ["committee.md"]);
    shelf.close().await;
}
