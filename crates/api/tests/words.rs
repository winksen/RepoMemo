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

#[tokio::test]
async fn other_scripts_are_found_as_they_are_written() {
    let files = [
        ("contract.md", "本契約は東京都の法律に従います。"),
        ("other.md", "京都の契約ではありません。"),
        ("arabic.md", "وَقَّعَ المُدير العَقْد في أكتوبر"),
        ("hebrew.md", "הַחוֹזֶה נחתם"),
    ];
    let shelf = Shelf::new("scripts", None, &files).await;
    assert_eq!(shelf.find("東京都の法律").await, ["contract.md"]);
    assert_eq!(shelf.find("العقد").await, ["arabic.md"]);
    assert_eq!(shelf.find("اكتوبر").await, ["arabic.md"]);
    assert_eq!(shelf.find("החוזה").await, ["hebrew.md"]);
    shelf.close().await;
}

#[tokio::test]
async fn a_quantity_is_found_however_it_is_written() {
    let files = [
        ("a.md", "Uploads stop at 10 MB."),
        ("b.md", "Uploads stop at 10MB."),
        ("c.md", "Uploads stop at 10 megabytes."),
        ("d.md", "Uploads stop at 100 MB."),
        ("e.md", "The licence costs €1,500 a year."),
    ];
    let shelf = Shelf::new("units", None, &files).await;
    for query in ["10 MB", "10MB", "10 megabytes"] {
        let mut found = shelf.find(query).await;
        found.retain(|name| name != "d.md");
        found.sort();
        assert_eq!(found, ["a.md", "b.md", "c.md"], "{query}");
    }
    assert_eq!(shelf.find("1500 euros").await, ["e.md"]);
    shelf.close().await;
}

#[tokio::test]
async fn a_date_is_found_however_it_is_written() {
    let files = [
        ("iso.md", "Signed on 2025-03-14 by both."),
        ("words.md", "Signed on March 14, 2025 by both."),
        ("french.md", "Signé le 14 mars 2025."),
        ("later.md", "Signed on 2025-04-02 by both."),
    ];
    let shelf = Shelf::new("dates", None, &files).await;
    for query in ["March 2025", "14 March 2025", "2025-03-14", "14/03/2025"] {
        let mut found = shelf.find(query).await;
        found.sort();
        assert_eq!(found, ["french.md", "iso.md", "words.md"], "{query}");
    }
    shelf.close().await;
}

#[tokio::test]
async fn a_name_is_found_split_and_whole() {
    let files = [
        ("split.md", "How to get the user by its id."),
        ("whole.md", "Call getUserById first."),
        ("other.md", "Nothing here."),
    ];
    let shelf = Shelf::new("names", None, &files).await;
    assert_eq!(shelf.find("getUserById").await, ["whole.md", "split.md"]);
    assert_eq!(shelf.find("get_user_by_id").await.len(), 2);
    shelf.close().await;
}

#[tokio::test]
async fn a_passage_starts_at_an_item_and_a_row_is_never_cut() {
    let item = |number: usize| {
        format!("- Step {number}: open the valve\n  and wait until the gauge of line {number} is still.\n")
    };
    let list: String = (1..=60).map(item).collect();
    let row = |number: usize| format!("| {number} | {} | end{number} |\n", "long words of a cell ".repeat(100));
    let table = format!(
        "| Id | Text | Mark |\n| --- | --- | --- |\n{}",
        (1..=4).map(row).collect::<String>()
    );
    let shelf = Shelf::new(
        "whole",
        None,
        &[("list.md", &format!("# List\n\n{list}")), ("table.md", &table)],
    )
    .await;
    for file in shelf.core.storage().list_artifacts(&shelf.workspace).await.unwrap() {
        let passages = shelf.core.storage().list_chunks_for_artifact(&file.id).await.unwrap();
        assert!(passages.len() > 1);
        for passage in passages.iter().skip(1) {
            let first = passage.text.lines().next().unwrap();
            assert!(first.starts_with("- Step") || first.starts_with('|'), "{first}");
        }
    }
    shelf.close().await;
}

#[tokio::test]
async fn quotes_ask_for_whole_words_in_their_order() {
    let files = [
        ("near.md", "The connection pool is full."),
        ("apart.md", "The pool keeps each connection."),
        ("author.md", "Ask the author of the note."),
        ("auth.md", "The auth service is down."),
    ];
    let shelf = Shelf::new("quotes", None, &files).await;
    assert_eq!(shelf.find("\"connection pool\"").await, ["near.md"]);
    assert_eq!(shelf.find("\"auth\"").await, ["auth.md"]);
    assert_eq!(shelf.find("connection pool").await.len(), 2);
    shelf.close().await;
}

#[tokio::test]
async fn a_minus_leaves_a_word_out() {
    let files = [
        ("docker.md", "Deploy with docker compose."),
        ("plain.md", "Deploy with a script."),
        ("docker-notes.md", "Deploy it again."),
    ];
    let shelf = Shelf::new("minus", None, &files).await;
    assert_eq!(shelf.find("deploy -docker").await, ["plain.md"]);
    assert_eq!(shelf.find("deploy -\"a script\"").await.len(), 2);
    shelf.close().await;
}

#[tokio::test]
async fn either_word_is_enough() {
    let files = [
        ("invoice.md", "The invoice is late."),
        ("receipt.md", "The receipt is here."),
        ("other.md", "The letter is late."),
    ];
    let shelf = Shelf::new("either", None, &files).await;
    let mut found = shelf.find("invoice OR receipt").await;
    found.sort();
    assert_eq!(found, ["invoice.md", "receipt.md"]);
    assert_eq!(shelf.find("(late letter) OR receipt").await.len(), 2);
    assert_eq!(shelf.find("late (invoice OR receipt)").await, ["invoice.md"]);
    shelf.close().await;
}

#[tokio::test]
async fn a_long_sentence_finds_its_file() {
    let sentence = "Before every winter the harbour master walks along the northern pier with a lantern, counts the iron rings, \
                    writes the number of each missing bolt in a small green book and sends a copy to the town engineer.";
    let files = [
        ("pier.md", sentence),
        ("other.md", "The harbour master writes a book about the winter."),
    ];
    let shelf = Shelf::new("long", None, &files).await;
    assert_eq!(shelf.find(&format!("{sentence} Nowhereword")).await, ["pier.md"]);
    let words = shelf.core.search_workspace_as_meant(
        SearchRequest {
            workspace_id: shelf.workspace.clone(),
            query: sentence.to_owned(),
            ..Default::default()
        },
        false,
    );
    let words = words.await.unwrap().2.unwrap();
    assert!(words.contains("lantern") && !words.contains("harbour"), "{words}");
    shelf.close().await;
}

#[tokio::test]
async fn a_misspelt_word_finds_the_nearest() {
    let shelf = Shelf::new(
        "typo",
        None,
        &[("k8s.md", "Kubernetes runs the port."), ("other.md", "Nothing.")],
    )
    .await;
    let asked = |exact: bool| {
        let request = SearchRequest {
            workspace_id: shelf.workspace.clone(),
            query: "kuberentes port".to_owned(),
            ..Default::default()
        };
        shelf.core.search_workspace_as_meant(request, exact)
    };
    let (found, _, meant) = asked(false).await.unwrap();
    assert_eq!((found.len(), meant.as_deref()), (1, Some("kubernetes port")));
    assert!(asked(true).await.unwrap().0.is_empty());
    shelf.close().await;
}

#[tokio::test]
async fn a_word_is_found_by_the_other_names_of_the_glossary() {
    let files = [
        ("full.md", "The service level agreement is signed."),
        ("short.md", "Our SLA is 99%."),
    ];
    let shelf = Shelf::new("glossary", None, &files).await;
    assert_eq!(shelf.find("SLA").await, ["short.md"]);
    let storage = shelf.core.storage();
    let others = ["service level agreement".to_owned()];
    let term = storage.create_glossary_term(&shelf.workspace, "SLA", &others, "", &[], true, None);
    term.await.unwrap();
    assert_eq!(shelf.find("SLA").await.len(), 2);
    assert_eq!(shelf.find("service level agreement").await.len(), 2);
    shelf.close().await;
}

#[tokio::test]
async fn what_removed_every_result_is_named() {
    let shelf = Shelf::new(
        "empty",
        None,
        &[("a.md", "The crane is red."), ("b.md", "The boat is blue.")],
    )
    .await;
    let obstacles = shelf.core.search_obstacles(SearchRequest {
        workspace_id: shelf.workspace.clone(),
        query: "red crane".to_owned(),
        languages: vec!["Rust".to_owned()],
        ..Default::default()
    });
    let obstacles = obstacles.await.unwrap();
    assert_eq!((obstacles.filters, obstacles.words.len()), (vec!["lang".to_owned()], 0));
    let obstacles = shelf.core.search_obstacles(SearchRequest {
        workspace_id: shelf.workspace.clone(),
        query: "red crane submarine".to_owned(),
        ..Default::default()
    });
    assert_eq!(obstacles.await.unwrap().words, ["submarine"]);
    shelf.close().await;
}

#[tokio::test]
async fn a_file_takes_one_place_until_its_passages_are_asked_for() {
    let long = (1..6)
        .map(|at| format!("# Part {at}\n\nThe crane lifts load {at}.\n\n"))
        .collect::<String>();
    let shelf = Shelf::new("grouped", None, &[("long.md", &long), ("short.md", "A crane.")]).await;
    let mut request = SearchRequest {
        workspace_id: shelf.workspace.clone(),
        query: "crane".to_owned(),
        ..Default::default()
    };
    let found = shelf.core.search_workspace(request.clone()).await.unwrap();
    assert_eq!(found.len(), 2);
    let long = found.iter().find(|hit| hit.title == "long.md").unwrap();
    assert!(long.more_in_file > 0);
    request.artifact_ids = vec![long.artifact_id.clone()];
    let passages = shelf.core.search_workspace(request).await.unwrap();
    assert_eq!(passages.len() as i64, long.more_in_file + 1);
    shelf.close().await;
}

#[tokio::test]
async fn copies_of_a_policy_show_once() {
    let policy = "Keys are rotated every ninety days by the security team, and the old ones are revoked within a day.";
    let files = [
        ("a.md", policy),
        ("b.md", policy),
        ("c.md", policy),
        ("other.md", "Keys hang at the desk."),
    ];
    let shelf = Shelf::new("copies", None, &files).await;
    let request = SearchRequest {
        workspace_id: shelf.workspace.clone(),
        query: "keys".to_owned(),
        ..Default::default()
    };
    let found = shelf.core.search_workspace(request).await.unwrap();
    let mut copies: Vec<usize> = found.iter().map(|hit| hit.copies.len()).collect();
    copies.sort();
    assert_eq!(copies, [0, 2]);
    shelf.close().await;
}

#[tokio::test]
async fn a_result_says_what_placed_it() {
    let shelf = Shelf::new(
        "why",
        None,
        &[("crane.md", "The red crane lifts."), ("b.md", "A crane, and red.")],
    )
    .await;
    let request = SearchRequest {
        workspace_id: shelf.workspace.clone(),
        query: "red crane".to_owned(),
        ..Default::default()
    };
    let found = shelf.core.search_workspace(request).await.unwrap();
    let first = &found[0].reasons;
    assert!(first.iter().any(|reason| reason.ends_with("by its words")), "{first:?}");
    assert!(
        first.iter().any(|reason| reason == "The words are close together"),
        "{first:?}"
    );
    let reading = shelf
        .core
        .search_reading(&shelf.workspace, "crane \"red paint\" -blue")
        .await
        .unwrap();
    assert_eq!(
        (reading.words, reading.phrases),
        (vec!["crane".to_owned()], vec!["red paint".to_owned()])
    );
    assert_eq!(
        (reading.left_out, reading.with_other_names),
        (vec!["blue".to_owned()], None)
    );
    shelf.close().await;
}
