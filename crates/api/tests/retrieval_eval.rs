//! The retrieval benchmark (V0.14.1): a made-up workspace of about 150 files in `retrieval_eval/`, loaded and indexed as an
//! upload is. `npm run retrieval:eval` runs it.

#[allow(dead_code, reason = "RUST-7: shared by several tests, each of which uses a part")]
mod made_files;

use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
    time::Instant,
};

use made_files::{pdf, stored_zip};
use repomemo_api::RepoMemoCore;
use repomemo_domain::{ArtifactType, ProviderSettings, SearchRequest, SourceType};
use repomemo_storage::{NewArtifact, SaveArtifactLifecycle, StorageConfig, StorageEngine};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream},
    sync::Semaphore,
    task::JoinSet,
};

/// How much lower a template may put the first answer of a group: its preferences are meant for its own kind of files.
const TEMPLATE_SLACK: f64 = 0.05;

const DIRECTORY: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests");

struct Document {
    name: String,
    state: Option<String>,
    text: String,
}

fn read(path: &str) -> String {
    std::fs::read_to_string(format!("{DIRECTORY}/{path}"))
        .unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

/// Every file of the workspace: the written ones, those of CAIRN's own evaluation, and four for each service.
fn documents() -> Vec<Document> {
    let mut all = Vec::new();
    let written = read("retrieval_eval/documents.txt");
    for part in written.split("\n=== ").skip(1) {
        let (title, text) = part.split_once('\n').expect("a file has a text");
        let (name, state) = match title.split_once(" (") {
            Some((name, state)) => (name, Some(state.trim_end_matches(')').to_owned())),
            None => (title, None),
        };
        all.push(Document {
            name: name.to_owned(),
            state,
            text: text.to_owned(),
        });
    }
    let mut shared: Vec<_> = std::fs::read_dir(format!("{DIRECTORY}/cairn_eval/fixture"))
        .expect("the fixture of CAIRN's evaluation")
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    shared.sort();
    for name in shared {
        all.push(Document {
            text: read(&format!("cairn_eval/fixture/{name}")),
            name,
            state: None,
        });
    }
    for line in read("retrieval_eval/services.txt").lines().skip(1) {
        let [name, role, port, store, team, alert, language, limit] = line.split(" | ").collect::<Vec<_>>()[..] else {
            panic!("a service has eight fields: {line}");
        };
        let title = format!("{}{}", name[..1].to_uppercase(), &name[1..]);
        for (file, text) in [
            (
                format!("svc-{name}.md"),
                format!(
                    "# {title}\n{title} {role}. The {team} team runs it.\n## Where it runs\nIt listens on port {port} and keeps its \
                     data in the `{store}` database. It is written in {language}.\n## Limits\nIt was measured at {limit}.\n"
                ),
            ),
            (
                format!("runbook-{name}.md"),
                format!(
                    "# Runbook: {title}\n## {alert}\nLook at the dashboard `{name}-overview` first. When the `{store}` database \
                     answers slowly, wait; otherwise restart one instance at a time with `mrd restart {name} --rolling`.\n\
                     ## Who to call\nThe {team} team during the day, the on-call engineer at night.\n"
                ),
            ),
            (
                format!("{name}.yaml"),
                format!("service: {name}\nport: {port}\ndatabase: {store}\nreplicas: 2\nalerts:\n  - {alert}\n"),
            ),
            (
                format!("{name}_client.py"),
                format!(
                    "def call_{name}(request):\n    \"\"\"Calls {title}, which {role}.\"\"\"\n    \
                     return post(\"http://{name}.internal:{port}\", request, timeout=3)\n"
                ),
            ),
        ] {
            all.push(Document {
                name: file,
                state: None,
                text,
            });
        }
    }
    all
}

/// The bytes of a file of that name: Word, Excel, slides and PDF are made here, so that their real readers read them.
fn bytes_of(name: &str, text: &str) -> Vec<u8> {
    let parts: Vec<&str> = text.split("\n---\n").collect();
    let escape = |value: &str| value.replace('&', "&amp;").replace('<', "&lt;");
    let entries: Vec<(String, String)> = match name.rsplit('.').next().unwrap() {
        "docx" => {
            let body: String = text
                .lines()
                .map(|line| match line.strip_prefix("# ") {
                    Some(heading) => format!(
                        "<w:p><w:pPr><w:pStyle w:val=\"Heading1\"/></w:pPr><w:r><w:t>{}</w:t></w:r></w:p>",
                        escape(heading)
                    ),
                    None => format!("<w:p><w:r><w:t>{}</w:t></w:r></w:p>", escape(line)),
                })
                .collect();
            vec![(
                "word/document.xml".to_owned(),
                format!("<w:document><w:body>{body}</w:body></w:document>"),
            )]
        }
        "xlsx" => {
            let titles: Vec<&str> = parts.iter().map(|part| part.lines().next().unwrap()).collect();
            let sheets: String = titles
                .iter()
                .enumerate()
                .map(|(at, title)| format!("<sheet name=\"{title}\" sheetId=\"{0}\" r:id=\"rId{0}\"/>", at + 1))
                .collect();
            let links: String = (1..=parts.len())
                .map(|at| format!("<Relationship Id=\"rId{at}\" Target=\"worksheets/sheet{at}.xml\"/>"))
                .collect();
            let mut entries = vec![
                (
                    "xl/workbook.xml".to_owned(),
                    format!("<workbook xmlns:r=\"r\"><sheets>{sheets}</sheets></workbook>"),
                ),
                (
                    "xl/_rels/workbook.xml.rels".to_owned(),
                    format!("<Relationships>{links}</Relationships>"),
                ),
            ];
            for (at, part) in parts.iter().enumerate() {
                let rows: String = part
                    .lines()
                    .skip(1)
                    .enumerate()
                    .map(|(row, line)| {
                        let cells: String = line
                            .split(" | ")
                            .zip('A'..)
                            .map(|(cell, column)| {
                                format!(
                                    "<c r=\"{column}{}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                                    row + 1,
                                    escape(cell)
                                )
                            })
                            .collect();
                        format!("<row r=\"{}\">{cells}</row>", row + 1)
                    })
                    .collect();
                entries.push((
                    format!("xl/worksheets/sheet{}.xml", at + 1),
                    format!("<worksheet><sheetData>{rows}</sheetData></worksheet>"),
                ));
            }
            entries
        }
        "pptx" => parts
            .iter()
            .enumerate()
            .map(|(at, part)| {
                let shapes: String = part
                    .lines()
                    .enumerate()
                    .map(|(line, words)| {
                        format!(
                            "<p:sp><p:nvSpPr><p:nvPr><p:ph type=\"{}\"/></p:nvPr></p:nvSpPr><p:txBody><a:p><a:r><a:t>{}</a:t></a:r></a:p></p:txBody></p:sp>",
                            if line == 0 { "title" } else { "body" },
                            escape(words)
                        )
                    })
                    .collect();
                (
                    format!("ppt/slides/slide{}.xml", at + 1),
                    format!("<p:sld><p:cSld><p:spTree>{shapes}</p:spTree></p:cSld></p:sld>"),
                )
            })
            .collect(),
        "pdf" => return pdf(&parts),
        _ => return text.as_bytes().to_vec(),
    };
    stored_zip(&entries)
}

/// A question of `questions.txt`, and the passages that answer it: a file, and words the passage holds (`*` for any passage).
struct Question {
    group: String,
    text: String,
    answers: Vec<(String, String)>,
}

fn questions() -> Vec<Question> {
    let mut group = String::new();
    let mut all = Vec::new();
    for line in read("retrieval_eval/questions.txt").lines() {
        if let Some(name) = line.strip_prefix("== ") {
            group = name.to_owned();
        } else if !group.is_empty() {
            let (text, answers) = line.split_once(" | ").expect("a question has an answer");
            let answers = answers.split(" || ").map(|answer| {
                let (file, words) = answer.split_once(" | ").expect("an answer names words");
                (file.to_owned(), words.to_owned())
            });
            all.push(Question {
                group: group.clone(),
                text: text.to_owned(),
                answers: answers.collect(),
            });
        }
    }
    all
}

fn answers(words: &str, passage: &str) -> bool {
    let plain = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    words == "*" || plain(passage).contains(words)
}

struct Loaded {
    /// Where the database is, for `add_others`.
    address: String,
    core: RepoMemoCore,
    workspace_id: String,
    /// The passages of each file, by its name.
    passages: HashMap<String, Vec<String>>,
    /// The name of each file, by its id.
    names: HashMap<String, String>,
}

/// The PostgreSQL server to measure on; SQLite without one.
fn postgres() -> Option<String> {
    std::env::var("REPOMEMO_TEST_DATABASE_URL")
        .ok()
        .filter(|url| !url.is_empty())
}

fn data_dir() -> std::path::PathBuf {
    std::env::temp_dir().join(format!("repomemo-retrieval-eval-{}", std::process::id()))
}

/// The whole workspace, stored and indexed.
async fn load() -> Loaded {
    let data_dir = data_dir();
    let _ = std::fs::remove_dir_all(&data_dir);
    let mut address = format!("sqlite://{}/repomemo.sqlite", data_dir.display());
    let mut config = StorageConfig::new(data_dir);
    if let Some(url) = postgres() {
        // The storage makes the schema; one name for each run, so that two never meet.
        let joiner = if url.contains('?') { '&' } else { '?' };
        address = format!(
            "{url}{joiner}options=-c%20search_path%3Dretrieval_eval_{}",
            std::process::id()
        );
        config.database_url = Some(address.clone());
        config.postgres.allow_superuser = true;
    }
    let core = RepoMemoCore::from_storage(StorageEngine::open(config).await.unwrap());
    let storage = core.storage();
    let workspace_id = core.create_workspace("Meridian".to_owned()).await.unwrap().id;
    let person = storage
        .create_user("eval@example.com", "Evaluator", "hash")
        .await
        .unwrap();
    let tracker = storage
        .create_or_get_source(&workspace_id, SourceType::Connector, "tracker", Some("tracker"))
        .await
        .unwrap();
    // A few files at a time: reading and cutting them is most of the work.
    let (room, mut loading) = (Arc::new(Semaphore::new(8)), JoinSet::new());
    for document in documents() {
        let (core, workspace_id, person_id, tracker_id, room) = (
            core.clone(),
            workspace_id.clone(),
            person.id.clone(),
            tracker.id.clone(),
            room.clone(),
        );
        loading.spawn(async move {
            let _place = room.acquire_owned().await.unwrap();
            add(&core, &workspace_id, &person_id, &tracker_id, document).await
        });
    }
    let (mut passages, mut names) = (HashMap::new(), HashMap::new());
    for (id, name, texts) in loading.join_all().await {
        names.insert(id, name.clone());
        passages.insert(name, texts);
    }
    Loaded {
        address,
        passages,
        names,
        core,
        workspace_id,
    }
}

/// Stores and indexes one file, and answers its id, name and passages.
async fn add(
    core: &RepoMemoCore,
    workspace_id: &str,
    person_id: &str,
    tracker_id: &str,
    document: Document,
) -> (String, String, Vec<String>) {
    let storage = core.storage();
    let bytes = bytes_of(&document.name, &document.text);
    let id = match document.name.rsplit_once('.').unwrap() {
        (title, "note") => {
            core.import_text(
                workspace_id.to_owned(),
                title.to_owned(),
                document.text.clone(),
                Some("Note".to_owned()),
            )
            .await
            .unwrap()
            .id
        }
        (title, "issue") => {
            let content_hash = StorageEngine::content_hash(&bytes);
            storage
                .store_blob(&content_hash, &bytes, Some("text/plain"))
                .await
                .unwrap();
            storage
                .store_artifact(NewArtifact {
                    workspace_id: workspace_id.to_owned(),
                    source_id: tracker_id.to_owned(),
                    artifact_type: ArtifactType::Issue,
                    title: format!("{title} {}", document.text.lines().next().unwrap()),
                    path: format!("tracker/{title}"),
                    size_bytes: bytes.len() as i64,
                    content_hash,
                    mime_type: Some("text/plain".to_owned()),
                    language: None,
                    metadata: serde_json::json!({}),
                })
                .await
                .unwrap()
                .artifact
                .id
        }
        _ => {
            core.import_upload(workspace_id.to_owned(), document.name.clone(), bytes, None)
                .await
                .unwrap()
                .id
        }
    };
    core.index_artifact(id.clone()).await.unwrap();
    if let Some(status) = document.state {
        storage
            .save_artifact_lifecycle(
                &id,
                person_id,
                SaveArtifactLifecycle {
                    status,
                    owner_user_id: None,
                    review_note: String::new(),
                    superseded_by_artifact_id: None,
                },
            )
            .await
            .unwrap();
    }
    let chunks = storage.get_artifact(&id).await.unwrap().chunks;
    (id, document.name, chunks.into_iter().map(|chunk| chunk.text).collect())
}

#[tokio::test(flavor = "multi_thread")]
async fn search_finds_what_people_ask_for() {
    let loaded = load().await;
    every_file_has_its_words(&loaded);
    every_question_has_its_answer(&loaded);
    a_workspace_keeps_its_own_questions(&loaded).await;
    let mut run = measure(&loaded, false, "", 1).await;
    let general = measure(&loaded, false, "", 1).await;
    let best_last = measure(&loaded, true, "", 1).await;
    match Vectors::recorded() {
        Some(vectors) => run.extend(by_meaning(&loaded, vectors).await),
        None => println!("\nNo vectors are recorded: search by meaning is not measured. See floors.txt."),
    }
    print(&run);
    compare(&run);
    if std::env::var("REPOMEMO_RETRIEVAL_FLOORS").as_deref() == Ok("write") {
        write_floors(&run);
    }
    let worse = below_floors(&run);
    assert!(worse.is_empty(), "search got worse:\n{}", worse.join("\n"));
    let worse = templates_worse_than_general(&loaded, &general).await;
    assert!(
        worse.is_empty(),
        "a template ranks worse than General:\n{}",
        worse.join("\n")
    );
    // The floors hold something: the same results with the best one last are refused.
    assert!(below_floors(&best_last).len() > 4);
}

/// Where the ranking of a template finds less than General does, or lower (V0.14.98).
async fn templates_worse_than_general(loaded: &Loaded, general: &Run) -> Vec<String> {
    let mut worse = Vec::new();
    for template in loaded.core.template_summaries() {
        let chosen = Some(template.id.as_str());
        loaded
            .core
            .set_workspace_template(&loaded.workspace_id, chosen, None)
            .await
            .unwrap();
        for ((search, group), found) in measure(loaded, false, "", 1).await {
            let usual = &general[&(search.clone(), group.clone())];
            if found.recall_10 < usual.recall_10 - 0.01 || found.mrr < usual.mrr - TEMPLATE_SLACK {
                worse.push(format!(
                    "{} | {search} | {group} | recall {:.2} for {:.2} | MRR {:.2} for {:.2}",
                    template.id, found.recall_10, usual.recall_10, found.mrr, usual.mrr
                ));
            }
        }
    }
    loaded
        .core
        .set_workspace_template(&loaded.workspace_id, None, None)
        .await
        .unwrap();
    worse
}

/// The same questions among many other passages (V0.14.20): `REPOMEMO_RETRIEVAL_OTHERS` names the sizes, 10,000 and 100,000
/// without it. What each found is printed, to be written in `mindmap/technical/performance.md`.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a performance run, not a check"]
async fn search_among_many_files() {
    let sizes = std::env::var("REPOMEMO_RETRIEVAL_OTHERS").unwrap_or("10000,100000".to_owned());
    let every = std::env::var("REPOMEMO_RETRIEVAL_EVERY").map_or(1, |every| every.parse().unwrap());
    let loaded = load().await;
    let mut there = 0;
    for size in sizes.split(',').map(|size| size.parse::<usize>().unwrap()) {
        let started = Instant::now();
        add_others(&loaded, there, size).await;
        there = size;
        println!(
            "\n{} with {size} other passages, added in {:.0?}",
            database(),
            started.elapsed()
        );
        print(&measure(&loaded, false, "", every).await);
        let started = Instant::now();
        let storage = loaded.core.storage();
        let found = storage
            .chunks_holding(&loaded.workspace_id, "Zz-9/not there", 9)
            .await
            .unwrap();
        println!(
            "An exact text that is nowhere: {} found in {:.0?}",
            found.len(),
            started.elapsed()
        );
    }
    // A million passages are a gigabyte.
    loaded.core.storage().close().await;
    let _ = std::fs::remove_dir_all(data_dir());
}

/// Adds passages to the workspace until it has `to` of them, a hundred to a file, straight in the database: made of the words of the
/// benchmark, each as frequent as it is there, so that they come up in every search and answer no question.
async fn add_others(loaded: &Loaded, from: usize, to: usize) {
    use sqlx::{Connection, Executor};
    let mut files: Vec<_> = loaded.passages.iter().collect();
    files.sort();
    let words: Vec<&str> = files
        .iter()
        .flat_map(|(_, passages)| passages.iter().flat_map(|passage| passage.split_whitespace()))
        .collect();
    let mut seed = 0x2545_f491_4f6c_dd1d_u64 ^ from as u64;
    let mut some = |count: usize| {
        let mut said = Vec::with_capacity(count);
        for _ in 0..count {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            said.push(words[(seed % words.len() as u64) as usize]);
        }
        said.join(" ")
    };
    let id = loaded.names.keys().min().unwrap();
    let file = "INSERT INTO artifacts (id, workspace_id, source_id, type, title, path, content_hash, mime_type, language, size_bytes, \
                created_at, updated_at, indexed_at, metadata_json) SELECT $1, workspace_id, source_id, type, $2, $3, content_hash, \
                mime_type, language, size_bytes, created_at, updated_at, indexed_at, '{}' FROM artifacts WHERE id = $4";
    let given = match postgres() {
        Some(_) => "json_array_elements_text($4::json) WITH ORDINALITY AS given (value, place)",
        None => "(SELECT value, key + 1 AS place FROM json_each($4)) AS given",
    };
    let passages = format!(
        "INSERT INTO chunks (id, artifact_id, workspace_id, chunk_index, text, token_count, heading_path, context, content_hash) \
         SELECT $1 || '-' || given.place, $1, $2, given.place, given.value, 60, $3, $3, $1 || given.place FROM {given}"
    );
    macro_rules! fill {
        ($kind:ty) => {{
            let mut database = <$kind>::connect(&loaded.address).await.unwrap();
            for some_files in (from / 100..to / 100).collect::<Vec<_>>().chunks(100) {
                let mut together = database.begin().await.unwrap();
                for number in some_files {
                    let (other, title) = (format!("other-{number}"), some(3));
                    let texts: Vec<String> = (0..100).map(|_| some(60)).collect();
                    let path = format!("others/{number}.md");
                    sqlx::query(file)
                        .bind(&other)
                        .bind(&title)
                        .bind(&path)
                        .bind(id)
                        .execute(&mut *together)
                        .await
                        .unwrap();
                    sqlx::query(sqlx::AssertSqlSafe(passages.clone()))
                        .bind(&other)
                        .bind(&loaded.workspace_id)
                        .bind(&title)
                        .bind(serde_json::to_string(&texts).unwrap())
                        .execute(&mut *together)
                        .await
                        .unwrap();
                }
                together.commit().await.unwrap();
            }
            database.execute("ANALYZE").await.unwrap();
        }};
    }
    match postgres() {
        Some(_) => fill!(sqlx::PgConnection),
        None => fill!(sqlx::SqliteConnection),
    }
}

/// The index against whole files (V0.14.21): the answers that CAIRN's search leaves out of its first ten passages, with the step that
/// lost each. Where `REPOMEMO_RETRIEVAL_ASK` names a model of Ollama (`REPOMEMO_RETRIEVAL_OLLAMA` says where it runs), every question is
/// also put to it twice, with those passages and then with the whole files that answer it.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "a report, not a check"]
async fn the_index_against_whole_files() {
    let loaded = load().await;
    let ids: HashMap<&String, &String> = loaded.names.iter().map(|(id, name)| (name, id)).collect();
    let model = std::env::var("REPOMEMO_RETRIEVAL_ASK").ok();
    let mut steps: BTreeMap<&str, usize> = BTreeMap::new();
    println!(
        "\n{}\n| Group | Question | File that answers | Lost by |\n|---|---|---|---|",
        database()
    );
    let mut asked = Vec::new();
    for question in questions() {
        let request = SearchRequest {
            workspace_id: loaded.workspace_id.clone(),
            query: question.text.clone(),
            limit: Some(10),
            ..Default::default()
        };
        let given = passages_found(
            &loaded,
            loaded.core.search_workspace_broadening(request.clone()).await.unwrap(),
        )
        .await;
        for (file, words) in &question.answers {
            let answering = |(name, text): &(String, String)| name == file && answers(words, text);
            if given.iter().any(answering) {
                continue;
            }
            // Every passage that holds a word of the question, in the workspace and then in the file alone.
            let query = repomemo_retrieval::prepare_question_fts_query(&question.text, &[]).unwrap_or_default();
            let deep = SearchRequest {
                limit: Some(100),
                ..request.clone()
            };
            let alone = SearchRequest {
                artifact_ids: vec![ids[file].clone()],
                ..deep.clone()
            };
            let storage = loaded.core.storage();
            let place = passages_found(&loaded, storage.search_chunks(&deep, &query).await.unwrap())
                .await
                .iter()
                .position(answering);
            let matched = passages_found(&loaded, storage.search_chunks(&alone, &query).await.unwrap())
                .await
                .iter()
                .any(answering);
            let (step, detail) = match place {
                _ if !matched => ("words", "words: the passage holds no word of the question".to_owned()),
                _ if given.iter().any(|(name, _)| name == file) => {
                    ("passage", "passage: another passage of the file was given".to_owned())
                }
                Some(place) => (
                    "order",
                    format!("order: the passage comes at place {} by its words", place + 1),
                ),
                None => ("order", "order: more than 100 passages come before it".to_owned()),
            };
            *steps.entry(step).or_default() += 1;
            println!("| {} | {} | {file} | {detail} |", question.group, question.text);
        }
        if let Some(model) = &model {
            let mut whole = Vec::new();
            for (file, _) in &question.answers {
                whole.push((file.clone(), loaded.passages[file].join("\n")));
            }
            let mut right = [false; 2];
            for (right, context) in right.iter_mut().zip([&given, &whole]) {
                let said = ask(model, &question.text, context).await;
                *right = question.answers.iter().all(|(_, words)| answers(words, &said));
            }
            asked.push((question.text.clone(), right));
        }
    }
    println!("\nLost by step: {steps:?}");
    if let Some(model) = model {
        let count = |at: usize| asked.iter().filter(|(_, right)| right[at]).count();
        println!(
            "\n{model} answers {} of {} from the index and {} from whole files.",
            count(0),
            asked.len(),
            count(1)
        );
        for (question, [index, whole]) in asked.iter().filter(|(_, [index, whole])| index != whole) {
            println!("  {question}: index {index}, whole file {whole}");
        }
    }
}

/// The file name and the text of each passage found.
async fn passages_found(loaded: &Loaded, found: Vec<repomemo_domain::SearchResult>) -> Vec<(String, String)> {
    let ids: Vec<String> = found.iter().map(|hit| hit.chunk_id.clone()).collect();
    let mut texts = loaded.core.storage().chunk_texts(&ids).await.unwrap();
    let named = |hit: &repomemo_domain::SearchResult| {
        (
            loaded.names[&hit.artifact_id].clone(),
            texts.remove(&hit.chunk_id).unwrap(),
        )
    };
    found.iter().map(named).collect()
}

/// What a model of Ollama copies from these texts as the answer.
async fn ask(model: &str, question: &str, texts: &[(String, String)]) -> String {
    let address = std::env::var("REPOMEMO_RETRIEVAL_OLLAMA").unwrap_or("http://127.0.0.1:11434".to_owned());
    let texts: Vec<String> = texts
        .iter()
        .map(|(name, text)| format!("File {name}:\n{text}"))
        .collect();
    let prompt = format!(
        "{}\n\nQuestion: {question}\nCopy, word for word, every sentence or row above that answers the question, and nothing else.",
        texts.join("\n\n")
    );
    let body = serde_json::json!({ "model": model, "prompt": prompt, "stream": false, "options": { "temperature": 0, "num_ctx": 32768 } });
    let answer = reqwest::Client::new()
        .post(format!("{address}/api/generate"))
        .json(&body)
        .send();
    let answer: serde_json::Value = answer.await.unwrap().json().await.unwrap();
    answer["response"].as_str().expect("an answer").to_owned()
}

/// The test questions of a workspace (V0.14.7) are searched as on the page, and keep the place of their file.
async fn a_workspace_keeps_its_own_questions(loaded: &Loaded) {
    let (storage, workspace_id) = (loaded.core.storage(), &loaded.workspace_id);
    let question = questions()
        .into_iter()
        .find(|question| question.group == "exact")
        .unwrap();
    let request = SearchRequest {
        workspace_id: workspace_id.clone(),
        query: question.text.clone(),
        ..Default::default()
    };
    let found = loaded.core.search_workspace(request).await.unwrap()[0]
        .artifact_id
        .clone();
    storage
        .add_search_check(workspace_id, &question.text, &found)
        .await
        .unwrap();
    storage.add_search_check(workspace_id, "zzyzx", &found).await.unwrap();
    loaded.core.run_search_checks(workspace_id).await.unwrap();
    let checks = storage.list_search_checks(workspace_id).await.unwrap();
    assert_eq!((checks[0].place, checks[1].place), (Some(1), Some(0)));
}

/// The two searches of the product: the page wants every word, CAIRN's goes on with any word when little is found.
const SEARCHES: [&str; 2] = ["page", "CAIRN"];

/// What one group of questions got from one search. Each figure is between 0 and 1, the mean of its questions.
#[derive(Default)]
struct Score {
    questions: usize,
    recall_5: f64,
    recall_10: f64,
    /// One divided by the place of the first passage that answers.
    mrr: f64,
    ndcg_10: f64,
    nothing: f64,
    ms: f64,
    /// Each question with the place of each of its answers, `-` for one that is not there.
    places: Vec<(String, String)>,
}

type Run = BTreeMap<(String, String), Score>;

/// `every`: 1 for all the questions, 5 for one in five.
async fn measure(loaded: &Loaded, best_last: bool, with: &str, every: usize) -> Run {
    let mut run = Run::new();
    for question in questions().into_iter().step_by(every) {
        for search in SEARCHES {
            let request: SearchRequest = serde_json::from_value(serde_json::json!({
                "workspace_id": loaded.workspace_id, "query": question.text, "limit": 10,
                "artifact_types": [], "languages": [], "source_ids": [],
            }))
            .unwrap();
            let started = Instant::now();
            let mut found = match search {
                "page" => loaded.core.search_workspace(request).await,
                _ => loaded.core.search_workspace_broadening(request).await,
            }
            .unwrap();
            let ms = started.elapsed().as_secs_f64() * 1_000.0;
            if best_last {
                found.reverse();
            }
            let ids: Vec<String> = found.iter().map(|hit| hit.chunk_id.clone()).collect();
            let texts = loaded.core.storage().chunk_texts(&ids).await.unwrap();
            // The place of the first passage that gives each answer.
            let places: Vec<Option<usize>> = question
                .answers
                .iter()
                .map(|(file, words)| {
                    found.iter().position(|hit| {
                        loaded.names.get(&hit.artifact_id) == Some(file) && answers(words, &texts[&hit.chunk_id])
                    })
                })
                .collect();
            let score = run
                .entry((format!("{search}{with}"), question.group.clone()))
                .or_default();
            let wanted = places.len() as f64;
            let within = |depth: usize| places.iter().flatten().filter(|place| **place < depth).count() as f64 / wanted;
            let gain = |place: usize| 1.0 / (place as f64 + 2.0).log2();
            score.questions += 1;
            score.recall_5 += within(5);
            score.recall_10 += within(10);
            score.mrr += places
                .iter()
                .flatten()
                .min()
                .map_or(0.0, |place| 1.0 / (*place as f64 + 1.0));
            score.ndcg_10 += places.iter().flatten().map(|place| gain(*place)).sum::<f64>()
                / (0..places.len()).map(gain).sum::<f64>();
            score.nothing += f64::from(u8::from(found.is_empty()));
            score.ms += ms;
            let shown = |place: &Option<usize>| place.map_or("-".to_owned(), |place| (place + 1).to_string());
            let shown = places.iter().map(shown).collect::<Vec<_>>().join(",");
            score.places.push((question.text.clone(), shown));
        }
    }
    for score in run.values_mut() {
        let count = score.questions as f64;
        for figure in [
            &mut score.recall_5,
            &mut score.recall_10,
            &mut score.mrr,
            &mut score.ndcg_10,
            &mut score.nothing,
            &mut score.ms,
        ] {
            *figure /= count;
        }
    }
    run
}

/// The vectors a model gave the texts of the benchmark, kept in `vectors.bin` so that every machine has the same: a line with the
/// model and the length, then for each text eight bytes of its hash and a signed byte for each value.
struct Vectors {
    model: String,
    length: usize,
    by_text: HashMap<Vec<u8>, Vec<i8>>,
    /// The Ollama to ask for a text that is not there, while recording.
    ask: Option<String>,
}

const VECTORS: &str = "retrieval_eval/vectors.bin";

fn key(text: &str) -> Vec<u8> {
    StorageEngine::content_hash(text.as_bytes()).as_bytes()[..8].to_vec()
}

impl Vectors {
    /// Those of the file, or an empty set to fill when `REPOMEMO_RETRIEVAL_RECORD` names a model and
    /// `REPOMEMO_RETRIEVAL_OLLAMA` where it runs.
    fn recorded() -> Option<Self> {
        if let Ok(model) = std::env::var("REPOMEMO_RETRIEVAL_RECORD") {
            let ask = std::env::var("REPOMEMO_RETRIEVAL_OLLAMA").unwrap_or("http://127.0.0.1:11434".to_owned());
            return Some(Self {
                model,
                length: 0,
                by_text: HashMap::new(),
                ask: Some(ask),
            });
        }
        let bytes = std::fs::read(format!("{DIRECTORY}/{VECTORS}")).ok()?;
        let end = bytes.iter().position(|byte| *byte == b'\n').unwrap();
        let (model, length) = std::str::from_utf8(&bytes[..end]).unwrap().split_once(' ').unwrap();
        let length: usize = length.parse().unwrap();
        let by_text = bytes[end + 1..]
            .chunks_exact(8 + length)
            .map(|one| (one[..8].to_vec(), one[8..].iter().map(|byte| *byte as i8).collect()))
            .collect();
        Some(Self {
            model: model.to_owned(),
            length,
            by_text,
            ask: None,
        })
    }

    fn write(&self) {
        let mut bytes = format!("{} {}\n", self.model, self.length).into_bytes();
        for (key, vector) in self.by_text.iter().collect::<BTreeMap<_, _>>() {
            bytes.extend(key);
            bytes.extend(vector.iter().map(|value| *value as u8));
        }
        std::fs::write(format!("{DIRECTORY}/{VECTORS}"), bytes).unwrap();
    }

    /// What `/api/embed` answers for these texts. A text that was never recorded is an error, not a guess.
    async fn embed(&mut self, texts: Vec<String>) -> Result<Vec<Vec<i8>>, String> {
        if let Some(address) = &self.ask {
            let body = serde_json::json!({ "model": self.model, "input": texts });
            let answer = reqwest::Client::new()
                .post(format!("{address}/api/embed"))
                .json(&body)
                .send();
            let answer: serde_json::Value = answer.await.unwrap().json().await.unwrap();
            let vectors: Vec<Vec<f32>> = serde_json::from_value(answer["embeddings"].clone()).expect("embeddings");
            for (text, vector) in texts.iter().zip(vectors) {
                let largest = vector
                    .iter()
                    .fold(f32::MIN_POSITIVE, |most, value| most.max(value.abs()));
                let small = vector.iter().map(|value| (value / largest * 127.0).round() as i8);
                self.length = vector.len();
                self.by_text.insert(key(text), small.collect());
            }
        }
        let of = |text: &String| self.by_text.get(&key(text)).cloned();
        texts
            .iter()
            .map(|text| of(text).ok_or(format!("no vector is recorded for: {text}")))
            .collect()
    }
}

/// The same searches with an embedding model set: it is spoken to as an Ollama, and answers from the recorded vectors.
async fn by_meaning(loaded: &Loaded, vectors: Vectors) -> Run {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base_url = format!("http://{}", listener.local_addr().unwrap());
    let provider = ProviderSettings {
        id: String::new(),
        workspace_id: Some(loaded.workspace_id.clone()),
        provider_type: "ollama".to_owned(),
        name: "Recorded".to_owned(),
        base_url: Some(base_url),
        model: Some(vectors.model.clone()),
        embedding_model: Some(vectors.model.clone()),
        enabled: true,
        metadata: serde_json::json!({ "purpose": "embedding" }),
        api_key: None,
    };
    loaded.core.storage().save_provider_settings(provider).await.unwrap();
    let vectors = Arc::new(tokio::sync::Mutex::new((vectors, Vec::new())));
    let answering = tokio::spawn({
        let vectors = vectors.clone();
        async move {
            while let Ok((stream, _)) = listener.accept().await {
                tokio::spawn(answer(stream, vectors.clone()));
            }
        }
    });
    let embedded = loaded.core.embed_missing_chunks(&loaded.workspace_id).await;
    let run = measure(loaded, false, " by meaning", 1).await;
    answering.abort();
    let kept = vectors.lock().await;
    assert!(kept.1.is_empty(), "record the vectors again: {:?}", kept.1.first());
    embedded.unwrap();
    if kept.0.ask.is_some() {
        kept.0.write();
    }
    run
}

/// One call of `/api/embed` on a connection that is closed after it.
async fn answer(mut stream: TcpStream, vectors: Arc<tokio::sync::Mutex<(Vectors, Vec<String>)>>) {
    let mut asked = Vec::new();
    let body = loop {
        if stream.read_buf(&mut asked).await.unwrap_or(0) == 0 {
            return;
        }
        let Some(start) = asked.windows(4).position(|four| four == b"\r\n\r\n") else {
            continue;
        };
        let head = String::from_utf8_lossy(&asked[..start]).to_lowercase();
        let length = head
            .split("content-length: ")
            .nth(1)
            .and_then(|rest| rest.lines().next());
        let length: usize = length.and_then(|value| value.trim().parse().ok()).unwrap_or(0);
        if asked.len() >= start + 4 + length {
            break serde_json::from_slice::<serde_json::Value>(&asked[start + 4..start + 4 + length]).unwrap();
        }
    };
    let mut vectors = vectors.lock().await;
    let texts = serde_json::from_value(body["input"].clone()).expect("a list of texts");
    let (status, body) = match vectors.0.embed(texts).await {
        Ok(found) => ("200 OK", serde_json::json!({ "embeddings": found })),
        Err(missing) => {
            vectors.1.push(missing.clone());
            ("500 Internal Server Error", serde_json::json!({ "error": missing }))
        }
    };
    let body = body.to_string();
    let head = format!(
        "HTTP/1.1 {status}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all((head + &body).as_bytes()).await;
}

/// Prints what moved since the run kept with `REPOMEMO_RETRIEVAL_KEEP=1`, so that a change of ranking is read by its effect.
fn compare(run: &Run) {
    let path = std::env::temp_dir().join(format!("repomemo-retrieval-kept-{}.txt", database()));
    let mut now: BTreeMap<String, &str> = BTreeMap::new();
    for ((search, _), score) in run {
        for (question, places) in &score.places {
            now.insert(format!("{search}: {question}"), places);
        }
    }
    if std::env::var("REPOMEMO_RETRIEVAL_KEEP").as_deref() == Ok("1") {
        let lines: String = now
            .iter()
            .map(|(name, places)| format!("{name} | {places}\n"))
            .collect();
        std::fs::write(&path, lines).unwrap();
        println!("\nKept, to compare the next runs with.");
        return;
    }
    let Ok(kept) = std::fs::read_to_string(&path) else {
        return;
    };
    println!("\nMoved since the kept run (place of each answer, before and now):");
    for (name, before, places, moved) in moves(&kept, &now) {
        println!("  {moved} {name}: {before} -> {places}");
    }
}

/// The questions whose answers stand elsewhere, the ones that got worse first.
fn moves<'a>(kept: &'a str, now: &BTreeMap<String, &'a str>) -> Vec<(&'a str, &'a str, &'a str, &'static str)> {
    // A place of the first ten is worth more the higher it is, and one that is missing nothing.
    let worth = |places: &str| -> f64 {
        let one = |place: &str| place.parse::<f64>().map_or(0.0, |place| 1.0 / place);
        places.split(',').map(one).sum()
    };
    let mut all: Vec<_> = kept
        .lines()
        .filter_map(|line| line.rsplit_once(" | "))
        .filter_map(|(name, before)| Some((name, before, *now.get(name)?)))
        .filter(|(_, before, places)| before != places)
        .map(|(name, before, places)| {
            let change = worth(places) - worth(before);
            let moved = match change {
                _ if change.abs() < 1e-9 => "moved ",
                _ if change < 0.0 => "worse ",
                _ => "better",
            };
            (name, before, places, moved)
        })
        .collect();
    all.sort_by_key(|(name, _, _, moved)| {
        (
            ["worse ", "moved ", "better"].iter().position(|one| one == moved),
            *name,
        )
    });
    all
}

#[test]
fn a_comparison_names_what_got_worse_first() {
    let now = BTreeMap::from([
        ("page: a".to_owned(), "1"),
        ("page: b".to_owned(), "3,-"),
        ("page: c".to_owned(), "2"),
        ("page: d".to_owned(), "2,1"),
    ]);
    let found = moves(
        "page: a | -\npage: b | 1,4\npage: c | 2\npage: d | 1,2\npage: gone | 1\n",
        &now,
    );
    assert_eq!(
        found,
        [
            ("page: b", "1,4", "3,-", "worse "),
            ("page: d", "1,2", "2,1", "moved "),
            ("page: a", "-", "1", "better")
        ]
    );
}

const FLOORS: &str = "retrieval_eval/floors.txt";

fn database() -> &'static str {
    if postgres().is_some() {
        "PostgreSQL"
    } else {
        "SQLite"
    }
}

/// The groups that fell below what `floors.txt` records for this database.
fn below_floors(run: &Run) -> Vec<String> {
    let mut worse = Vec::new();
    let mut held = 0;
    for line in read(FLOORS).lines() {
        let [on, search, group, recall, mrr] = line.split(" | ").collect::<Vec<_>>()[..] else {
            continue;
        };
        if on != database() {
            continue;
        }
        let Some(score) = run.get(&(search.to_owned(), group.to_owned())) else {
            continue;
        };
        held += 1;
        for (figure, got, floor) in [("recall at 10", score.recall_10, recall), ("MRR", score.mrr, mrr)] {
            if got < floor.parse::<f64>().unwrap() {
                worse.push(format!("{on}, {search}, {group}: {figure} is {got:.3}, below {floor}"));
            }
        }
    }
    assert_eq!(held, run.len(), "every group has a floor on {}", database());
    worse
}

/// Writes what this run got as the floors of its database, rounded down, and leaves those of the other.
fn write_floors(run: &Run) {
    let down = |figure: f64| (figure * 100.0 + 1e-9).floor() / 100.0;
    let mut text: String = read(FLOORS)
        .lines()
        .filter(|line| !line.starts_with(&format!("{} | ", database())))
        .map(|line| format!("{line}\n"))
        .collect();
    for ((search, group), score) in run {
        let (recall, mrr) = (down(score.recall_10), down(score.mrr));
        text.push_str(&format!(
            "{} | {search} | {group} | {recall:.2} | {mrr:.2}\n",
            database()
        ));
    }
    std::fs::write(format!("{DIRECTORY}/{FLOORS}"), text).unwrap();
}

fn print(run: &Run) {
    println!("\n| Search | Questions | Recall at 5 | Recall at 10 | MRR | nDCG at 10 | Nothing found | Time |");
    println!("|---|---|---|---|---|---|---|---|");
    for ((search, group), score) in run {
        println!(
            "| {search} | {group} | {:.2} | {:.2} | {:.2} | {:.2} | {:.0}% | {:.0} ms |",
            score.recall_5,
            score.recall_10,
            score.mrr,
            score.ndcg_10,
            score.nothing * 100.0,
            score.ms
        );
    }
}

/// Each question names a passage that is there, so that a search which misses it is wrong and not the question.
fn every_question_has_its_answer(loaded: &Loaded) {
    let questions = questions();
    let mut groups: HashMap<&str, usize> = HashMap::new();
    for question in &questions {
        *groups.entry(&question.group).or_default() += 1;
        for (file, words) in &question.answers {
            let passages = loaded.passages.get(file);
            let passages = passages.unwrap_or_else(|| panic!("{}: no file {file}", question.text));
            assert!(
                passages.iter().any(|passage| answers(words, passage)),
                "{}: no passage of {file} holds \"{words}\"",
                question.text
            );
        }
    }
    assert_eq!(groups.len(), 8);
    assert!(groups.values().all(|count| *count == 15), "{groups:?}");
}

fn every_file_has_its_words(loaded: &Loaded) {
    let written = documents();
    assert!(
        (140..=170).contains(&loaded.passages.len()),
        "{} files",
        loaded.passages.len()
    );
    assert_eq!(loaded.passages.len(), written.len(), "every file has a name of its own");
    for kind in [
        "md", "note", "pdf", "docx", "xlsx", "pptx", "issue", "eml", "rs", "py", "yaml",
    ] {
        assert!(
            written
                .iter()
                .any(|document| document.name.ends_with(&format!(".{kind}"))),
            "{kind}"
        );
    }
    for document in &written {
        let read = loaded.passages[&document.name]
            .join(" ")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        // Its last plain word: a reader that loses a page, a sheet or a slide loses it.
        let word = document
            .text
            .split_whitespace()
            .rev()
            .find(|word| word.chars().all(char::is_alphabetic))
            .unwrap();
        assert!(
            read.contains(word),
            "{}: \"{word}\" is not in what was read: {read}",
            document.name
        );
    }
}
