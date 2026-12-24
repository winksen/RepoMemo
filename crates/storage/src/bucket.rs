//! Files in an S3-compatible object store (V0.12.147), with the HTTP client the server has already and AWS signature version 4.
//! Only four requests are needed: `PUT`, `GET`, `HEAD` and `DELETE` of one object, always by path (`<address>/<bucket>/<key>`),
//! which every compatible server understands. The SHA-256 that the signature covers is the name of the content, so the store
//! itself refuses one that changed on its way.

use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::{DateTime, Utc};
use reqwest::{Method, Response, StatusCode, Url};
use ring::hmac;
use sha2::{Digest, Sha256};

/// Where the bucket is and how to sign in to it.
#[derive(Clone)]
pub struct BucketConfig {
    /// The address with the bucket's name as its path: `https://s3.eu-west-1.amazonaws.com/my-bucket`.
    pub url: String,
    pub region: String,
    pub access_key: String,
    pub secret_key: String,
    /// The files are on their way back to the disk: nothing new is put in the bucket, and what it still has is read.
    pub leaving: bool,
}

impl std::fmt::Debug for BucketConfig {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BucketConfig")
            .field("url", &self.url)
            .field("region", &self.region)
            .field("leaving", &self.leaving)
            .finish_non_exhaustive()
    }
}

impl BucketConfig {
    /// The address without a slash at its end, or why it is not one.
    pub fn check_url(url: &str) -> Result<String> {
        let parsed = Url::parse(url).context("it is not a web address")?;
        if !matches!(parsed.scheme(), "http" | "https") || parsed.host_str().is_none() {
            bail!("it must begin with https:// (or http:// on a private network)");
        }
        if !parsed.username().is_empty() || parsed.password().is_some() || parsed.query().is_some() {
            bail!("it must hold no key and no query; the keys have settings of their own");
        }
        let path = parsed.path().trim_matches('/');
        let plain = |character: char| character.is_ascii_alphanumeric() || "-._/".contains(character);
        if path.is_empty() || !path.chars().all(plain) {
            bail!("it must end with the bucket's name, as in https://s3.example.com/my-bucket");
        }
        Ok(url.trim_end_matches('/').to_owned())
    }
}

const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
/// How often a request is made before it counts as failed; the store may be restarting.
const ATTEMPTS: u32 = 3;

/// The objects of one environment, under a prefix of its own.
#[derive(Clone)]
pub(crate) struct Bucket {
    config: BucketConfig,
    prefix: String,
    client: reqwest::Client,
}

impl std::fmt::Debug for Bucket {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}/{}", self.config.url, self.prefix)
    }
}

/// What is sent with a `PUT`.
pub(crate) enum Content<'a> {
    None,
    Bytes(&'a [u8]),
    File(&'a std::path::Path),
}

impl Bucket {
    pub fn new(config: BucketConfig, prefix: String) -> Result<Self> {
        let client = reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(10))
            // Between two pieces of an answer; a large file may take as long as it needs.
            .read_timeout(Duration::from_secs(60))
            .redirect(reqwest::redirect::Policy::none())
            .build()?;
        Ok(Self { config, prefix, client })
    }

    pub fn url(&self) -> &str {
        &self.config.url
    }

    /// Whether new contents go here.
    pub fn takes_new(&self) -> bool {
        !self.config.leaving
    }

    /// Writes, finds and deletes an object, so wrong keys and missing rights stop the start and not the first upload.
    pub async fn check(&self) -> Result<()> {
        let tried = async {
            let probe = "ffff";
            let content = hex::encode(Sha256::digest(b"RepoMemo"));
            let sent = self
                .send(Method::PUT, probe, &content, None, Content::Bytes(b"RepoMemo"))
                .await?;
            expect(sent).await?;
            if self.size(probe).await? != Some(8) {
                bail!("a file that was just written is not there");
            }
            self.remove(probe).await?;
            // Without the right to list the bucket, what is missing is answered as forbidden.
            if self.size(probe).await?.is_some() {
                bail!("a file that was just deleted is still there; turn the bucket's object lock off");
            }
            Ok(())
        };
        tried
            .await
            .with_context(|| format!("The bucket at {} cannot be used", self.config.url))
    }

    pub async fn size(&self, hash: &str) -> Result<Option<u64>> {
        let answer = self.send(Method::HEAD, hash, EMPTY_SHA256, None, Content::None).await?;
        if answer.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        // An answer to HEAD has no body, so its length is only in the header.
        let length = answer
            .headers()
            .get(reqwest::header::CONTENT_LENGTH)
            .and_then(|value| value.to_str().ok()?.parse().ok());
        expect(answer).await?;
        length
            .map(Some)
            .context("the object store does not say how large a file is")
    }

    pub async fn put(&self, hash: &str, content: Content<'_>) -> Result<()> {
        expect(self.send(Method::PUT, hash, hash, None, content).await?).await?;
        Ok(())
    }

    /// Reads a content from its start, or only its first bytes; `None` when it is not there.
    pub async fn get(&self, hash: &str, first: Option<u64>) -> Result<Option<Response>> {
        let range = first.map(|limit| format!("bytes=0-{}", limit.max(1) - 1));
        let answer = self
            .send(Method::GET, hash, EMPTY_SHA256, range.as_deref(), Content::None)
            .await?;
        if answer.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        Ok(Some(expect(answer).await?))
    }

    pub async fn remove(&self, hash: &str) -> Result<()> {
        let answer = self
            .send(Method::DELETE, hash, EMPTY_SHA256, None, Content::None)
            .await?;
        if answer.status() != StatusCode::NOT_FOUND {
            expect(answer).await?;
        }
        Ok(())
    }

    /// Makes a signed request, again when the store did not answer or was not able to. Each of the four has the same effect twice.
    async fn send(
        &self,
        method: Method,
        hash: &str,
        content_sha256: &str,
        range: Option<&str>,
        content: Content<'_>,
    ) -> Result<Response> {
        let url = Url::parse(&format!("{}/{}/{hash}", self.config.url, self.prefix))?;
        let mut attempt = 1;
        loop {
            let (length, body) = match content {
                Content::None => (None, None),
                Content::Bytes(bytes) => (Some(bytes.len() as u64), Some(reqwest::Body::from(bytes.to_vec()))),
                Content::File(path) => {
                    let file = tokio::fs::File::open(path).await?;
                    (Some(file.metadata().await?.len()), Some(reqwest::Body::from(file)))
                }
            };
            let signed = sign(&self.config, &method, &url, content_sha256, range, Utc::now())?;
            let mut request = self.client.request(method.clone(), url.clone());
            for (name, value) in signed {
                request = request.header(name, value);
            }
            if let Some(length) = length {
                request = request.header(reqwest::header::CONTENT_LENGTH, length);
            }
            if let Some(body) = body {
                request = request.body(body);
            }
            let answer = request.send().await;
            let passing = match &answer {
                Ok(answer) => answer.status().is_server_error() || answer.status() == StatusCode::TOO_MANY_REQUESTS,
                Err(_) => true,
            };
            if !passing || attempt == ATTEMPTS {
                return answer.context("the object store did not answer");
            }
            tokio::time::sleep(Duration::from_millis(300 * u64::from(attempt * attempt))).await;
            attempt += 1;
        }
    }
}

/// The answer when it is a good one, else what the store said is wrong.
async fn expect(answer: Response) -> Result<Response> {
    let status = answer.status();
    if status.is_success() {
        return Ok(answer);
    }
    let text = answer.text().await.unwrap_or_default();
    let code = text
        .split_once("<Code>")
        .and_then(|(_, rest)| rest.split_once("</Code>"))
        .map_or("", |(code, _)| code);
    let hint = if status == StatusCode::FORBIDDEN {
        "; check the two keys and the region, and that they may list the bucket and read, write and delete its objects"
    } else {
        ""
    };
    bail!("the object store answered {status} {code}{hint}");
}

/// The headers of a request, its signature among them (AWS signature version 4).
fn sign(
    config: &BucketConfig,
    method: &Method,
    url: &Url,
    content_sha256: &str,
    range: Option<&str>,
    now: DateTime<Utc>,
) -> Result<Vec<(&'static str, String)>> {
    let host = url.host_str().context("the address has no host")?;
    let host = match url.port() {
        Some(port) => format!("{host}:{port}"),
        None => host.to_owned(),
    };
    let time = now.format("%Y%m%dT%H%M%SZ").to_string();
    let day = &time[..8];
    // In the order of their names, as the signature wants them.
    let mut headers = vec![("host", host)];
    headers.extend(range.map(|range| ("range", range.to_owned())));
    headers.push(("x-amz-content-sha256", content_sha256.to_owned()));
    headers.push(("x-amz-date", time.clone()));

    let names = headers.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(";");
    let lines: String = headers
        .iter()
        .map(|(name, value)| format!("{name}:{value}\n"))
        .collect();
    let request = format!("{method}\n{}\n\n{lines}\n{names}\n{content_sha256}", url.path());
    let scope = format!("{day}/{}/s3/aws4_request", config.region);
    let text = format!(
        "AWS4-HMAC-SHA256\n{time}\n{scope}\n{}",
        hex::encode(Sha256::digest(request.as_bytes()))
    );
    let mut key = format!("AWS4{}", config.secret_key).into_bytes();
    for part in [day, &config.region, "s3", "aws4_request"] {
        key = keyed(&key, part);
    }
    let signature = hex::encode(keyed(&key, &text));
    headers.push((
        "authorization",
        format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope},SignedHeaders={names},Signature={signature}",
            config.access_key
        ),
    ));
    Ok(headers)
}

fn keyed(key: &[u8], text: &str) -> Vec<u8> {
    hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, key), text.as_bytes())
        .as_ref()
        .to_vec()
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    use super::*;

    type Objects = Arc<Mutex<HashMap<String, Vec<u8>>>>;

    pub(crate) fn config(url: String) -> BucketConfig {
        BucketConfig {
            url,
            region: "us-east-1".into(),
            access_key: "AKIAIOSFODNN7EXAMPLE".into(),
            secret_key: "wJalrXUtnFEMI/K7MDENG/bPxRfiCYEXAMPLEKEY".into(),
            leaving: false,
        }
    }

    /// An object store for one test: it keeps what it is given in memory, wants a signature, refuses content that is not what its
    /// header says, and fails the first request.
    pub(crate) async fn object_store() -> (String, Objects) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/files", listener.local_addr().unwrap());
        let objects = Objects::default();
        let kept = objects.clone();
        tokio::spawn(async move {
            let mut first = true;
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut head = Vec::new();
                while !head.ends_with(b"\r\n\r\n") {
                    let Ok(byte) = socket.read_u8().await else { break };
                    head.push(byte);
                }
                let head = String::from_utf8(head).unwrap();
                let header = |name: &str| {
                    head.lines().find_map(|line| {
                        let (found, value) = line.split_once(": ")?;
                        found.eq_ignore_ascii_case(name).then(|| value.to_owned())
                    })
                };
                let mut line = head.split(' ');
                let (method, path) = (line.next().unwrap(), line.next().unwrap_or_default().to_owned());
                let mut body = vec![0; header("content-length").map_or(0, |length| length.parse().unwrap())];
                socket.read_exact(&mut body).await.unwrap();
                let sums =
                    method != "PUT" || header("x-amz-content-sha256") == Some(hex::encode(Sha256::digest(&body)));
                let signed = header("authorization").is_some_and(|value| value.contains("/us-east-1/s3/aws4_request"));
                let (status, answer) = {
                    let mut objects = kept.lock().unwrap();
                    match method {
                        _ if std::mem::take(&mut first) => ("503 Slow Down", Vec::new()),
                        _ if !sums || !signed => {
                            ("403 Forbidden", b"<Error><Code>AccessDenied</Code></Error>".to_vec())
                        }
                        "PUT" => {
                            objects.insert(path, body);
                            ("200 OK", Vec::new())
                        }
                        "DELETE" => {
                            objects.remove(&path);
                            ("204 No Content", Vec::new())
                        }
                        _ => match (objects.get(&path), header("range")) {
                            (None, _) => ("404 Not Found", Vec::new()),
                            (Some(found), None) => ("200 OK", found.clone()),
                            (Some(found), Some(range)) => {
                                let last: usize = range.rsplit('-').next().unwrap().parse().unwrap();
                                ("206 Partial Content", found[..found.len().min(last + 1)].to_vec())
                            }
                        },
                    }
                };
                let length = answer.len();
                let head_only = method == "HEAD";
                let _ = socket
                    .write_all(
                        format!("HTTP/1.1 {status}\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n")
                            .as_bytes(),
                    )
                    .await;
                if !head_only {
                    let _ = socket.write_all(&answer).await;
                }
                let _ = socket.shutdown().await;
            }
        });
        (url, objects)
    }

    /// The example of AWS's own description of the signature: "GET Object" of a part of a file.
    #[test]
    fn a_request_is_signed_as_aws_describes_it() {
        let url = Url::parse("https://examplebucket.s3.amazonaws.com/test.txt").unwrap();
        let at = "2013-05-24T00:00:00Z".parse().unwrap();
        let headers = sign(
            &config(String::new()),
            &Method::GET,
            &url,
            EMPTY_SHA256,
            Some("bytes=0-9"),
            at,
        )
        .unwrap();
        let (_, authorization) = headers.last().unwrap();
        assert!(
            authorization.ends_with("Signature=f0e8bdb87c964420e857bd35b5d6ed310bd44f0170aba48dd91039c6036bdb41"),
            "{authorization}"
        );
    }

    #[test]
    fn an_address_names_a_bucket_and_no_key() {
        assert_eq!(
            BucketConfig::check_url("https://s3.example.com/files/").unwrap(),
            "https://s3.example.com/files"
        );
        for wrong in [
            "s3.example.com/files",
            "ftp://s3.example.com/files",
            "https://s3.example.com",
            "https://key:secret@s3.example.com/files",
            "https://s3.example.com/files?x=1",
            "https://s3.example.com/my%20files",
        ] {
            assert!(BucketConfig::check_url(wrong).is_err(), "{wrong}");
        }
    }
}
