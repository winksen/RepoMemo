//! The server serving the built web app itself (`REPOMEMO_WEB_DIR`, V0.4.20), for a single-process install: one
//! program, one port, no web server in front. Off by default. It answers what the API does not: a file of the folder, the
//! page for a client route, `/config.json` for this host, with the same headers the web image sends.

use std::{
    collections::HashMap,
    path::{Component, Path, PathBuf},
};

use axum::{
    body::{Body, Bytes},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
};
use sha2::{Digest, Sha256};

use crate::ServerConfig;

/// Whether the API answers a path: everything under `/v1/` and the health routes.
pub(crate) fn is_api_path(path: &str) -> bool {
    path == "/v1" || path.starts_with("/v1/") || path == "/health" || path.starts_with("/health/")
}

/// What `/config.json` says when the server is also the web host: the API is the page's own host.
pub(crate) fn config_json(product_name: &str) -> String {
    serde_json::json!({ "apiUrl": "", "productName": product_name }).to_string()
}

/// The file a request path names inside `root`, if it is a plain file there. A path with `..`, a drive, a
/// backslash or a NUL, or one that leaves the folder through a link, names nothing.
pub(crate) fn file_for(root: &Path, request_path: &str) -> Option<PathBuf> {
    let relative = request_path.trim_start_matches('/');
    if relative.is_empty() || relative.contains(['\\', '\0']) {
        return None;
    }
    let mut path = root.to_path_buf();
    for component in Path::new(relative).components() {
        match component {
            Component::Normal(part) => path.push(part),
            _ => return None,
        }
    }
    let resolved = path.canonicalize().ok()?;
    let root = root.canonicalize().ok()?;
    (resolved.starts_with(&root) && resolved.is_file()).then_some(resolved)
}

/// The media type of a file from its extension.
pub(crate) fn content_type(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("html") => "text/html; charset=utf-8",
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("json" | "map") => "application/json",
        Some("svg") => "image/svg+xml",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        Some("ico") => "image/x-icon",
        Some("woff2") => "font/woff2",
        Some("woff") => "font/woff",
        Some("txt") => "text/plain; charset=utf-8",
        Some("wasm") => "application/wasm",
        _ => "application/octet-stream",
    }
}

/// One built file, held in memory with the compressed copies the build wrote beside it (V0.11.49).
struct Held {
    plain: Bytes,
    brotli: Option<Bytes>,
    gzip: Option<Bytes>,
    /// The start of the plain bytes' SHA-256; each encoding's `ETag` is made from it.
    hash: String,
    kind: &'static str,
}

/// The web app's files as they were when the server started: a folder replaced under a running server is picked up
/// by the next start.
pub(crate) struct WebFiles {
    files: HashMap<String, Held>,
    /// The policy the build wrote beside the page.
    policy: Option<HeaderValue>,
}

impl WebFiles {
    pub(crate) fn load(root: &Path) -> std::io::Result<Self> {
        let mut names = Vec::new();
        list(root, "", &mut names)?;
        let mut files = HashMap::new();
        for name in &names {
            // A copy of a file that is here is that file's, not a file of its own.
            if let Some(base) = name.strip_suffix(".br").or_else(|| name.strip_suffix(".gz")) {
                if names.iter().any(|other| other == base) {
                    continue;
                }
            }
            let Some(path) = file_for(root, name) else {
                continue;
            };
            let plain = Bytes::from(std::fs::read(&path)?);
            let copy = |suffix: &str| {
                file_for(root, &format!("{name}{suffix}"))
                    .and_then(|copy| std::fs::read(copy).ok())
                    .map(Bytes::from)
            };
            let digest = Sha256::digest(&plain);
            files.insert(
                name.clone(),
                Held {
                    brotli: copy(".br"),
                    gzip: copy(".gz"),
                    hash: hex::encode(&digest[..16]),
                    kind: content_type(&path),
                    plain,
                },
            );
        }
        let policy = std::fs::read_to_string(root.join("content-security-policy.txt"))
            .ok()
            .and_then(|policy| HeaderValue::from_str(policy.trim()).ok());
        Ok(Self { files, policy })
    }
}

/// Every file under `folder`, named as a request path would name it.
fn list(folder: &Path, prefix: &str, found: &mut Vec<String>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(folder)? {
        let entry = entry?;
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            continue;
        };
        let path = format!("{prefix}/{name}");
        if entry.file_type()?.is_dir() {
            list(&entry.path(), &path, found)?;
        } else {
            found.push(path);
        }
    }
    Ok(())
}

/// Whether `Accept-Encoding` takes the coding: named, and not with `q=0`.
fn accepts(headers: &HeaderMap, coding: &str) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .any(|offer| {
            let mut parts = offer.split(';');
            let named = parts
                .next()
                .is_some_and(|name| name.trim().eq_ignore_ascii_case(coding));
            let refused = parts.any(|part| {
                part.trim()
                    .strip_prefix("q=")
                    .and_then(|q| q.parse::<f32>().ok())
                    .is_some_and(|q| q <= 0.0)
            });
            named && !refused
        })
}

/// Whether `If-None-Match` names the representation the reader would be sent.
fn matches_etag(headers: &HeaderMap, etag: &str) -> bool {
    headers
        .get_all(header::IF_NONE_MATCH)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(','))
        .map(str::trim)
        .any(|offer| offer == "*" || offer.trim_start_matches("W/") == etag)
}

/// The page, a file or a refusal for a request the API does not answer.
pub(crate) fn respond(
    config: &ServerConfig,
    web: &WebFiles,
    method: Method,
    path: &str,
    request: &HeaderMap,
) -> Response {
    let head = method == Method::HEAD;
    if method != Method::GET && !head {
        return (StatusCode::METHOD_NOT_ALLOWED, [(header::ALLOW, "GET, HEAD")]).into_response();
    }
    let mut status = StatusCode::OK;
    let mut etag = None;
    let mut encoding = None;
    let mut varies = false;
    let (body, kind, cache) = if path == "/config.json" {
        (
            Bytes::from(config_json(&config.product_name)),
            "application/json",
            "no-store",
        )
    } else {
        let cache = if path.starts_with("/assets/") && web.files.contains_key(path) {
            "public, max-age=31536000, immutable"
        } else {
            "no-cache"
        };
        let held = match web.files.get(path) {
            Some(held) => held,
            // A missing file with an extension is missing; only client routes get the page.
            None if Path::new(path).extension().is_some() => return StatusCode::NOT_FOUND.into_response(),
            None => match web.files.get("/index.html") {
                Some(page) => page,
                None => return StatusCode::NOT_FOUND.into_response(),
            },
        };
        varies = held.brotli.is_some() || held.gzip.is_some();
        let (bytes, coding) = match (&held.brotli, &held.gzip) {
            (Some(bytes), _) if accepts(request, "br") => (bytes, Some("br")),
            (_, Some(bytes)) if accepts(request, "gzip") => (bytes, Some("gzip")),
            _ => (&held.plain, None),
        };
        // A strong tag names these exact bytes, so each encoding has its own.
        let tag = match coding {
            Some(coding) => format!("\"{}-{coding}\"", held.hash),
            None => format!("\"{}\"", held.hash),
        };
        if matches_etag(request, &tag) {
            status = StatusCode::NOT_MODIFIED;
        }
        etag = HeaderValue::from_str(&tag).ok();
        encoding = coding;
        (bytes.clone(), held.kind, cache)
    };
    let empty = head || status == StatusCode::NOT_MODIFIED;
    let mut response = Response::new(if empty { Body::empty() } else { Body::from(body) });
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(header::CONTENT_TYPE, HeaderValue::from_static(kind));
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static(cache));
    if let Some(etag) = etag {
        headers.insert(header::ETAG, etag);
    }
    if let Some(encoding) = encoding {
        headers.insert(header::CONTENT_ENCODING, HeaderValue::from_static(encoding));
    }
    if varies {
        headers.insert(header::VARY, HeaderValue::from_static("Accept-Encoding"));
    }
    headers.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    headers.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    headers.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    // The same isolation as the API's answers (V0.11.39).
    for (name, value) in crate::security::isolation_headers("/") {
        headers.insert(
            axum::http::HeaderName::from_static(name),
            HeaderValue::from_static(value),
        );
    }
    if kind.starts_with("text/html") {
        if let Some(policy) = &web.policy {
            headers.insert(header::CONTENT_SECURITY_POLICY, policy.clone());
        }
    }
    if config
        .public_url
        .as_deref()
        .is_some_and(|url| url.starts_with("https://"))
    {
        headers.insert(
            header::STRICT_TRANSPORT_SECURITY,
            HeaderValue::from_static("max-age=31536000"),
        );
    }
    response
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> PathBuf {
        let root = std::env::temp_dir().join(format!("repomemo-web-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(root.join("assets")).unwrap();
        std::fs::write(root.join("index.html"), "<div id=\"root\"></div>").unwrap();
        std::fs::write(root.join("assets").join("app-abc123.js"), "console.log(1)").unwrap();
        std::fs::write(root.join("content-security-policy.txt"), "default-src 'self'\n").unwrap();
        root
    }

    #[test]
    fn the_api_paths_are_the_versioned_routes_and_the_health_ones() {
        for path in ["/v1", "/v1/workspaces", "/health", "/health/ready"] {
            assert!(is_api_path(path), "{path}");
        }
        for path in ["/", "/workspaces/1", "/v10", "/healthy", "/assets/app.js"] {
            assert!(!is_api_path(path), "{path}");
        }
    }

    #[test]
    fn only_plain_files_inside_the_folder_are_found() {
        let root = folder();
        assert!(file_for(&root, "/assets/app-abc123.js").is_some());
        assert!(file_for(&root, "/index.html").is_some());
        for path in [
            "/",
            "/assets",
            "/../secret",
            "/assets/../../secret",
            "/a\\b",
            "/missing.js",
            "//etc/passwd",
        ] {
            assert!(file_for(&root, path).is_none(), "{path}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_config_for_this_host_has_no_api_address() {
        let value: serde_json::Value = serde_json::from_str(&config_json("Acme Memo")).unwrap();
        assert_eq!(value["apiUrl"], "");
        assert_eq!(value["productName"], "Acme Memo");
    }

    #[test]
    fn the_etag_answers_304_and_brotli_is_sent_to_who_takes_it() {
        let root = folder();
        std::fs::write(root.join("assets").join("app-abc123.js.br"), b"brotli bytes").unwrap();
        let web = WebFiles::load(&root).unwrap();
        let config = ServerConfig::for_test(root.clone());
        let ask = |headers: &HeaderMap| respond(&config, &web, Method::GET, "/assets/app-abc123.js", headers);

        let plain = ask(&HeaderMap::new());
        assert!(plain.headers().get(header::CONTENT_ENCODING).is_none());
        let mut takes = HeaderMap::new();
        takes.insert(header::ACCEPT_ENCODING, HeaderValue::from_static("gzip, br"));
        let compressed = ask(&takes);
        assert_eq!(compressed.headers()[header::CONTENT_ENCODING], "br");
        assert_ne!(compressed.headers()[header::ETAG], plain.headers()[header::ETAG]);

        takes.insert(header::IF_NONE_MATCH, compressed.headers()[header::ETAG].clone());
        assert_eq!(ask(&takes).status(), StatusCode::NOT_MODIFIED);
        takes.insert(header::ACCEPT_ENCODING, HeaderValue::from_static("br;q=0"));
        assert_eq!(ask(&takes).status(), StatusCode::OK, "another representation");
        // The copy is not a file of its own.
        assert!(!web.files.contains_key("/assets/app-abc123.js.br"));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn media_types_follow_the_extension() {
        assert_eq!(content_type(Path::new("a.js")), "text/javascript; charset=utf-8");
        assert_eq!(content_type(Path::new("a.CSS")), "text/css; charset=utf-8");
        assert_eq!(content_type(Path::new("a.woff2")), "font/woff2");
        assert_eq!(content_type(Path::new("a.unknown")), "application/octet-stream");
    }
}
