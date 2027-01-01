use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine};
use repomemo_domain::{ProviderSettings, ProviderTestResult};
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};

mod builtin;
mod catalog;
mod chat;
mod claude;
#[cfg(test)]
mod contract;
mod fallback;
mod gpt;
mod openai;
mod providers;
mod secrets;

pub use builtin::{built_in, load_built_in, BuiltInModel, BUILT_IN, BUILT_IN_MODEL, VECTORS_FILE, WORDS_FILE};
pub use catalog::{
    connection_base_url, is_cloud_connection, list_connection_models, probe_connection, test_catalog_model,
    ConnectionReport, ListedModel, ModelCheck, ModelReport,
};
pub use chat::*;
use chat::{
    ollama_chat_body, ollama_chat_response, openai_ending, openrouter_chat_body, openrouter_chat_response, with_ending,
};
pub use claude::ClaudeProvider;
pub use fallback::{is_fallback_error, FallbackProvider};
pub use openai::OpenAiCompatibleProvider;
pub use providers::{default_allowed_hosts, ListedProvider};
pub use secrets::{mask_secrets, MARKER as SECRET_MARKER};

const DEFAULT_BASE_URL: &str = "http://127.0.0.1:11434";
const OPENROUTER_BASE_URL: &str = "https://openrouter.ai/api/v1";

/// Context window requested from Ollama. Its default is small enough that
/// retrieved context is cut off silently, so ask for room explicitly.
const OLLAMA_NUM_CTX: u64 = 8_192;
/// Largest provider response read into memory. Model lists and embedding
/// batches are a few megabytes at most; anything bigger is a misconfigured or
/// hostile endpoint.
const MAX_RESPONSE_BYTES: usize = 32 * 1024 * 1024;
/// Error bodies are only read for their message.
const MAX_ERROR_BODY_BYTES: usize = 64 * 1024;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// Host names of cloud instance-metadata services. A provider URL pointing at
/// one could read the server's cloud credentials.
const METADATA_HOSTS: &[&str] = &[
    "metadata",
    "metadata.google.internal",
    "metadata.goog",
    "instance-data",
    "instance-data.ec2.internal",
    "metadata.azure.internal",
];

/// The one answer for an address nothing answers at: a refused connection, a reset, a timeout and a
/// name that resolves nowhere allowed look the same, so the connection test cannot be used to learn
/// which ports of this machine or its network are open.
const UNREACHABLE: &str = "The provider could not be reached at this address.";

/// Which addresses AI providers may be reached at. The server sets it once at
/// startup from its configuration; link-local and cloud-metadata addresses are
/// always refused, whatever it says.
#[derive(Debug, Clone, Default)]
pub struct EndpointPolicy {
    /// When set, a provider's host must equal one of these names, or end with
    /// one that starts with a dot (`.example.com`). An entry may name a port
    /// (`127.0.0.1:11434`, `[::1]:11434`, `.example.com:443`): then the address
    /// must use that port; an entry without one allows any port, as an operator
    /// who wrote it chose. When not set, every host is allowed (the operator
    /// asked for that explicitly).
    pub allowed_hosts: Option<Vec<String>>,
    /// Names other than `localhost` must resolve to publicly routable
    /// addresses, so a name on the list cannot be pointed at the server's own
    /// network (DNS rebinding). On for the built-in list; an operator's own
    /// list is trusted to name internal services.
    pub public_hostnames_only: bool,
    /// A provider address is a host and a port and nothing else: no query or fragment, and no
    /// path beyond the provider's own (`/api/v1` for OpenRouter, none for Ollama), so the
    /// server cannot be pointed at `/api/pull` and the like. On for the built-in list; an
    /// operator's own list may name gateways with paths of their own.
    pub provider_paths_only: bool,
    pub network: Network,
}

/// How providers are reached from the operator's network. All of it is empty by default.
#[derive(Debug, Clone, Default)]
pub struct Network {
    /// The folder a key written `file:<name>` is read from (V0.13.50).
    pub key_dir: Option<std::path::PathBuf>,
    /// Hosts whose servers are inside the network although their names could point anywhere, written as in `allowed_hosts` (V0.13.51).
    pub inside_hosts: Vec<String>,
    /// Certificate authorities trusted besides the public ones, such as a company's own.
    pub extra_roots: Vec<reqwest::Certificate>,
    /// The proxy that cloud providers are reached through. What is inside is always reached directly.
    pub proxy: Option<reqwest::Proxy>,
}

/// The certificates of a PEM bundle.
pub fn read_certificates(pem: &[u8]) -> Result<Vec<reqwest::Certificate>> {
    let certificates = reqwest::Certificate::from_pem_bundle(pem).context("it is not a PEM bundle of certificates")?;
    if certificates.is_empty() {
        bail!("it holds no certificate")
    }
    Ok(certificates)
}

/// A proxy written as `http://host:port`, with a name and a password in the address when it needs them.
pub fn read_proxy(address: &str) -> Result<reqwest::Proxy> {
    let url = reqwest::Url::parse(address).ok();
    let is_proxy = url.is_some_and(|url| matches!(url.scheme(), "http" | "https") && url.host_str().is_some());
    if !is_proxy {
        bail!("write it as http://host:port")
    }
    reqwest::Proxy::all(address).context("it is not an address of a proxy")
}

/// Whether a list of hosts names this one, at this port.
fn is_listed(entries: &[String], host: &str, port: Option<u16>) -> bool {
    entries
        .iter()
        .filter_map(|entry| parse_allowed_host(entry))
        .any(|entry| {
            let host_matches = if entry.suffix {
                host == entry.host || host.ends_with(&format!(".{}", entry.host))
            } else {
                host == entry.host
            };
            host_matches && entry.port.is_none_or(|wanted| Some(wanted) == port)
        })
}

impl EndpointPolicy {
    /// The policy used when the operator lists no hosts.
    pub fn built_in() -> Self {
        Self {
            allowed_hosts: Some(default_allowed_hosts().to_vec()),
            public_hostnames_only: true,
            provider_paths_only: true,
            network: Network::default(),
        }
    }
}

static ENDPOINT_POLICY: OnceLock<EndpointPolicy> = OnceLock::new();

/// Installs the endpoint policy for this process. Returns false when one was
/// already installed (the first one stays).
pub fn set_endpoint_policy(policy: EndpointPolicy) -> bool {
    ENDPOINT_POLICY.set(policy).is_ok()
}

fn endpoint_policy() -> &'static EndpointPolicy {
    ENDPOINT_POLICY.get_or_init(EndpointPolicy::default)
}

/// Refuses provider URLs that would turn the server into a proxy towards
/// places it should never call: credentials embedded in the URL, link-local
/// and cloud-metadata addresses, and hosts outside the operator's allow-list.
///
/// `provider_path` is the path the provider's own API lives at (`/api/v1` for OpenRouter, empty
/// for Ollama); under a policy that limits paths, the address may carry no other.
pub fn check_provider_url(base_url: &str, provider_path: &str) -> Result<()> {
    check_provider_url_for(base_url, provider_path, endpoint_policy())
}

/// An entry of the allowed hosts: a name or address, whether it also covers the names below it
/// (`.example.com`), and the port it is limited to, if any.
#[derive(Debug, PartialEq, Eq)]
struct AllowedHost {
    host: String,
    suffix: bool,
    port: Option<u16>,
}

/// Reads `host`, `host:port`, `[::1]`, `[::1]:port`, a bare IPv6 address, and each with a leading dot.
fn parse_allowed_host(entry: &str) -> Option<AllowedHost> {
    let entry = entry.trim().to_ascii_lowercase();
    let (rest, suffix) = match entry.strip_prefix('.') {
        Some(rest) => (rest, true),
        None => (entry.as_str(), false),
    };
    let (host, port) = if let Some(inner) = rest.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        let port = match after {
            "" => None,
            after => Some(after.strip_prefix(':')?.parse::<u16>().ok()?),
        };
        (host, port)
    } else if rest.matches(':').count() == 1 {
        let (host, port) = rest.split_once(':')?;
        (host, Some(port.parse::<u16>().ok()?))
    } else {
        // No colon, or several: a bare IPv6 address has no port.
        (rest, None)
    };
    (!host.is_empty()).then(|| AllowedHost {
        host: host.to_owned(),
        suffix,
        port,
    })
}

/// Whether an entry of `REPOMEMO_AI_ALLOWED_HOSTS` can be read, so a typo is found at start.
pub fn validate_allowed_host(entry: &str) -> Result<()> {
    parse_allowed_host(entry)
        .map(|_| ())
        .with_context(|| format!("\"{entry}\" is not a host name, address or .suffix, optionally followed by :port"))
}

fn check_provider_url_for(base_url: &str, provider_path: &str, policy: &EndpointPolicy) -> Result<()> {
    let url =
        reqwest::Url::parse(base_url.trim()).map_err(|_| anyhow::anyhow!("Provider base URL is not a valid URL."))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("Provider base URL must start with http:// or https://.")
    }
    if !url.username().is_empty() || url.password().is_some() {
        bail!("Remove the user name and password from the provider base URL; use the API key field instead.")
    }
    let host = url
        .host_str()
        .map(|host| {
            host.trim_start_matches('[')
                .trim_end_matches(']')
                .trim_end_matches('.')
                .to_ascii_lowercase()
        })
        .filter(|host| !host.is_empty())
        .context("Provider base URL must name a host.")?;
    if METADATA_HOSTS.contains(&host.as_str()) {
        bail!("Provider base URL points at a cloud metadata service, which is not allowed.")
    }
    if let Ok(address) = host.parse::<IpAddr>() {
        if is_forbidden_address(&address) {
            bail!("Provider base URL points at a link-local or reserved address ({address}), which is not allowed.")
        }
    }
    let port = url.port_or_known_default();
    if let Some(allowed) = &policy.allowed_hosts {
        if !is_listed(allowed, &host, port) {
            let at = port.map_or(host.clone(), |port| format!("{host}:{port}"));
            bail!(
                "The server only allows AI providers at: {}. Ask the server operator to add {at}.",
                allowed.join(", ")
            )
        }
    }
    if policy.provider_paths_only {
        // The built-in list contains both Ollama and OpenRouter. A permitted
        // host alone does not make it the host of the requested provider.
        if policy.public_hostnames_only
            && ((provider_path == "/api/v1" && host != "openrouter.ai")
                || (provider_path.is_empty() && host == "openrouter.ai"))
        {
            bail!("The provider base URL is not the built-in host for this provider.")
        }
        // A listed provider is reached as an OpenAI-compatible one, at its own path in place of `/v1`.
        let provider_path = match providers::listed_path(&host) {
            Some(path) if provider_path == openai::OPENAI_COMPATIBLE_PATH => path,
            Some(_) => bail!("Choose OpenAI-compatible for the provider at {host}."),
            None => provider_path,
        };
        if url.query().is_some() || url.fragment().is_some() {
            bail!("The provider base URL must not carry a query or a fragment.")
        }
        let path = url.path().trim_end_matches('/');
        if !path.is_empty() && path != provider_path {
            bail!(
                "The server only reaches a provider at its own address{}; remove the path {path} from the base URL.",
                if provider_path.is_empty() {
                    String::new()
                } else {
                    format!(" (the path is empty or {provider_path})")
                }
            )
        }
    }
    Ok(())
}

/// Addresses nothing of this server may call, whatever an operator allows:
/// link-local, unspecified, broadcast, multicast and cloud-metadata addresses.
pub fn is_forbidden_address(address: &IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => {
            v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                // Alibaba Cloud's metadata service.
                || v4.octets() == [100, 100, 100, 200]
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_forbidden_address(&IpAddr::V4(mapped));
            }
            let segments = v6.segments();
            let first = segments[0];
            v6.is_unspecified()
                || v6.is_multicast()
                // fe80::/10 link-local.
                || (first & 0xffc0) == 0xfe80
                // fec0::/10, the old site-local range.
                || (first & 0xffc0) == 0xfec0
                // Forms that carry an IPv4 address a translator or tunnel would reach, past the checks above:
                // NAT64 (64:ff9b::/96, and 64:ff9b:1::/48 for local use), 6to4 (2002::/16) and the old
                // IPv4-compatible ::a.b.c.d (::1, this machine, is judged apart).
                || (first == 0x0064 && segments[1] == 0xff9b)
                || first == 0x2002
                || (segments[..6] == [0; 6] && !v6.is_loopback())
                // AWS's IPv6 metadata endpoint fd00:ec2::254.
                || v6.segments() == [0xfd00, 0x0ec2, 0, 0, 0, 0, 0, 0x0254]
        }
    }
}

/// Addresses that are not on the public internet: this machine, private and
/// shared ranges, link-local and documentation addresses.
pub fn is_non_public_address(address: &IpAddr) -> bool {
    is_non_public(address)
}

/// A host name of a cloud instance-metadata service.
pub fn is_metadata_host(host: &str) -> bool {
    METADATA_HOSTS.contains(&host)
}

fn is_non_public(address: &IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => {
            let octets = v4.octets();
            v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_documentation()
                || v4.is_multicast()
                || octets[0] == 0
                // 100.64.0.0/10, carrier-grade NAT.
                || (octets[0] == 100 && (octets[1] & 0xc0) == 64)
        }
        IpAddr::V6(v6) => {
            if let Some(mapped) = v6.to_ipv4_mapped() {
                return is_non_public(&IpAddr::V4(mapped));
            }
            let first = v6.segments()[0];
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                // fc00::/7 unique local, fe80::/10 link-local.
                || (first & 0xfe00) == 0xfc00
                || (first & 0xffc0) == 0xfe80
        }
    }
}

/// Which of `addresses` a provider connection may use (see [`EndpointPolicy`]).
fn permitted_addresses(host: &str, addresses: Vec<SocketAddr>, public_only: bool) -> Vec<SocketAddr> {
    let is_localhost = host.eq_ignore_ascii_case("localhost");
    addresses
        .into_iter()
        .filter(|address| !is_forbidden_address(&address.ip()))
        .filter(|address| is_localhost || !public_only || !is_non_public(&address.ip()))
        .collect()
}

/// Looks provider names up itself, so the address that is checked is the
/// address that is connected to: a name that resolves somewhere forbidden,
/// now or after the URL was saved, is not reachable.
pub struct CheckedResolver {
    public_only: bool,
}

impl reqwest::dns::Resolve for CheckedResolver {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        let public_only = self.public_only;
        Box::pin(async move {
            let host = name.as_str().to_owned();
            let found: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            let allowed = permitted_addresses(&host, found, public_only);
            if allowed.is_empty() {
                let refusal: Box<dyn std::error::Error + Send + Sync> =
                    "the provider host resolves only to addresses that are not allowed".into();
                return Err(refusal);
            }
            let addresses: reqwest::dns::Addrs = Box::new(allowed.into_iter());
            Ok(addresses)
        })
    }
}

/// An HTTP client for provider calls. Redirects are not followed: a provider
/// answering with one could otherwise bounce requests (and API keys) to an
/// address the URL checks never saw. Names are resolved through
/// [`CheckedResolver`].
///
/// A cloud provider may be reached through the operator's own proxy, which then resolves the provider's name in place of this server; the
/// allowed hosts are checked before, as always.
fn provider_client(timeout: Duration, cloud: bool) -> reqwest::Result<reqwest::Client> {
    let network = &endpoint_policy().network;
    let proxy = network.proxy.clone().filter(|_| cloud);
    let public_only = endpoint_policy().public_hostnames_only && proxy.is_none();
    let builder = reqwest::Client::builder()
        // An environment proxy would receive the request, and the address checks above would apply to the proxy, not the provider
        // (V0.11.238, audit SA-15).
        .no_proxy()
        .timeout(timeout)
        .connect_timeout(CONNECT_TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .dns_resolver(Arc::new(CheckedResolver { public_only }));
    let roots = network.extra_roots.iter().cloned();
    let builder = roots.fold(builder, |builder, root| builder.add_root_certificate(root));
    match proxy {
        Some(proxy) => builder.proxy(proxy).build(),
        None => builder.build(),
    }
}

/// The key to send now: the one entered, or for `file:<name>` what that file of the operator's key folder holds at this moment, so a key or
/// a token renewed there is used at once and none is in the database (V0.13.50).
pub(crate) fn current_key(key: &str) -> Result<String> {
    read_key(key, endpoint_policy().network.key_dir.as_deref())
}

fn read_key(key: &str, folder: Option<&std::path::Path>) -> Result<String> {
    let Some(name) = key.strip_prefix("file:").map(str::trim) else {
        return Ok(key.to_owned());
    };
    let folder = folder.context(
        "This server cannot read a key from a file. Paste the key itself, or ask whoever runs the server to allow key files.",
    )?;
    let is_name = |letter: char| letter.is_ascii_alphanumeric() || "._-".contains(letter);
    if name.is_empty() || name.starts_with('.') || !name.chars().all(is_name) {
        bail!("Name the key's file alone, without a folder, for example file:claude.")
    }
    let text = std::fs::read_to_string(folder.join(name)).map_err(|error| {
        tracing::warn!(%error, name, "A key file could not be read");
        anyhow::anyhow!("The key file {name} could not be read. The server log says why.")
    })?;
    match text.trim() {
        "" => bail!("The key file {name} is empty."),
        key => Ok(key.to_owned()),
    }
}

/// The headers of a key written as `Name: value; Name: value`, which is what a company's gateway asks for in place of a key (V0.13.49). They
/// are kept sealed like any key. `None` for a plain key, which has no `: `.
pub(crate) fn key_headers(key: &str) -> Option<Vec<(&str, &str)>> {
    key.split(';')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(|part| part.split_once(": "))
        .collect::<Option<Vec<_>>>()
        .filter(|headers| !headers.is_empty())
}

/// Adds them, but for those that would change where a request goes or how it is framed.
pub(crate) fn with_headers(request: reqwest::RequestBuilder, headers: Vec<(&str, &str)>) -> reqwest::RequestBuilder {
    headers
        .into_iter()
        .filter(|(name, _)| {
            !["host", "content-length", "transfer-encoding"].contains(&name.to_ascii_lowercase().as_str())
        })
        .fold(request, |request, (name, value)| request.header(name, value.trim()))
}

/// Whether a key is a sign-in token of Microsoft or Google, which is always sent as a bearer token.
pub(crate) fn is_token(key: &str) -> bool {
    key.starts_with("eyJ") || key.starts_with("ya29.")
}

/// The key as an OpenAI-style server takes it: its own headers, Azure's `api-key`, or a bearer token.
pub(crate) fn authorized(request: reqwest::RequestBuilder, base_url: &str, key: &str) -> reqwest::RequestBuilder {
    // It was read once when the provider was made, which says what is wrong; if it is gone since, the provider refuses the request.
    let key = &current_key(key).unwrap_or_default();
    if let Some(headers) = key_headers(key) {
        return with_headers(request, headers);
    }
    let host = reqwest::Url::parse(base_url)
        .ok()
        .and_then(|url| url.host_str().map(str::to_owned));
    let is_azure = host.is_some_and(|host| host.ends_with(".azure.com") || host.ends_with(".azure.us"));
    if is_azure && !is_token(key) {
        return request.header("api-key", key);
    }
    request.bearer_auth(key)
}

/// A name resolver for clients that call hosts an operator named, such as trackers (V0.11.238): a name that resolves only to
/// forbidden addresses (link-local, unspecified, multicast, cloud metadata) is not reachable, now or after it was saved. Private
/// addresses stay allowed, since a self-hosted tracker is usually on the operator's own network.
pub fn checked_dns_resolver() -> Arc<CheckedResolver> {
    Arc::new(CheckedResolver { public_only: false })
}

/// The result of a connection test that got no answer (see [`UNREACHABLE`]); the cause stays in the log.
fn unreachable_result(provider_id: &str, error: &reqwest::Error) -> ProviderTestResult {
    tracing::warn!(error = %error, "AI provider connection test got no answer");
    ProviderTestResult {
        provider_id: provider_id.to_owned(),
        success: false,
        message: UNREACHABLE.to_owned(),
    }
}

/// Reads at most `limit` bytes of a response body.
async fn read_body_limited(mut response: reqwest::Response, limit: usize) -> Result<Vec<u8>> {
    let too_large = || anyhow::anyhow!("the provider response is larger than {} KiB", limit / 1024);
    if response.content_length().is_some_and(|length| length > limit as u64) {
        return Err(too_large());
    }
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        if body.len() + chunk.len() > limit {
            return Err(too_large());
        }
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

/// Decodes a JSON response body, refusing oversized ones.
async fn read_json<T: DeserializeOwned>(response: reqwest::Response, invalid: &str) -> Result<T> {
    let body = read_body_limited(response, MAX_RESPONSE_BYTES)
        .await
        .with_context(|| invalid.to_owned())?;
    serde_json::from_slice(&body).with_context(|| invalid.to_owned())
}

const DEFAULT_SYSTEM_PROMPT: &str = "You are RepoMemo's assistant for a workspace of technical material. Use only the supplied context, never invent details, and say so when the context is not enough.";

#[derive(Debug, Clone)]
pub struct GenerateRequest {
    /// Instructions for the role the model plays in this task; a generic
    /// grounded-assistant prompt is used when omitted.
    pub system: Option<String>,
    pub prompt: String,
    pub context: String,
    pub options: Value,
}

impl GenerateRequest {
    fn system_prompt(&self) -> &str {
        self.system.as_deref().unwrap_or(DEFAULT_SYSTEM_PROMPT)
    }
}

#[derive(Debug, Clone)]
pub struct ImageAnalysisRequest {
    pub prompt: String,
    pub image_bytes: Vec<u8>,
    pub mime_type: String,
}

#[expect(
    async_fn_in_trait,
    reason = "RUST-7: called on the concrete providers of this workspace, never as a trait object"
)]
pub trait AiProvider {
    /// One call with message roles: the answer and the tokens the provider reports.
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse>;
    /// A system prompt and one user message, answered as text: `chat` with those two messages.
    async fn generate(&self, request: GenerateRequest) -> Result<String>;
    /// The context window of the configured model in tokens, when the provider says.
    async fn context_tokens(&self) -> Result<Option<u32>>;
    async fn embed(&self, texts: Vec<String>, options: Value) -> Result<Vec<Vec<f32>>>;
    async fn summarize(&self, target: String, options: Value) -> Result<String>;
    async fn rerank(&self, query: String, candidates: Vec<String>) -> Result<Vec<usize>>;
    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String>;
    async fn test_connection(&self) -> Result<ProviderTestResult>;
    /// The messages of the last request as they went to the model (V0.13.69); none where nothing keeps them.
    fn sent(&self) -> Vec<SentMessage> {
        Vec::new()
    }

    /// What was replaced before text went to a model outside the network (V0.9.94).
    fn secrets_masked(&self) -> Masked {
        Masked::default()
    }
}

#[derive(Debug, Clone)]
pub struct OllamaProvider {
    settings: ProviderSettings,
    client: reqwest::Client,
    base_url: String,
    model: String,
}

impl OllamaProvider {
    pub fn from_settings(settings: ProviderSettings) -> Result<Self> {
        validate_settings(&settings)?;
        let base_url = settings
            .base_url
            .as_deref()
            .unwrap_or(DEFAULT_BASE_URL)
            .trim_end_matches('/')
            .to_owned();
        let model = settings.model.as_deref().unwrap_or_default().trim().to_owned();
        Ok(Self {
            settings,
            client: provider_client(Duration::from_secs(45), false).context("failed to configure local AI client")?,
            base_url,
            model,
        })
    }

    /// Ollama itself takes no key; a proxy in front of it may (V0.13.55).
    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = self.client.request(method, format!("{}{}", self.base_url, path));
        match self.settings.api_key.as_deref().map(str::trim) {
            Some(key) if !key.is_empty() => authorized(request, &self.base_url, key),
            _ => request,
        }
    }
}

impl AiProvider for OllamaProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let response = self
            .request(reqwest::Method::POST, "/api/chat")
            .json(&ollama_chat_body(&self.model, &request))
            .send()
            .await
            .context("could not reach the local Ollama provider")?;
        let response = checked(response, "The local Ollama provider rejected the request").await?;
        let body: Value = read_json(response, "local Ollama provider returned an invalid response").await?;
        // Ollama ends an answer so when the context window is full.
        let why = (body["done_reason"] == "length").then_some(claude::CUT_OFF);
        with_ending(ollama_chat_response(&body), why, !request.tools.is_empty())
    }

    async fn generate(&self, request: GenerateRequest) -> Result<String> {
        let answer = self.chat(request.to_chat()).await?.content;
        if answer.is_empty() {
            bail!("local Ollama provider returned an empty summary")
        }
        Ok(answer)
    }

    /// Ollama's `/api/show` lists the model's context length under a key named for its family.
    async fn context_tokens(&self) -> Result<Option<u32>> {
        let response = self
            .request(reqwest::Method::POST, "/api/show")
            .json(&json!({ "model": self.model }))
            .send()
            .await
            .context("could not reach the local Ollama provider")?;
        let response = checked(response, "The local Ollama provider could not describe the model").await?;
        let body: Value = read_json(response, "local Ollama provider returned an invalid response").await?;
        Ok(ollama_context_length(&body))
    }

    async fn embed(&self, texts: Vec<String>, _options: Value) -> Result<Vec<Vec<f32>>> {
        let model = self.settings.embedding_model.as_deref().unwrap_or(&self.model);
        let (model, length) = vector_length(model);
        let count = texts.len();
        let mut body = json!({ "model": model, "input": texts });
        if let Some(length) = length {
            body["dimensions"] = json!(length);
        }
        let response = self
            .request(reqwest::Method::POST, "/api/embed")
            .json(&body)
            .send()
            .await
            .context("could not reach the local Ollama provider")?;
        let response = checked(response, "The local Ollama provider could not build embeddings").await?;
        let body: OllamaEmbedResponse =
            read_json(response, "local Ollama provider returned invalid embeddings").await?;
        ensure_embeddings(body.embeddings, count)
    }

    async fn summarize(&self, target: String, options: Value) -> Result<String> {
        self.generate(GenerateRequest {
            system: None,
            prompt: "Write a concise factual summary. Use only the supplied content and do not invent details."
                .to_owned(),
            context: target,
            options,
        })
        .await
    }

    async fn rerank(&self, query: String, candidates: Vec<String>) -> Result<Vec<usize>> {
        llm_rerank(self, &query, &candidates).await
    }

    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String> {
        let response = self
            .request(reqwest::Method::POST, "/api/generate")
            .json(&json!({
                "model": self.model,
                "prompt": request.prompt,
                "images": [STANDARD.encode(request.image_bytes)],
                "stream": false,
            }))
            .send()
            .await
            .context("could not reach the local Ollama vision model")?;
        let response = checked(
            response,
            "The configured Ollama model could not analyze this image; choose a vision-capable model",
        )
        .await?;
        ollama_image_answer(response).await
    }

    async fn test_connection(&self) -> Result<ProviderTestResult> {
        let response = match self.request(reqwest::Method::GET, "/api/tags").send().await {
            Ok(response) => response,
            Err(error) => return Ok(unreachable_result(&self.settings.id, &error)),
        };
        let response = checked(response, "local Ollama provider rejected the connection test").await?;
        let body: OllamaTagsResponse =
            read_json(response, "local Ollama provider returned an invalid response").await?;
        let model_available = body.models.iter().any(|model| model.name == self.model);
        Ok(ProviderTestResult {
            provider_id: self.settings.id.clone(),
            success: model_available,
            message: if model_available {
                format!("Local provider is ready with {}.", self.model)
            } else {
                format!("Provider connected, but model '{}' was not found.", self.model)
            },
        })
    }
}

#[derive(Debug, Clone)]
pub struct OpenRouterProvider {
    settings: ProviderSettings,
    client: reqwest::Client,
    base_url: String,
    model: String,
    api_key: String,
}

impl OpenRouterProvider {
    pub fn from_settings(settings: ProviderSettings) -> Result<Self> {
        validate_settings(&settings)?;
        let api_key = settings.api_key.clone().unwrap_or_default().trim().to_owned();
        current_key(&api_key)?;
        if api_key.is_empty() {
            bail!("An OpenRouter API key is required.");
        }
        Ok(Self {
            base_url: settings
                .base_url
                .as_deref()
                .unwrap_or(OPENROUTER_BASE_URL)
                .trim_end_matches('/')
                .to_owned(),
            model: settings.model.as_deref().unwrap_or_default().trim().to_owned(),
            api_key,
            client: provider_client(Duration::from_secs(300), true).context("failed to configure cloud AI client")?,
            settings,
        })
    }

    fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let request = self.client.request(method, format!("{}{}", self.base_url, path));
        authorized(request, &self.base_url, &self.api_key)
            .header("HTTP-Referer", "https://repomemo.local")
            .header("X-OpenRouter-Title", "RepoMemo")
    }
}

impl AiProvider for OpenRouterProvider {
    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let asked = openrouter_chat_body(&self.model, &request);
        let mut waited = 0;
        let response = loop {
            let response = self
                .request(reqwest::Method::POST, "/chat/completions")
                .json(&asked)
                .send()
                .await
                .context("could not reach OpenRouter")?;
            match checked(response, "OpenRouter rejected the request").await {
                Ok(response) => break response,
                Err(error) if claude::waited_for(&error, &mut waited).await => {}
                Err(error) => return Err(error),
            }
        };
        let body: Value = read_json(response, "OpenRouter returned an invalid response").await?;
        if let Some(message) = error_message(&body) {
            tracing::warn!(detail = %message, "OpenRouter could not complete the request");
            bail!("OpenRouter could not complete the request. The server log has the provider's message.")
        }
        let response = openrouter_chat_response(&self.model, &body);
        with_ending(response, openai_ending(&body), !request.tools.is_empty())
    }

    async fn generate(&self, request: GenerateRequest) -> Result<String> {
        let answer = self.chat(request.to_chat()).await?.content;
        if answer.is_empty() {
            bail!("OpenRouter returned an empty answer")
        }
        Ok(answer)
    }

    /// The model's `context_length` in OpenRouter's model list.
    async fn context_tokens(&self) -> Result<Option<u32>> {
        let response = self
            .request(reqwest::Method::GET, "/models")
            .send()
            .await
            .context("could not reach OpenRouter")?;
        let models: Value = read_json(
            checked(response, "OpenRouter could not list its models").await?,
            "OpenRouter returned an invalid model list",
        )
        .await?;
        Ok(openrouter_context_length(&models, &self.model))
    }

    /// OpenRouter's OpenAI-compatible embeddings endpoint.
    async fn embed(&self, texts: Vec<String>, _options: Value) -> Result<Vec<Vec<f32>>> {
        let model = self.settings.embedding_model.as_deref().unwrap_or(&self.model);
        let (model, length) = vector_length(model);
        let count = texts.len();
        let mut body = json!({ "model": model, "input": texts });
        if let Some(length) = length {
            body["dimensions"] = json!(length);
        }
        let response = self
            .request(reqwest::Method::POST, "/embeddings")
            .json(&body)
            .send()
            .await
            .context("could not reach OpenRouter")?;
        let body: Value = read_json(
            checked(response, "OpenRouter could not build embeddings").await?,
            "OpenRouter returned invalid embeddings",
        )
        .await?;
        if let Some(message) = error_message(&body) {
            tracing::warn!(detail = %message, "OpenRouter could not build embeddings");
            bail!("OpenRouter could not build embeddings. The server log has the provider's message.")
        }
        let mut rows = body["data"]
            .as_array()
            .context("OpenRouter returned no embeddings")?
            .iter()
            .map(|row| {
                let index = row["index"].as_u64().unwrap_or(0) as usize;
                let vector = row["embedding"]
                    .as_array()
                    .map(|values| {
                        values
                            .iter()
                            .filter_map(Value::as_f64)
                            .map(|value| value as f32)
                            .collect()
                    })
                    .unwrap_or_default();
                (index, vector)
            })
            .collect::<Vec<(usize, Vec<f32>)>>();
        rows.sort_by_key(|(index, _)| *index);
        ensure_embeddings(rows.into_iter().map(|(_, vector)| vector).collect(), count)
    }

    async fn summarize(&self, target: String, options: Value) -> Result<String> {
        self.generate(GenerateRequest {
            system: None,
            prompt: "Write a concise factual summary using only the supplied content.".to_owned(),
            context: target,
            options,
        })
        .await
    }

    async fn rerank(&self, query: String, candidates: Vec<String>) -> Result<Vec<usize>> {
        llm_rerank(self, &query, &candidates).await
    }

    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String> {
        let image_url = format!(
            "data:{};base64,{}",
            request.mime_type,
            STANDARD.encode(request.image_bytes)
        );
        let response = self
            .request(reqwest::Method::POST, "/chat/completions")
            .json(&json!({
                "model": self.model,
                "messages": [
                  { "role": "system", "content": "Describe repository images faithfully. Do not invent details." },
                  { "role": "user", "content": [
                    { "type": "text", "text": request.prompt },
                    { "type": "image_url", "image_url": { "url": image_url } }
                  ] }
                ],
                "temperature": 0.1,
            }))
            .send()
            .await
            .context("could not reach OpenRouter for image analysis")?;
        let response = checked(
            response,
            "The configured OpenRouter model could not analyze this image; choose a vision-capable model",
        )
        .await?;
        openrouter_answer(response, "OpenRouter returned an empty image description").await
    }

    /// Checks the key, the model id and finally a tiny completion, because the
    /// public model list answers even when the key, credits or privacy settings
    /// would make every real request fail.
    async fn test_connection(&self) -> Result<ProviderTestResult> {
        let result = |success: bool, message: String| ProviderTestResult {
            provider_id: self.settings.id.clone(),
            success,
            message,
        };
        let key = match self.request(reqwest::Method::GET, "/key").send().await {
            Ok(response) => response,
            Err(error) => return Ok(unreachable_result(&self.settings.id, &error)),
        };
        if matches!(key.status().as_u16(), 401 | 403) {
            return Ok(result(
                false,
                "OpenRouter rejected the API key. Paste a valid key and save the provider again.".to_owned(),
            ));
        }

        let models = match self.request(reqwest::Method::GET, "/models").send().await {
            Ok(response) => response,
            Err(error) => return Ok(unreachable_result(&self.settings.id, &error)),
        };
        let models: Value = read_json(
            checked(models, "OpenRouter could not list its models").await?,
            "OpenRouter returned an invalid model list",
        )
        .await?;
        let ids = models["data"].as_array().map(|entries| {
            entries
                .iter()
                .filter_map(|entry| entry["id"].as_str())
                .collect::<Vec<_>>()
        });
        if let Some(ids) = ids.filter(|ids| !ids.contains(&self.model.as_str())) {
            // A model that is only served for free is listed as `<id>:free`,
            // and the plain id then has no endpoints.
            let base = self.model.split(':').next().unwrap_or_default();
            let suggestion = ids
                .iter()
                .find(|id| id.split(':').next() == Some(base))
                .map(|id| format!(" Did you mean '{id}'?"))
                .unwrap_or_else(|| {
                    " Copy the exact id from openrouter.ai/models, for example 'openai/gpt-4o-mini'.".to_owned()
                });
            return Ok(result(
                false,
                format!(
                    "OpenRouter does not serve a model with the id '{}'.{suggestion}",
                    self.model
                ),
            ));
        }

        let probe = self
            .request(reqwest::Method::POST, "/chat/completions")
            .json(&json!({
                "model": self.model,
                "messages": [{ "role": "user", "content": "Reply with OK." }],
                "max_tokens": 16,
            }))
            .send()
            .await
            .context("could not reach OpenRouter")?;
        if let Err(error) =
            async { openrouter_answer(checked(probe, "OpenRouter rejected a test request").await?, "").await }.await
        {
            return Ok(result(false, error.to_string()));
        }
        Ok(result(true, format!("OpenRouter is ready with {}. Workspace content will leave this device only when you request an AI action.", self.model)))
    }
}

fn ollama_context_length(body: &Value) -> Option<u32> {
    body.get("model_info")?
        .as_object()?
        .iter()
        .find(|(key, _)| key.ends_with(".context_length"))
        .and_then(|(_, value)| value.as_u64())
        .map(|tokens| tokens.min(u64::from(u32::MAX)) as u32)
}

fn openrouter_context_length(models: &Value, model: &str) -> Option<u32> {
    models["data"]
        .as_array()?
        .iter()
        .find(|entry| entry["id"].as_str() == Some(model))
        .and_then(|entry| entry["context_length"].as_u64())
        .map(|tokens| tokens.min(u64::from(u32::MAX)) as u32)
}

/// One vector per input, none empty, so a caller can never store a partial
/// batch or loop on chunks that silently got no embedding.
fn ensure_embeddings(vectors: Vec<Vec<f32>>, expected: usize) -> Result<Vec<Vec<f32>>> {
    if vectors.len() != expected {
        bail!(
            "The provider returned {} embeddings for {expected} inputs.",
            vectors.len()
        )
    }
    if vectors.iter().any(Vec::is_empty) {
        bail!("The provider returned an empty embedding; check that the model is an embedding model.")
    }
    Ok(vectors)
}

/// Longest excerpt of each candidate shown to the model when reranking.
const RERANK_EXCERPT_CHARS: usize = 700;

/// Orders `candidates` by relevance to `query` by asking the chat model,
/// which judges relevance far better than keyword or vector scores alone.
/// Returns every index exactly once: indices the model leaves out keep their
/// original order after the ones it ranked.
pub async fn llm_rerank<P: AiProvider + ?Sized>(
    provider: &P,
    query: &str,
    candidates: &[String],
) -> Result<Vec<usize>> {
    if candidates.len() < 2 {
        return Ok((0..candidates.len()).collect());
    }
    let listing = candidates
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let excerpt = text.chars().take(RERANK_EXCERPT_CHARS).collect::<String>();
            format!("[{index}] {}", excerpt.replace('\n', " "))
        })
        .collect::<Vec<_>>()
        .join("\n\n");
    let raw = provider
        .generate(GenerateRequest {
            system: Some("You rank search results for relevance. You reply with JSON only.".to_owned()),
            prompt: format!(
                "Query: {query}\n\nRank the passages in the context by how well they help answer the query, most useful first. Leave out passages that are irrelevant. Reply with only JSON, the passage numbers in order, for example {{\"order\": [3, 0, 5]}}."
            ),
            context: listing,
            options: json!({ "temperature": 0.0, "effort": "low", "shape": {
                "type": "object",
                "properties": { "order": { "type": "array", "items": { "type": "integer" } } },
                "required": ["order"],
                "additionalProperties": false,
            } }),
        })
        .await?;
    Ok(parse_ranking(&raw, candidates.len()))
}

fn parse_ranking(raw: &str, count: usize) -> Vec<usize> {
    let ranked = raw
        .find('[')
        .zip(raw.rfind(']'))
        .and_then(|(start, end)| (start < end).then(|| &raw[start..=end]))
        .and_then(|array| serde_json::from_str::<Vec<Value>>(array).ok())
        .unwrap_or_default();
    let mut order = Vec::with_capacity(count);
    for value in ranked {
        let index = value
            .as_u64()
            .or_else(|| value.as_str().and_then(|text| text.trim().parse().ok()));
        if let Some(index) = index.map(|index| index as usize) {
            if index < count && !order.contains(&index) {
                order.push(index);
            }
        }
    }
    for index in 0..count {
        if !order.contains(&index) {
            order.push(index);
        }
    }
    order
}

/// Passes a successful response through. Otherwise fails with the provider's
/// own explanation, which both Ollama and OpenRouter put in an `error` field,
/// plus a hint for the statuses with a known fix.
async fn checked(response: reqwest::Response, action: &str) -> Result<reqwest::Response> {
    let status = response.status();
    if status.is_success() {
        return Ok(response);
    }
    let wait = response
        .headers()
        .get("retry-after")
        .and_then(|seconds| seconds.to_str().ok()?.parse::<u64>().ok());
    // The number the provider's support asks for.
    let asked_as = ["request-id", "x-request-id", "apim-request-id", "x-generation-id"]
        .iter()
        .find_map(|name| response.headers().get(*name)?.to_str().ok())
        .map(|number| number.chars().take(100).collect::<String>())
        .unwrap_or_default();
    // The provider's own words stay in the server log: they come from
    // whatever the configured address answers with, and nobody asked for
    // them to be shown to whoever triggered the call (review H2).
    let body = read_body_limited(response, MAX_ERROR_BODY_BYTES)
        .await
        .map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
        .unwrap_or_default();
    let detail = serde_json::from_str::<Value>(&body)
        .ok()
        .and_then(|value| error_message(&value))
        .unwrap_or_else(|| body.trim().chars().take(300).collect::<String>());
    let wait = wait.or_else(|| named_wait(&detail));
    tracing::warn!(status = status.as_u16(), detail = %detail, request = %asked_as, "{action}");
    let meant = meant_status(status.as_u16(), &body);
    let hint = match meant {
        429 | 529 if wait.is_some() => &format!(" The provider is busy and asked to wait {} seconds.", wait.unwrap_or_default()),
        401 => " Check the API key of the connection.",
        403 => " The key was taken, but it may not use this model.",
        402 => " The account at the provider has no credit left. Add some there, or choose another model.",
        413 => " The question and what goes with it are too long for this model. Start a new chat, or choose a model with a larger context.",
        404 => " Check the model id; on OpenRouter also check the privacy settings, which can rule out every provider for a model.",
        429 => " The provider is rate limiting requests; try again shortly.",
        500..=599 => " The provider has a problem of its own. Try again in a few minutes, or choose another model.",
        300..=399 => " The provider answered with a redirect, which is not followed; enter the final address as the base URL.",
        _ => "",
    };
    Err(anyhow::Error::new(ProviderHttpError {
        detail,
        wait,
        ..ProviderHttpError::new(meant, format!("{action} (HTTP {}).{hint}", status.as_u16()))
    }))
}

/// The status a refusal would have if all providers used them alike (V0.13.56): OpenAI answers 429 for an account without credit and Claude
/// 400, and a request that is too long is a 400 like any other.
fn meant_status(status: u16, body: &str) -> u16 {
    if !(400..500).contains(&status) {
        return status;
    }
    let body = body.to_lowercase();
    let says = |marks: &[&str]| marks.iter().any(|mark| body.contains(mark));
    if says(&[
        "insufficient_quota",
        "credit balance is too low",
        "insufficient balance",
    ]) {
        return 402;
    }
    let too_long = [
        "context_length_exceeded",
        "maximum context length",
        "prompt is too long",
        "exceeds the maximum number of tokens",
    ];
    if status == 400 && says(&too_long) {
        return 413;
    }
    status
}

/// The seconds a provider asks for in its words, as Gemini does, which sends no header: `Please retry in 12.5s`.
fn named_wait(detail: &str) -> Option<u64> {
    let rest = ["retry in ", "try again in "]
        .iter()
        .find_map(|mark| detail.split_once(mark))?
        .1;
    let number = rest
        .split(|letter: char| !letter.is_ascii_digit() && letter != '.')
        .next()?;
    let seconds = number.parse::<f64>().ok()?;
    match &rest[number.len()..] {
        unit if unit.starts_with("ms") => Some(1),
        unit if unit.starts_with('s') => Some(seconds.ceil() as u64),
        _ => None,
    }
}

pub(crate) const PDF: &str = "application/pdf";
/// The largest PDF sent: 32 MB with the rest of the request, and as text it is a third longer than the file.
pub(crate) const PDF_BYTES: usize = 22_000_000;
pub(crate) const PDF_TOO_LARGE: &str =
    "This PDF is larger than the 22 MB a model takes. Split it and upload the parts.";

/// Whether the provider reads the pages of a PDF as pictures (V0.13.48). The OpenAI style has no agreed way to send one, so only
/// Claude and GPT at their own addresses do.
pub fn reads_scans(settings: &ProviderSettings) -> bool {
    settings.provider_type == "openai_compatible"
        && settings
            .base_url
            .as_deref()
            .is_some_and(|url| claude::is_claude(url) || gpt::is_gpt(url))
}

/// A provider answered with an error status. It reads as before, and carries the status so a caller can tell a refusal that would
/// repeat from one a fallback model can answer (V0.9.80).
#[derive(Debug)]
pub struct ProviderHttpError {
    pub status: u16,
    message: String,
    /// How many seconds the provider asked to be left alone, when it said.
    pub(crate) wait: Option<u64>,
    /// The provider's own words, read only to tell which setting it refuses. Never shown: `Display` leaves them out.
    pub(crate) detail: String,
}

impl ProviderHttpError {
    pub fn new(status: u16, message: String) -> Self {
        Self {
            status,
            message,
            wait: None,
            detail: String::new(),
        }
    }
}

impl std::fmt::Display for ProviderHttpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ProviderHttpError {}

fn error_message(value: &Value) -> Option<String> {
    // Gemini puts its error in a list.
    let error = value.get(0).unwrap_or(value).get("error")?;
    let message = error
        .get("message")
        .and_then(Value::as_str)
        .or_else(|| error.as_str())?
        .trim()
        .trim_end_matches('.')
        .to_owned();
    // OpenRouter nests the upstream provider's reason under metadata.raw.
    let upstream = error
        .pointer("/metadata/raw")
        .and_then(Value::as_str)
        .map(|raw| raw.chars().take(200).collect::<String>());
    Some(match upstream {
        Some(raw) if !raw.is_empty() && !message.contains(&raw) => format!("{message} ({raw})"),
        _ => message,
    })
}

/// The first choice's text. OpenRouter can answer 200 with an `error` object
/// when the upstream model fails, so that is checked first.
async fn openrouter_answer(response: reqwest::Response, empty_message: &str) -> Result<String> {
    let body: Value = read_json(response, "OpenRouter returned an invalid response").await?;
    if let Some(message) = error_message(&body) {
        tracing::warn!(detail = %message, "OpenRouter could not complete the request");
        bail!("OpenRouter could not complete the request. The server log has the provider's message.")
    }
    let answer = body
        .pointer("/choices/0/message/content")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .trim()
        .to_owned();
    if answer.is_empty() && !empty_message.is_empty() {
        bail!("{empty_message}")
    }
    Ok(answer)
}

enum Backend {
    Ollama(OllamaProvider),
    OpenRouter(OpenRouterProvider),
    OpenAiCompatible(OpenAiCompatibleProvider),
    Claude(ClaudeProvider),
    BuiltIn(Arc<BuiltInModel>),
}

/// What the built-in model answers to everything but vectors.
const ONLY_VECTORS: &str = "The built-in model only makes the vectors of search by meaning.";

/// Cloud AI is cut off on this server (V0.13.75).
static CLOUD_OFF: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Cuts off every model outside the network at once, or allows them again.
pub fn set_cloud_off(off: bool) {
    CLOUD_OFF.store(off, std::sync::atomic::Ordering::SeqCst);
}

fn refuse_when_cut_off(off: bool) -> Result<()> {
    if off {
        repomemo_domain::bail_invalid!("Cloud AI is cut off on this server by its administrators. Nothing was sent.");
    }
    Ok(())
}

/// Whether what this model is sent leaves the network.
pub fn leaves_the_network(settings: &ProviderSettings) -> bool {
    SecretGuard::for_settings(settings).is_some()
}

/// Whether the rules of a workspace let this model be called (V0.13.70): where only models on the network are allowed, a cloud one is not.
pub fn may_be_called(settings: &ProviderSettings) -> Result<()> {
    let cloud = leaves_the_network(settings);
    if cloud {
        refuse_when_cut_off(CLOUD_OFF.load(std::sync::atomic::Ordering::SeqCst))?;
    }
    if cloud && settings.metadata.get("cloud_mode").and_then(Value::as_str) == Some("refuse") {
        repomemo_domain::bail_invalid!(
            "This workspace uses only models on your network, and this one is outside it. Nothing was sent."
        );
    }
    Ok(())
}

pub fn provider_from_settings(settings: ProviderSettings) -> Result<ConfiguredProvider> {
    may_be_called(&settings)?;
    let guard = SecretGuard::for_settings(&settings);
    let kind = settings.provider_type.clone();
    let backend = match settings.provider_type.as_str() {
        "ollama" => Backend::Ollama(OllamaProvider::from_settings(settings)?),
        "openrouter" => Backend::OpenRouter(OpenRouterProvider::from_settings(settings)?),
        "openai_compatible" if claude::is_claude(settings.base_url.as_deref().unwrap_or_default()) => {
            Backend::Claude(ClaudeProvider::from_settings(settings)?)
        }
        "openai_compatible" => Backend::OpenAiCompatible(OpenAiCompatibleProvider::from_settings(settings)?),
        BUILT_IN => Backend::BuiltIn(built_in().context("The built-in model is not on this server.")?),
        _ => bail!("Unsupported AI provider."),
    };
    Ok(ConfiguredProvider {
        backend,
        kind,
        guard,
        sent: Mutex::default(),
    })
}

/// What a provider keeps from a model that is outside the network (V0.9.94): what looks like a secret is replaced by a marker, or the
/// request is refused when the organization chose that. A model on the network is not guarded, and nothing is kept but how many.
struct SecretGuard {
    refuse: bool,
    /// Also replace email addresses and phone numbers (V0.9.95).
    personal: bool,
    masked: std::sync::atomic::AtomicUsize,
    /// The personal details met, to put them back in what the model answers (V0.13.72).
    met: Mutex<secrets::Placeholders>,
}

/// What was kept from a model outside the network.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Masked {
    pub secrets: usize,
    pub emails: usize,
    pub phones: usize,
}

impl Masked {
    pub fn plus(self, other: Self) -> Self {
        Self {
            secrets: self.secrets + other.secrets,
            emails: self.emails + other.emails,
            phones: self.phones + other.phones,
        }
    }

    /// "2 secrets, 1 email address"; none when nothing was.
    pub fn said(self) -> Option<String> {
        let of = |count: usize, one: &str, many: &str| {
            (count > 0).then(|| format!("{count} {}", if count == 1 { one } else { many }))
        };
        let parts = [
            of(self.secrets, "secret", "secrets"),
            of(self.emails, "email address", "email addresses"),
            of(self.phones, "phone number", "phone numbers"),
        ];
        let parts = parts.into_iter().flatten().collect::<Vec<_>>();
        (!parts.is_empty()).then(|| parts.join(", "))
    }
}

impl SecretGuard {
    fn for_settings(settings: &ProviderSettings) -> Option<Self> {
        if !is_cloud_endpoint(&settings.provider_type, settings.base_url.as_deref()) {
            return None;
        }
        Some(Self {
            refuse: settings.metadata.get("secrets_mode").and_then(Value::as_str) == Some("refuse"),
            personal: settings.metadata.get("personal_mode").and_then(Value::as_str) == Some("mask"),
            masked: std::sync::atomic::AtomicUsize::new(0),
            met: Mutex::default(),
        })
    }

    /// The text with its secrets replaced. For the passages of files, where refusing would leave a whole workspace out of the search by
    /// meaning for one key in one file.
    fn masked_text(&self, text: &str) -> String {
        let (clean, found) = self.cleaned(text);
        self.masked.fetch_add(found, std::sync::atomic::Ordering::SeqCst);
        clean
    }

    /// The text as it may be sent: with its secrets replaced, or an error when the organization does not send them.
    fn text(&self, text: &str) -> Result<String> {
        let (clean, found) = secrets::mask_secrets(text);
        if found > 0 && self.refuse {
            bail!("{SECRETS_REFUSED}")
        }
        self.masked.fetch_add(found, std::sync::atomic::Ordering::SeqCst);
        if !self.personal {
            return Ok(clean);
        }
        let mut met = self.met.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        Ok(met.replace(&clean))
    }

    /// What the model wrote, with the personal details back in it.
    fn restore(&self, text: &str) -> String {
        let met = self.met.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        met.restore(text)
    }

    /// The text without what may not leave, and how much was found.
    fn cleaned(&self, text: &str) -> (String, usize) {
        let (mut clean, mut found) = secrets::mask_secrets(text);
        if self.personal {
            let (personal, count) = secrets::mask_personal_data(&clean);
            clean = personal;
            found += count;
        }
        (clean, found)
    }
}

/// What a person is told when a secret was found and the organization does not send them to a cloud model.
pub const SECRETS_REFUSED: &str = "What CAIRN was about to send to the model holds a secret (a key, a password or a token), and your organization does not send those to a model outside its network. Nothing was sent.";

/// A provider as the workspace's settings describe it, guarded when its model is outside the network.
pub struct ConfiguredProvider {
    backend: Backend,
    /// The kind of provider, for the metrics.
    kind: String,
    guard: Option<SecretGuard>,
    /// The messages of the last request, as they were sent.
    sent: Mutex<Vec<SentMessage>>,
}

/// One message as a model was sent it (V0.13.69).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct SentMessage {
    pub role: String,
    pub text: String,
}

/// The most characters kept of one message of what was sent, and of all of them.
const SENT_CHARS: usize = 40_000;
const SENT_CHARS_IN_ALL: usize = 400_000;

fn sent_messages(request: &ChatRequest) -> Vec<SentMessage> {
    let mut left = SENT_CHARS_IN_ALL;
    let of = |message: &ChatMessage| {
        let calls = message.tool_calls.iter();
        let calls = calls.map(|call| format!("{} {}", call.name, call.arguments));
        let text = std::iter::once(message.content.clone()).chain(calls);
        let text = text.filter(|text| !text.is_empty()).collect::<Vec<_>>().join("\n");
        let kept = left.min(SENT_CHARS);
        left = left.saturating_sub(text.chars().count());
        SentMessage {
            role: message.role.as_str().to_owned(),
            text: match text.char_indices().nth(kept) {
                Some((end, _)) => format!("{}\n[The rest is not kept here.]", &text[..end]),
                None => text,
            },
        }
    };
    request.messages.iter().map(of).collect()
}

impl ConfiguredProvider {
    /// Waits for an answer of the provider and notes how long it took.
    async fn timed<T>(&self, answer: impl std::future::Future<Output = Result<T>>) -> Result<T> {
        // A run that began before the cut-off stops at its next request.
        if self.guard.is_some() {
            refuse_when_cut_off(CLOUD_OFF.load(std::sync::atomic::Ordering::SeqCst))?;
        }
        let started = std::time::Instant::now();
        let answer = answer.await;
        repomemo_domain::timings::observe("provider", &self.kind, started.elapsed());
        answer
    }

    /// What was replaced by a marker so far.
    pub fn masked(&self) -> Masked {
        let Some(guard) = &self.guard else {
            return Masked::default();
        };
        let met = guard.met.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let (emails, phones) = met.counts();
        Masked {
            secrets: guard.masked.load(std::sync::atomic::Ordering::SeqCst),
            emails,
            phones,
        }
    }

    fn restored(&self, text: String) -> String {
        match &self.guard {
            Some(guard) => guard.restore(&text),
            None => text,
        }
    }

    fn clean(&self, text: &str) -> Result<String> {
        match &self.guard {
            Some(guard) => guard.text(text),
            None => Ok(text.to_owned()),
        }
    }

    fn clean_chat(&self, mut request: ChatRequest) -> Result<ChatRequest> {
        if self.guard.is_some() {
            for message in &mut request.messages {
                message.content = self.clean(&message.content)?;
                // The model wrote these with placeholders, and they were put back to run the tool.
                for call in &mut message.tool_calls {
                    call.arguments = each_text(&call.arguments, &|text| self.clean(text))?;
                }
            }
        }
        Ok(request)
    }
}

/// A JSON value with each of its texts replaced.
fn each_text(value: &Value, by: &impl Fn(&str) -> Result<String>) -> Result<Value> {
    Ok(match value {
        Value::String(text) => Value::String(by(text)?),
        Value::Array(items) => items.iter().map(|item| each_text(item, by)).collect::<Result<_>>()?,
        Value::Object(fields) => {
            let fields = fields
                .iter()
                .map(|(name, field)| Ok((name.clone(), each_text(field, by)?)));
            Value::Object(fields.collect::<Result<_>>()?)
        }
        other => other.clone(),
    })
}

impl AiProvider for ConfiguredProvider {
    fn sent(&self) -> Vec<SentMessage> {
        self.sent.lock().map(|sent| sent.clone()).unwrap_or_default()
    }

    fn secrets_masked(&self) -> Masked {
        self.masked()
    }

    async fn chat(&self, request: ChatRequest) -> Result<ChatResponse> {
        let request = self.clean_chat(request)?;
        if let Ok(mut sent) = self.sent.lock() {
            *sent = sent_messages(&request);
        }
        let mut answer = match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.chat(request)).await,
            Backend::OpenRouter(provider) => self.timed(provider.chat(request)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.chat(request)).await,
            Backend::Claude(provider) => self.timed(provider.chat(request)).await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }?;
        answer.content = self.restored(answer.content);
        if let Some(guard) = &self.guard {
            for call in &mut answer.tool_calls {
                call.arguments = each_text(&call.arguments, &|text| Ok(guard.restore(text)))?;
            }
        }
        Ok(answer)
    }
    async fn generate(&self, mut request: GenerateRequest) -> Result<String> {
        if self.guard.is_some() {
            request.prompt = self.clean(&request.prompt)?;
            request.context = self.clean(&request.context)?;
            if let Some(system) = request.system.take() {
                request.system = Some(self.clean(&system)?);
            }
        }
        match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.generate(request)).await,
            Backend::OpenRouter(provider) => self.timed(provider.generate(request)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.generate(request)).await,
            Backend::Claude(provider) => self.timed(provider.generate(request)).await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }
        .map(|answer| self.restored(answer))
    }
    async fn context_tokens(&self) -> Result<Option<u32>> {
        match &self.backend {
            Backend::Ollama(provider) => provider.context_tokens().await,
            Backend::OpenRouter(provider) => provider.context_tokens().await,
            Backend::OpenAiCompatible(provider) => provider.context_tokens().await,
            Backend::Claude(provider) => provider.context_tokens().await,
            Backend::BuiltIn(_) => Ok(None),
        }
    }
    async fn embed(&self, texts: Vec<String>, options: Value) -> Result<Vec<Vec<f32>>> {
        let texts = match &self.guard {
            Some(guard) => texts.iter().map(|text| guard.masked_text(text)).collect(),
            None => texts,
        };
        match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.embed(texts, options)).await,
            Backend::OpenRouter(provider) => self.timed(provider.embed(texts, options)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.embed(texts, options)).await,
            Backend::Claude(provider) => self.timed(provider.embed(texts, options)).await,
            Backend::BuiltIn(model) => Ok(texts.iter().map(|text| model.embed(text)).collect()),
        }
    }
    async fn summarize(&self, target: String, options: Value) -> Result<String> {
        let target = self.clean(&target)?;
        match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.summarize(target, options)).await,
            Backend::OpenRouter(provider) => self.timed(provider.summarize(target, options)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.summarize(target, options)).await,
            Backend::Claude(provider) => self.timed(provider.summarize(target, options)).await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }
        .map(|answer| self.restored(answer))
    }
    async fn rerank(&self, query: String, candidates: Vec<String>) -> Result<Vec<usize>> {
        let query = self.clean(&query)?;
        let candidates = candidates
            .iter()
            .map(|text| self.clean(text))
            .collect::<Result<Vec<_>>>()?;
        match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.rerank(query, candidates)).await,
            Backend::OpenRouter(provider) => self.timed(provider.rerank(query, candidates)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.rerank(query, candidates)).await,
            Backend::Claude(provider) => self.timed(provider.rerank(query, candidates)).await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }
    }
    async fn analyze_image(&self, request: ImageAnalysisRequest) -> Result<String> {
        match &self.backend {
            Backend::Ollama(provider) => self.timed(provider.analyze_image(request)).await,
            Backend::OpenRouter(provider) => self.timed(provider.analyze_image(request)).await,
            Backend::OpenAiCompatible(provider) => self.timed(provider.analyze_image(request)).await,
            Backend::Claude(provider) => self.timed(provider.analyze_image(request)).await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }
    }
    async fn test_connection(&self) -> Result<ProviderTestResult> {
        match &self.backend {
            Backend::Ollama(provider) => provider.test_connection().await,
            Backend::OpenRouter(provider) => provider.test_connection().await,
            Backend::OpenAiCompatible(provider) => provider.test_connection().await,
            Backend::Claude(provider) => provider.test_connection().await,
            Backend::BuiltIn(_) => bail!(ONLY_VECTORS),
        }
    }
}

/// Whether this provider has a model made for ranking passages (V0.13.65).
pub fn has_reranker(settings: &ProviderSettings) -> bool {
    settings.provider_type == "openai_compatible"
        && openai::reranker(settings.base_url.as_deref().unwrap_or_default()).is_some()
}

/// The model and the length of its vectors, for one written `text-embedding-3-large@1024` (V0.13.64). The length is part of the name, so
/// vectors of another length are another model's to everything that stores or compares them, and are made again.
pub(crate) fn vector_length(model: &str) -> (&str, Option<u32>) {
    model
        .rsplit_once('@')
        .and_then(|(name, length)| Some((name, length.parse().ok()?)))
        .filter(|(_, length)| (32..=8192).contains(length))
        .map_or((model, None), |(name, length)| (name, Some(length)))
}

async fn ollama_image_answer(response: reqwest::Response) -> Result<String> {
    let body: OllamaGenerateResponse = read_json(response, "the vision provider returned an invalid response").await?;
    let answer = body.response.trim().to_owned();
    if answer.is_empty() {
        bail!("the vision provider returned an empty image description")
    }
    Ok(answer)
}

pub fn validate_settings(settings: &ProviderSettings) -> Result<()> {
    if !matches!(
        settings.provider_type.as_str(),
        "ollama" | "openrouter" | "openai_compatible"
    ) {
        bail!("Unsupported AI provider.")
    }
    if settings.name.trim().is_empty() {
        bail!("Provider name is required.")
    }
    let (default_url, provider_path) = match settings.provider_type.as_str() {
        "openrouter" => (OPENROUTER_BASE_URL, "/api/v1"),
        "openai_compatible" => ("", openai::OPENAI_COMPATIBLE_PATH),
        _ => (DEFAULT_BASE_URL, ""),
    };
    let base_url = settings.base_url.as_deref().unwrap_or(default_url).trim();
    if base_url.is_empty() {
        bail!("A base URL is required, for example https://api.example.com/v1.")
    }
    if !(base_url.starts_with("http://") || base_url.starts_with("https://")) {
        bail!("Provider base URL must start with http:// or https://.")
    }
    check_provider_url(base_url, provider_path)?;
    if settings.model.as_deref().unwrap_or_default().trim().is_empty() {
        bail!("A chat model is required.")
    }
    if settings.provider_type == "ollama" {
        let models = [settings.model.as_deref(), settings.embedding_model.as_deref()];
        if let Some(model) = models.into_iter().flatten().find(|model| is_ollama_cloud(model)) {
            bail!("{model} runs in Ollama's cloud, not on your machine. To use it, add a connection to Ollama Cloud, which asks for a key and for the confirmation that content leaves your network.")
        }
    }
    if settings.provider_type == "openrouter"
        && settings.enabled
        && settings.api_key.as_deref().unwrap_or_default().trim().is_empty()
    {
        bail!("An OpenRouter API key is required before enabling cloud AI.")
    }
    if settings.provider_type == "openrouter"
        && settings.enabled
        && settings
            .metadata
            .get("cloud_content_acknowledged")
            .and_then(Value::as_bool)
            != Some(true)
    {
        bail!("Confirm that workspace excerpts leave this device before enabling OpenRouter.")
    }
    if settings.provider_type == "openai_compatible"
        && settings.enabled
        && is_cloud_endpoint(&settings.provider_type, Some(base_url))
        && settings
            .metadata
            .get("cloud_content_acknowledged")
            .and_then(Value::as_bool)
            != Some(true)
    {
        bail!("Confirm that workspace excerpts leave your network before enabling a provider at this address.")
    }
    Ok(())
}

/// Whether an Ollama model is one that a local Ollama passes on to Ollama's cloud (V0.13.54). Its name says so, and nothing else does: the
/// address is that of the local server.
fn is_ollama_cloud(model: &str) -> bool {
    let tag = model.trim().rsplit(':').next().unwrap_or_default();
    model.contains(':') && (tag == "cloud" || tag.ends_with("-cloud"))
}

/// Whether workspace content sent to this provider leaves the device and the private network: always
/// for OpenRouter, never for Ollama (which the operator's allowed hosts already limit), and for an
/// OpenAI-compatible endpoint when its host is neither `localhost` nor a loopback, private or
/// link-local address. A name that is not `localhost` counts as cloud, because it can point
/// anywhere, unless the operator said it is inside (`REPOMEMO_AI_INSIDE_HOSTS`).
pub fn is_cloud_endpoint(provider_type: &str, base_url: Option<&str>) -> bool {
    match provider_type {
        "openrouter" => true,
        "openai_compatible" => {
            let url = base_url.and_then(|url| reqwest::Url::parse(url.trim()).ok());
            let port = url.as_ref().and_then(reqwest::Url::port_or_known_default);
            let host = url
                .and_then(|url| url.host_str().map(str::to_owned))
                .map(|host| {
                    host.trim_start_matches('[')
                        .trim_end_matches(']')
                        .trim_end_matches('.')
                        .to_ascii_lowercase()
                })
                .unwrap_or_default();
            let inside = &endpoint_policy().network.inside_hosts;
            if host == "localhost" || host.ends_with(".localhost") || is_listed(inside, &host, port) {
                return false;
            }
            match host.parse::<IpAddr>() {
                Ok(address) => !is_non_public(&address),
                Err(_) => true,
            }
        }
        _ => false,
    }
}

#[derive(Debug, Deserialize)]
struct OllamaGenerateResponse {
    response: String,
}

#[derive(Debug, Deserialize)]
struct OllamaEmbedResponse {
    embeddings: Vec<Vec<f32>>,
}

#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    #[serde(default)]
    models: Vec<OllamaModel>,
}

#[derive(Debug, Deserialize)]
struct OllamaModel {
    name: String,
}

#[cfg(test)]
mod tests {
    use super::{
        ensure_embeddings, error_message, ollama_chat_body, ollama_chat_response, openrouter_chat_body,
        openrouter_chat_response, parse_ranking, provider_client, validate_settings, ChatMessage, ChatRole,
        GenerateRequest, Usage,
    };

    /// Answers one request on a local port and returns the port.
    async fn local_answer() -> u16 {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            if let Ok((mut stream, _)) = listener.accept().await {
                let mut buffer = [0u8; 1024];
                let _ = stream.read(&mut buffer).await;
                let _ = stream
                    .write_all(
                        b"HTTP/1.1 200 OK
content-length: 2
connection: close

ok",
                    )
                    .await;
            }
        });
        port
    }

    #[tokio::test]
    async fn a_provider_is_reached_directly_even_when_the_environment_names_a_proxy() {
        // Port 9 (discard) refuses connections here: a client that obeys the proxy variable cannot reach the listener.
        std::env::set_var("HTTP_PROXY", "http://127.0.0.1:9");
        std::env::set_var("http_proxy", "http://127.0.0.1:9");
        let provider = provider_client(std::time::Duration::from_secs(5), false).unwrap();
        let control = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(5))
            .build()
            .unwrap();
        std::env::remove_var("HTTP_PROXY");
        std::env::remove_var("http_proxy");
        let port = local_answer().await;
        let answer = provider.get(format!("http://127.0.0.1:{port}/")).send().await;
        assert_eq!(answer.expect("reached directly").status(), 200);
        // The control client built in the same window goes through the proxy and fails: the test would catch a missing no_proxy.
        let port = local_answer().await;
        assert!(control.get(format!("http://127.0.0.1:{port}/")).send().await.is_err());
    }

    fn generate_request() -> GenerateRequest {
        GenerateRequest {
            system: Some("Be brief.".to_owned()),
            prompt: "Question?".to_owned(),
            context: "Some context".to_owned(),
            options: json!({ "temperature": 0.5 }),
        }
    }

    #[test]
    fn generate_is_a_system_and_a_user_message() {
        let chat = generate_request().to_chat();
        assert_eq!(
            chat.messages,
            vec![
                ChatMessage::new(ChatRole::System, "Be brief."),
                ChatMessage::new(ChatRole::User, "Question?\n\nContext:\nSome context"),
            ]
        );
        let default = GenerateRequest {
            system: None,
            ..generate_request()
        };
        assert!(default.to_chat().messages[0]
            .content
            .starts_with("You are RepoMemo's assistant"));
    }

    #[test]
    fn ollama_chat_body_keeps_the_prompt_and_asks_for_room() {
        let body = ollama_chat_body("llama3.2", &generate_request().to_chat());
        assert_eq!(body["model"], "llama3.2");
        assert_eq!(body["stream"], false);
        assert_eq!(body["messages"][0], json!({ "role": "system", "content": "Be brief." }));
        assert_eq!(body["messages"][1]["role"], "user");
        assert_eq!(body["options"]["num_ctx"], 8192);
        assert_eq!(body["options"]["temperature"], 0.5);
        let mut request = generate_request().to_chat();
        request.options = json!({ "num_ctx": 2048 });
        assert_eq!(ollama_chat_body("m", &request)["options"]["num_ctx"], 2048);
    }

    #[test]
    fn openrouter_chat_body_is_the_request_generate_always_sent() {
        let body = openrouter_chat_body("openai/gpt-4o-mini", &generate_request().to_chat());
        assert_eq!(
            body,
            json!({
                "model": "openai/gpt-4o-mini",
                "messages": [
                    { "role": "system", "content": "Be brief." },
                    { "role": "user", "content": "Question?\n\nContext:\nSome context" }
                ],
                "temperature": 0.5,
            })
        );
        let mut request = generate_request().to_chat();
        request.options = json!({});
        assert_eq!(openrouter_chat_body("m", &request)["temperature"], 0.2);
    }

    #[test]
    fn usage_is_read_when_the_provider_returns_it() {
        let ollama = ollama_chat_response(&json!({
            "message": { "role": "assistant", "content": " Hi " },
            "prompt_eval_count": 12,
            "eval_count": 3
        }));
        assert_eq!(ollama.content, "Hi");
        assert_eq!(
            ollama.usage,
            Some(Usage {
                input_tokens: 12,
                output_tokens: 3,
                cached_tokens: 0,
            })
        );
        let open = openrouter_chat_response(
            "m",
            &json!({
                "choices": [{ "message": { "content": "Hello" } }],
                "usage": { "prompt_tokens": 20, "completion_tokens": 5, "total_tokens": 25 }
            }),
        );
        assert_eq!(open.content, "Hello");
        assert_eq!(
            open.usage,
            Some(Usage {
                input_tokens: 20,
                output_tokens: 5,
                cached_tokens: 0,
            })
        );
    }

    #[test]
    fn context_lengths_are_found_per_provider() {
        let ollama = json!({ "model_info": { "general.architecture": "llama", "llama.context_length": 131072 } });
        assert_eq!(super::ollama_context_length(&ollama), Some(131_072));
        assert_eq!(super::ollama_context_length(&json!({ "model_info": {} })), None);
        let models = json!({ "data": [
            { "id": "a/b", "context_length": 8000 },
            { "id": "openai/gpt-4o-mini", "context_length": 128000 }
        ] });
        assert_eq!(
            super::openrouter_context_length(&models, "openai/gpt-4o-mini"),
            Some(128_000)
        );
        assert_eq!(super::openrouter_context_length(&models, "missing"), None);
    }
    #[test]
    fn usage_is_none_when_the_provider_omits_it() {
        assert_eq!(
            ollama_chat_response(&json!({ "message": { "content": "x" } })).usage,
            None
        );
        let empty = openrouter_chat_response("m", &json!({ "choices": [] }));
        assert_eq!(empty.usage, None);
        assert_eq!(empty.content, "");
    }

    #[test]
    fn rankings_cover_every_candidate_once() {
        assert_eq!(parse_ranking("Here you go: [2, 0, 2, 9, \"1\"]", 4), vec![2, 0, 1, 3]);
        assert_eq!(parse_ranking("no idea", 3), vec![0, 1, 2]);
    }

    #[test]
    fn the_length_of_vectors_is_read_from_the_name() {
        use super::vector_length;
        assert_eq!(
            vector_length("text-embedding-3-large@1024"),
            ("text-embedding-3-large", Some(1024))
        );
        for whole in [
            "bge-m3:latest",
            "text-embedding@latest",
            "embed@20260101",
            "@cf/baai/bge-m3",
        ] {
            assert_eq!(vector_length(whole), (whole, None));
        }
    }

    #[test]
    fn what_was_sent_is_kept_as_it_was_sent() {
        let calls = vec![crate::ToolCall {
            id: "1".to_owned(),
            name: "search".to_owned(),
            arguments: json!({ "query": "x" }),
        }];
        let request = crate::ChatRequest {
            messages: vec![
                ChatMessage::new(ChatRole::User, "é".repeat(super::SENT_CHARS + 1)),
                ChatMessage::assistant_calls("", calls),
            ],
            tools: Vec::new(),
            options: json!({}),
        };
        let sent = super::sent_messages(&request);
        assert!(sent[0].text.ends_with("[The rest is not kept here.]"));
        assert_eq!(
            (sent[1].role.as_str(), sent[1].text.as_str()),
            ("assistant", "search {\"query\":\"x\"}")
        );
    }

    #[test]
    fn a_workspace_that_stays_on_its_network_has_no_cloud_model() {
        let mut settings = settings();
        settings.metadata["cloud_mode"] = json!("refuse");
        assert!(super::provider_from_settings(settings.clone()).is_ok(), "a local one");
        settings.provider_type = "openrouter".to_owned();
        settings.base_url = None;
        settings.api_key = Some("key".to_owned());
        let refused = super::may_be_called(&settings).unwrap_err().to_string();
        assert!(refused.contains("Nothing was sent"), "{refused}");
        settings.metadata["cloud_mode"] = json!(null);
        assert!(super::may_be_called(&settings).is_ok());
    }

    #[test]
    fn a_cut_off_refuses_and_says_why() {
        assert!(super::refuse_when_cut_off(false).is_ok());
        assert!(super::refuse_when_cut_off(true)
            .unwrap_err()
            .to_string()
            .contains("cut off"));
    }

    #[test]
    fn embeddings_must_match_inputs() {
        assert!(ensure_embeddings(vec![vec![0.1], vec![0.2]], 2).is_ok());
        assert!(ensure_embeddings(vec![vec![0.1]], 2).is_err());
        assert!(ensure_embeddings(vec![vec![0.1], Vec::new()], 2).is_err());
    }
    use repomemo_domain::ProviderSettings;
    use serde_json::json;

    fn settings() -> ProviderSettings {
        ProviderSettings {
            id: "provider".to_owned(),
            workspace_id: Some("workspace".to_owned()),
            provider_type: "ollama".to_owned(),
            name: "Local Ollama".to_owned(),
            base_url: Some("http://127.0.0.1:11434".to_owned()),
            model: Some("llama3.2".to_owned()),
            embedding_model: None,
            enabled: false,
            metadata: json!({}),
            api_key: None,
        }
    }

    fn compatible(base_url: &str) -> ProviderSettings {
        ProviderSettings {
            provider_type: "openai_compatible".to_owned(),
            name: "Endpoint".to_owned(),
            base_url: Some(base_url.to_owned()),
            model: Some("some-model".to_owned()),
            enabled: true,
            metadata: json!({}),
            ..settings()
        }
    }

    #[test]
    fn loopback_and_private_hosts_are_local_and_others_are_cloud() {
        use super::is_cloud_endpoint;
        for local in [
            "http://localhost:1234/v1",
            "http://127.0.0.1:8000/v1",
            "http://192.168.1.20:8080/v1",
            "http://10.0.0.5/v1",
            "http://[::1]:8080/v1",
            "http://llm.localhost/v1",
        ] {
            assert!(!is_cloud_endpoint("openai_compatible", Some(local)), "{local}");
        }
        for cloud in [
            "https://api.openai.com/v1",
            "https://api.groq.com/openai/v1",
            "http://8.8.8.8/v1",
            "https://llm.internal.example/v1",
        ] {
            assert!(is_cloud_endpoint("openai_compatible", Some(cloud)), "{cloud}");
        }
        assert!(is_cloud_endpoint("openrouter", None));
        assert!(!is_cloud_endpoint("ollama", Some("http://example.com")));
    }

    #[test]
    fn a_compatible_endpoint_needs_an_address_a_model_and_for_cloud_the_acknowledgement() {
        let mut local = compatible("http://localhost:1234/v1");
        assert!(validate_settings(&local).is_ok());
        local.base_url = None;
        assert!(validate_settings(&local).is_err());
        let mut cloud = compatible("https://api.example.com/v1");
        assert!(validate_settings(&cloud).is_err());
        cloud.metadata = json!({ "cloud_content_acknowledged": true });
        assert!(validate_settings(&cloud).is_ok());
        cloud.api_key = None;
        assert!(validate_settings(&cloud).is_ok(), "the key is optional");
        cloud.model = None;
        assert!(validate_settings(&cloud).is_err());
        cloud.model = Some("m".to_owned());
        cloud.base_url = Some("ftp://api.example.com/v1".to_owned());
        assert!(validate_settings(&cloud).is_err());
    }
    #[test]
    fn validates_local_provider_settings() {
        assert!(validate_settings(&settings()).is_ok());
    }

    #[test]
    fn rejects_unsupported_and_incomplete_settings() {
        let mut unsupported = settings();
        unsupported.provider_type = "openai".to_owned();
        assert!(validate_settings(&unsupported).is_err());
        let mut incomplete = settings();
        incomplete.model = None;
        assert!(validate_settings(&incomplete).is_err());
    }

    #[test]
    fn enabled_openrouter_requires_key() {
        let mut cloud = settings();
        cloud.provider_type = "openrouter".to_owned();
        cloud.enabled = true;
        cloud.base_url = Some("https://openrouter.ai/api/v1".to_owned());
        cloud.model = Some("openai/gpt-4o-mini".to_owned());
        assert!(validate_settings(&cloud).is_err());
        cloud.api_key = Some("key".to_owned());
        cloud.metadata = json!({ "cloud_content_acknowledged": true });
        assert!(validate_settings(&cloud).is_ok());
    }

    #[test]
    fn reads_provider_error_messages() {
        assert_eq!(
            error_message(&json!({"error": {"code": 402, "message": "Insufficient credits."}})).as_deref(),
            Some("Insufficient credits")
        );
        assert_eq!(
            error_message(
                &json!({"error": {"message": "Provider returned error", "metadata": {"raw": "model overloaded"}}})
            )
            .as_deref(),
            Some("Provider returned error (model overloaded)")
        );
        assert_eq!(
            error_message(&json!({"error": "model 'llama9' not found"})).as_deref(),
            Some("model 'llama9' not found")
        );
        assert_eq!(error_message(&json!({"choices": []})), None);
    }

    #[test]
    fn provider_urls_cannot_reach_metadata_or_embed_credentials() {
        use super::{check_provider_url_for, EndpointPolicy};
        let check_provider_url_with = |url: &str, policy: &EndpointPolicy| check_provider_url_for(url, "", policy);
        let open = EndpointPolicy::default();
        for allowed in [
            "http://127.0.0.1:11434",
            "http://localhost:11434",
            "https://openrouter.ai/api/v1",
            "http://192.168.1.20:11434",
            "http://[::1]:11434",
        ] {
            assert!(
                check_provider_url_with(allowed, &open).is_ok(),
                "{allowed} should be allowed"
            );
        }
        for refused in [
            "http://169.254.169.254/latest/meta-data",
            "http://metadata.google.internal/computeMetadata/v1",
            "http://[fe80::1]:11434",
            "http://[fd00:ec2::254]/",
            "http://[::ffff:169.254.169.254]/",
            "http://0.0.0.0:11434",
            "http://100.100.100.200/",
            "http://user:secret@example.com/",
            "ftp://example.com/",
            "not a url",
        ] {
            assert!(
                check_provider_url_with(refused, &open).is_err(),
                "{refused} should be refused"
            );
        }

        let restricted = EndpointPolicy {
            allowed_hosts: Some(vec!["127.0.0.1".to_owned(), ".openrouter.ai".to_owned()]),
            ..EndpointPolicy::default()
        };
        assert!(check_provider_url_with("http://127.0.0.1:11434", &restricted).is_ok());
        assert!(check_provider_url_with("https://openrouter.ai/api/v1", &restricted).is_ok());
        assert!(check_provider_url_with("https://eu.openrouter.ai/api/v1", &restricted).is_ok());
        assert!(check_provider_url_with("https://evil-openrouter.ai/api/v1", &restricted).is_err());
        assert!(check_provider_url_with("http://10.0.0.5:11434", &restricted).is_err());
    }

    #[test]
    fn the_built_in_policy_allows_this_machine_and_the_listed_providers_only() {
        use super::{check_provider_url_for, EndpointPolicy};
        let built_in = EndpointPolicy::built_in();
        let ollama = |url: &str| check_provider_url_for(url, "", &built_in);
        let openrouter = |url: &str| check_provider_url_for(url, "/api/v1", &built_in);
        for allowed in [
            "http://127.0.0.1:11434",
            "http://localhost:11434",
            "http://localhost:11434/",
            "http://[::1]:11434",
        ] {
            assert!(ollama(allowed).is_ok(), "{allowed} should be allowed");
        }
        for allowed in [
            "https://openrouter.ai/api/v1",
            "https://openrouter.ai/api/v1/",
            "https://openrouter.ai:443/api/v1",
            "https://openrouter.ai",
        ] {
            assert!(openrouter(allowed).is_ok(), "{allowed} should be allowed");
        }
        for refused in [
            "http://192.168.1.20:11434",
            "http://10.0.0.5:11434",
            "https://api.openai.com/v1",
            "https://eu.openrouter.ai/api/v1",
        ] {
            assert!(ollama(refused).is_err(), "{refused} should be refused");
            assert!(openrouter(refused).is_err(), "{refused} should be refused");
        }
        for (host, path) in super::providers::listed_hosts() {
            let compatible = |url: String| check_provider_url_for(&url, "/v1", &built_in);
            assert!(compatible(format!("https://{host}{path}")).is_ok(), "{host}");
            assert!(compatible(format!("https://{host}:8443{path}")).is_err(), "{host}");
            assert!(compatible(format!("https://eu.{host}{path}")).is_err(), "{host}");
        }
    }

    #[test]
    fn a_wait_is_read_from_the_words_and_an_error_from_a_list() {
        use super::named_wait;
        assert_eq!(named_wait("Quota exceeded. Please retry in 12.5s."), Some(13));
        assert_eq!(named_wait("Rate limit reached. Please try again in 7s."), Some(7));
        assert_eq!(named_wait("Please try again in 120ms."), Some(1));
        assert_eq!(named_wait("Please try again in 2m59.5s."), None, "too long to wait");
        assert_eq!(named_wait("You have no credit left."), None);
        let gemini = json!([{ "error": { "code": 400, "message": "Bad request." } }]);
        assert_eq!(error_message(&gemini).as_deref(), Some("Bad request"));
    }

    #[test]
    fn a_refusal_means_the_same_from_every_provider() {
        let meant = super::meant_status;
        assert_eq!(meant(429, r#"{"error":{"code":"insufficient_quota"}}"#), 402);
        assert_eq!(
            meant(400, r#"{"error":{"message":"Your credit balance is too low"}}"#),
            402
        );
        assert_eq!(
            meant(429, r#"{"error":{"message":"You exceeded your current quota"}}"#),
            429
        );
        assert_eq!(meant(400, r#"{"error":{"code":"context_length_exceeded"}}"#), 413);
        assert_eq!(
            meant(400, r#"{"error":{"message":"temperature is not supported"}}"#),
            400
        );
        assert_eq!(meant(503, "maximum context length"), 503);
    }

    #[test]
    fn a_cloud_model_does_not_pass_as_a_local_one() {
        for (model, cloud) in [
            ("gpt-oss:120b-cloud", true),
            ("glm-5:cloud", true),
            ("llama3.1:8b", false),
            ("cloud", false),
        ] {
            let mut settings = settings();
            settings.model = Some(model.to_owned());
            assert_eq!(super::validate_settings(&settings).is_err(), cloud, "{model}");
        }
    }

    #[test]
    fn hosts_and_proxies_of_a_company_are_read() {
        let inside = ["ai.acme.example:8443".to_owned(), ".lan.example".to_owned()];
        assert!(super::is_listed(&inside, "ai.acme.example", Some(8443)));
        assert!(!super::is_listed(&inside, "ai.acme.example", Some(443)));
        assert!(super::is_listed(&inside, "gpu.lan.example", Some(443)));
        assert!(!super::is_listed(&inside, "lan.example.net", Some(443)));
        assert!(super::read_proxy("http://proxy.acme.example:3128").is_ok());
        for wrong in ["proxy.acme.example:3128", "socks5://proxy:1080", ""] {
            assert!(super::read_proxy(wrong).is_err(), "{wrong}");
        }
        assert!(super::read_certificates(b"not a certificate").is_err());
    }

    #[test]
    fn a_key_can_be_a_file_of_the_key_folder_and_no_other() {
        let folder = std::env::temp_dir().join(format!("repomemo-keys-{}", std::process::id()));
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("claude"), "k1\n").unwrap();
        let read = |key: &str| super::read_key(key, Some(&folder));
        assert_eq!(read("file:claude").unwrap(), "k1");
        std::fs::write(folder.join("claude"), "k2").unwrap();
        assert_eq!(read("file:claude").unwrap(), "k2", "it is read each time");
        assert_eq!(read("sk-plain").unwrap(), "sk-plain");
        for wrong in [
            "file:",
            "file:../claude",
            "file:a/b",
            "file:C:\\k",
            "file:.hidden",
            "file:none",
        ] {
            assert!(read(wrong).is_err(), "{wrong}");
        }
        assert!(super::read_key("file:claude", None).is_err(), "no folder is named");
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_key_is_sent_as_its_server_takes_it() {
        let sent = |address: &str, key: &str, header: &str| {
            let request = super::authorized(reqwest::Client::new().get(address), address, key);
            let request = request.build().unwrap();
            request
                .headers()
                .get(header)
                .map(|value| value.to_str().unwrap().to_owned())
        };
        let azure = "https://acme.openai.azure.com/openai/v1";
        assert_eq!(sent(azure, "k1", "api-key").as_deref(), Some("k1"));
        assert_eq!(sent(azure, "k1", "authorization"), None);
        assert_eq!(
            sent(azure, "eyJ.a.b", "authorization").as_deref(),
            Some("Bearer eyJ.a.b")
        );
        assert_eq!(
            sent("https://ai.example.com/v1", "k1", "authorization").as_deref(),
            Some("Bearer k1")
        );
        let headers = "X-Team: ops; Authorization: Bearer k2; Host: elsewhere";
        let gateway = |header| sent("https://ai.example.com/v1", headers, header);
        assert_eq!(gateway("x-team").as_deref(), Some("ops"));
        assert_eq!(gateway("authorization").as_deref(), Some("Bearer k2"));
        assert_eq!(gateway("host"), None);
    }

    #[test]
    fn only_claude_and_gpt_read_a_scan() {
        assert!(super::reads_scans(&compatible("https://api.anthropic.com/v1")));
        assert!(super::reads_scans(&compatible("https://api.openai.com/v1")));
        assert!(!super::reads_scans(&compatible("https://api.groq.com/openai/v1")));
        assert!(!super::reads_scans(&settings()));
        assert!(super::gpt::refused_picture(super::PDF, super::PDF_BYTES + 1).is_some());
        assert!(super::gpt::refused_picture(super::PDF, 1_000).is_none());
    }

    /// E2: a provider address is a host and a port, with no other service of this machine and no
    /// path beyond the provider's own.
    #[test]
    fn the_built_in_policy_reaches_neither_other_ports_nor_other_paths() {
        use super::{check_provider_url_for, EndpointPolicy};
        let built_in = EndpointPolicy::built_in();
        let ollama = |url: &str| check_provider_url_for(url, "", &built_in);
        let openrouter = |url: &str| check_provider_url_for(url, "/api/v1", &built_in);
        for refused in [
            // The server's own port, SSH, and the default port of http.
            "http://127.0.0.1:3020",
            "http://127.0.0.1:22",
            "http://127.0.0.1",
            "http://localhost:3021",
            "http://[::1]:8080",
            // Paths and queries of Ollama's other endpoints.
            "http://localhost:11434/api/pull",
            "http://127.0.0.1:11434/api/tags",
            "http://127.0.0.1:11434/?model=x",
            "http://127.0.0.1:11434/#frag",
        ] {
            let error = ollama(refused).expect_err(refused).to_string();
            assert!(!error.is_empty(), "{refused}");
        }
        for refused in [
            "https://openrouter.ai:8443/api/v1",
            "http://openrouter.ai/api/v1",
            "https://openrouter.ai/api/v2",
            "https://openrouter.ai/other",
            "https://openrouter.ai/api/v1?x=1",
        ] {
            assert!(openrouter(refused).is_err(), "{refused} should be refused");
        }
        // Another provider's path is not this provider's.
        assert!(check_provider_url_for("https://openrouter.ai/api/v1", "", &built_in).is_err());
        assert!(check_provider_url_for("http://127.0.0.1:11434/api/v1", "/api/v1", &built_in).is_err());
    }

    /// The dialog offers each listed provider at an address the policy takes, and no other path of its host passes.
    #[test]
    fn a_listed_provider_is_reached_at_its_own_path_only() {
        use super::{check_provider_url_for, EndpointPolicy};
        let any_host = EndpointPolicy {
            allowed_hosts: None,
            public_hostnames_only: true,
            provider_paths_only: true,
            network: super::Network::default(),
        };
        for (host, path) in super::providers::listed_hosts() {
            let address = format!("https://{host}{path}");
            assert!(check_provider_url_for(&address, "/v1", &any_host).is_ok(), "{address}");
            assert!(check_provider_url_for(&format!("{address}/"), "/v1", &any_host).is_ok());
            for refused in [
                format!("{address}/files"),
                format!("https://{host}/v2"),
                format!("{address}?key=x"),
            ] {
                assert!(check_provider_url_for(&refused, "/v1", &any_host).is_err(), "{refused}");
            }
            // As Ollama or OpenRouter it is refused: their requests are not the ones it answers.
            assert!(check_provider_url_for(&format!("https://{host}"), "", &any_host).is_err());
            assert!(check_provider_url_for(&format!("https://{host}"), "/api/v1", &any_host).is_err());
        }
    }

    #[test]
    fn an_operators_list_may_name_ports_suffixes_and_gateways() {
        use super::{check_provider_url_for, parse_allowed_host, validate_allowed_host, AllowedHost, EndpointPolicy};
        assert_eq!(
            parse_allowed_host("[::1]:11434"),
            Some(AllowedHost {
                host: "::1".to_owned(),
                suffix: false,
                port: Some(11434)
            })
        );
        assert_eq!(
            parse_allowed_host(".Example.com:8443"),
            Some(AllowedHost {
                host: "example.com".to_owned(),
                suffix: true,
                port: Some(8443)
            })
        );
        assert_eq!(
            parse_allowed_host("::1"),
            Some(AllowedHost {
                host: "::1".to_owned(),
                suffix: false,
                port: None
            })
        );
        assert_eq!(parse_allowed_host("llm.internal").unwrap().port, None);
        for unreadable in ["", "host:", "host:99999", "host:abc", "[::1", "[::1]x", ":8080"] {
            assert!(parse_allowed_host(unreadable).is_none(), "{unreadable}");
            assert!(validate_allowed_host(unreadable).is_err(), "{unreadable}");
        }
        assert!(validate_allowed_host("llm.internal:8080").is_ok());

        // An entry with a port limits the port; one without allows any, and paths are the operator's.
        let operator = EndpointPolicy {
            allowed_hosts: Some(vec![
                "llm.internal:8080".to_owned(),
                "127.0.0.1".to_owned(),
                ".example.com:443".to_owned(),
            ]),
            ..EndpointPolicy::default()
        };
        let check = |url: &str| check_provider_url_for(url, "", &operator);
        assert!(check("http://llm.internal:8080/v1").is_ok());
        assert!(check("http://llm.internal:9090/v1").is_err());
        assert!(
            check("http://127.0.0.1:3020").is_ok(),
            "no port in the entry: any port, as chosen"
        );
        assert!(
            check("http://127.0.0.1:11434/api/pull").is_ok(),
            "paths are not limited outside the built-in list"
        );
        assert!(check("https://eu.example.com/v1").is_ok());
        assert!(check("https://eu.example.com:8443/v1").is_err());
    }

    #[test]
    fn resolved_addresses_are_filtered_before_connecting() {
        use super::permitted_addresses;
        use std::net::SocketAddr;
        let at = |text: &str| text.parse::<SocketAddr>().unwrap();
        let mixed = vec![
            at("10.0.0.5:0"),
            at("93.184.216.34:0"),
            at("169.254.169.254:0"),
            at("[fd00::1]:0"),
        ];
        assert_eq!(
            permitted_addresses("openrouter.ai", mixed.clone(), true),
            vec![at("93.184.216.34:0")],
            "public addresses only"
        );
        assert_eq!(
            permitted_addresses("llm.internal", mixed, false),
            vec![at("10.0.0.5:0"), at("93.184.216.34:0"), at("[fd00::1]:0")],
            "an operator's own list may name internal hosts, but never metadata addresses"
        );
        assert_eq!(
            permitted_addresses("localhost", vec![at("127.0.0.1:0")], true),
            vec![at("127.0.0.1:0")]
        );
        assert!(
            permitted_addresses("evil.example", vec![at("127.0.0.1:0")], true).is_empty(),
            "a name pointed at loopback is refused"
        );
    }

    #[test]
    fn ipv6_forms_that_carry_an_ipv4_address_are_never_called() {
        use super::is_forbidden_address;
        for text in [
            "64:ff9b::a9fe:a9fe",
            "64:ff9b:1::1",
            "2002:a9fe:a9fe::1",
            "::a9fe:a9fe",
            "::10.0.0.1",
            "fec0::1",
        ] {
            assert!(is_forbidden_address(&text.parse().unwrap()), "{text}");
        }
        for text in ["::1", "fd00::1", "2001:4860:4860::8888", "93.184.216.34", "127.0.0.1"] {
            assert!(!is_forbidden_address(&text.parse().unwrap()), "{text}");
        }
    }

    #[test]
    fn disabled_provider_is_not_eligible_for_ai_calls() {
        assert!(!settings().enabled);
    }
}
