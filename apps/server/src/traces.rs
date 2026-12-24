//! Traces for operators (V0.12.192): with `REPOMEMO_TRACES_URL` set, each request and each indexed file is sent to an OpenTelemetry
//! collector (OTLP over HTTP, as JSON) with the database statements and AI provider calls it waited for. A span has a name of ours, a
//! time and the reference of the request: no address, id, text or statement of anybody.

use std::{
    future::Future,
    sync::{Mutex, OnceLock, PoisonError},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use serde_json::{json, Value};
use tokio::sync::mpsc;

/// Spans waiting to be sent; past it new ones are dropped, so a collector that is away costs nothing.
const WAITING: usize = 10_000;
const BATCH: usize = 500;
/// The parts kept of one piece of work.
const PARTS: usize = 200;

static SENDER: OnceLock<mpsc::Sender<Value>> = OnceLock::new();

struct Part {
    name: String,
    end: SystemTime,
    took: Duration,
}

tokio::task_local! {
    static PARTS_OF_THIS: Mutex<Vec<Part>>;
}

/// Starts sending to the collector at `url`.
pub(crate) fn start(url: &str) {
    let (sender, mut receiver) = mpsc::channel::<Value>(WAITING);
    if SENDER.set(sender).is_err() {
        return;
    }
    repomemo_domain::timings::on_observe(|work, label, took| {
        let _ = PARTS_OF_THIS.try_with(|parts| {
            let mut parts = parts.lock().unwrap_or_else(PoisonError::into_inner);
            if parts.len() < PARTS && matches!(work, "database" | "provider") {
                parts.push(Part {
                    name: format!("{work} {label}"),
                    end: SystemTime::now(),
                    took,
                });
            }
        });
    });
    let url = url.to_owned();
    tokio::spawn(async move {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(10))
            .build()
            .unwrap_or_default();
        let mut failing = false;
        let mut spans = Vec::new();
        while receiver.recv_many(&mut spans, BATCH).await > 0 {
            let sent = client.post(&url).json(&body(std::mem::take(&mut spans))).send().await;
            let problem = match sent.and_then(reqwest::Response::error_for_status) {
                Ok(_) => None,
                Err(error) => Some(error.without_url().to_string()),
            };
            if let (Some(problem), false) = (&problem, failing) {
                tracing::warn!(%problem, "Traces do not reach the collector (REPOMEMO_TRACES_URL); they are dropped until they do");
            }
            failing = problem.is_some();
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    });
}

fn body(spans: Vec<Value>) -> Value {
    let text = |key: &str, value: &str| json!({ "key": key, "value": { "stringValue": value } });
    json!({ "resourceSpans": [{
        "resource": { "attributes": [text("service.name", "repomemo"), text("service.version", crate::BUILD.version)] },
        "scopeSpans": [{ "scope": { "name": "repomemo" }, "spans": spans }],
    }] })
}

/// Does `work` and, when traces are on, sends how long it and its parts took. `failed` says of its answer whether it went wrong.
pub(crate) async fn record<T>(name: &str, work: impl Future<Output = T>, failed: impl FnOnce(&T) -> bool) -> T {
    let Some(sender) = SENDER.get() else {
        return work.await;
    };
    let (began, started) = (SystemTime::now(), Instant::now());
    let (answer, parts) = PARTS_OF_THIS
        .scope(Mutex::default(), async {
            let answer = work.await;
            let parts =
                PARTS_OF_THIS.with(|parts| std::mem::take(&mut *parts.lock().unwrap_or_else(PoisonError::into_inner)));
            (answer, parts)
        })
        .await;
    for span in spans(name, began, started.elapsed(), &parts, failed(&answer)) {
        let _ = sender.try_send(span);
    }
    answer
}

fn spans(name: &str, began: SystemTime, took: Duration, parts: &[Part], failed: bool) -> Vec<Value> {
    let nanos = |time: SystemTime| {
        time.duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
            .to_string()
    };
    let span_id = || uuid::Uuid::new_v4().simple().to_string()[..16].to_owned();
    let (trace, whole) = (uuid::Uuid::new_v4().simple().to_string(), span_id());
    let mut spans = vec![json!({
        "traceId": trace,
        "spanId": whole,
        "name": name,
        "kind": 2,
        "startTimeUnixNano": nanos(began),
        "endTimeUnixNano": nanos(began + took),
        "status": { "code": if failed { 2 } else { 0 } },
        "attributes": crate::request_id::current()
            .map(|id| json!({ "key": "request.id", "value": { "stringValue": id } }))
            .into_iter()
            .collect::<Vec<_>>(),
    })];
    spans.extend(parts.iter().map(|part| {
        json!({
            "traceId": trace,
            "spanId": span_id(),
            "parentSpanId": whole,
            "name": part.name,
            "kind": 3,
            "startTimeUnixNano": nanos(part.end - part.took),
            "endTimeUnixNano": nanos(part.end),
        })
    }));
    spans
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_trace_is_the_work_and_its_parts() {
        let began = UNIX_EPOCH + Duration::from_secs(100);
        let part = Part {
            name: "database read".to_owned(),
            end: began + Duration::from_secs(2),
            took: Duration::from_secs(1),
        };
        let spans = spans("GET /v1/search", began, Duration::from_secs(3), &[part], true);
        assert_eq!(spans.len(), 2);
        assert_eq!(spans[0]["endTimeUnixNano"], "103000000000");
        assert_eq!(spans[0]["status"]["code"], 2);
        assert_eq!(spans[0]["traceId"].as_str().unwrap().len(), 32);
        assert_eq!(spans[1]["parentSpanId"], spans[0]["spanId"]);
        assert_eq!(spans[1]["startTimeUnixNano"], "101000000000");
        assert_eq!(
            body(spans)["resourceSpans"][0]["scopeSpans"][0]["spans"][1]["name"],
            "database read"
        );
    }
}
