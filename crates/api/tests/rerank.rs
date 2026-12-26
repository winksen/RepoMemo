//! Results put in the order of a reranking model (V0.14.97), which is played here.

use std::time::{Duration, Instant};

use repomemo_api::{RepoMemoCore, Reranker};
use repomemo_domain::SearchRequest;
use tokio::io::{AsyncReadExt, AsyncWriteExt};

/// A server that gives the later passages the higher scores, after `wait`.
async fn model(wait: Duration) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move {
        while let Ok((mut stream, _)) = listener.accept().await {
            let mut asked = Vec::new();
            let mut part = [0; 4096];
            let body = loop {
                let read = stream.read(&mut part).await.unwrap();
                asked.extend_from_slice(&part[..read]);
                let text = String::from_utf8_lossy(&asked);
                let whole = text.split_once("\r\n\r\n").map(|(_, body)| serde_json::from_str(body));
                if let Some(Ok(body)) = whole {
                    break body;
                }
                assert!(read > 0);
            };
            let body: serde_json::Value = body;
            let count = body["documents"].as_array().unwrap().len();
            let results: Vec<_> = (0..count)
                .map(|index| serde_json::json!({ "index": index, "relevance_score": index }))
                .collect();
            let answer = serde_json::json!({ "results": results }).to_string();
            tokio::time::sleep(wait).await;
            let head = format!(
                "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
                answer.len()
            );
            let _ = stream.write_all((head + &answer).as_bytes()).await;
        }
    });
    format!("http://{address}/v1/rerank")
}

#[tokio::test]
async fn the_model_puts_the_best_first_and_a_late_one_changes_nothing() {
    let directory = std::env::temp_dir().join(format!("repomemo-rerank-{}", std::process::id()));
    let core = RepoMemoCore::boot(directory.clone()).await.unwrap();
    let workspace = core.create_workspace("Rerank".to_owned()).await.unwrap().id;
    for (name, text) in [
        ("a.md", "crane crane crane"),
        ("b.md", "a crane near the old port"),
        ("c.md", "one crane"),
    ] {
        let file = core.import_upload(workspace.clone(), name.to_owned(), text.as_bytes().to_vec(), None);
        core.index_artifact(file.await.unwrap().id).await.unwrap();
    }
    let asked = SearchRequest {
        workspace_id: workspace,
        query: "crane".to_owned(),
        limit: Some(2),
        ..Default::default()
    };
    let names = |found: Vec<repomemo_domain::SearchResult>| found.into_iter().map(|hit| hit.title).collect::<Vec<_>>();
    let deep = SearchRequest {
        limit: Some(3),
        ..asked.clone()
    };
    let usual = names(core.search_workspace(deep).await.unwrap());
    let wait = Duration::from_millis(1_500);
    let quick = Reranker::new(&model(Duration::ZERO).await, "small", wait).unwrap();
    let core = core.with_reranker(Some(quick));
    let turned = names(core.search_workspace(asked.clone()).await.unwrap());
    assert_eq!(turned, [usual[2].clone(), usual[1].clone()]);

    let late = Reranker::new(
        &model(Duration::from_secs(20)).await,
        "small",
        Duration::from_millis(200),
    )
    .unwrap();
    let core = core.with_reranker(Some(late));
    let started = Instant::now();
    assert_eq!(names(core.search_workspace(asked).await.unwrap()), usual[..2]);
    assert!(started.elapsed() < Duration::from_secs(10));
    assert!(Reranker::new("https://example.com/v1/rerank", "small", wait).is_err());
    core.storage().close().await;
    let _ = std::fs::remove_dir_all(directory);
}
