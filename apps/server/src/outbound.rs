//! Opt-in signed outbound webhooks (V0.8.4).
//!
//! An administrator adds an endpoint; its address must be on the operator's list (`REPOMEMO_OUTBOUND_HOSTS`, empty means
//! off) and is checked again at every send. Each event is signed with the endpoint's secret
//! (`X-RepoMemo-Signature: v1=<hmac-sha256 of "{timestamp}.{body}">`) and carries identifiers and counts only. An event has one
//! id for every endpoint and every retry, so a receiver can tell a repeat from a new event. A failed delivery is retried after
//! 30 s, 2 min, 10 min and 1 h and then given up. A disabled endpoint, a deleted one or an address that is no longer approved
//! receives nothing that was still queued.

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::{Arc, Mutex},
    time::Duration,
};

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use repomemo_api::{RemoteGitPolicy, RepoMemoCore};
use repomemo_domain::{OutboundDelivery, OutboundEndpoint};
use repomemo_storage::{outbound_event, DueDelivery, OUTBOUND_EVENTS};
use ring::hmac;
use serde::{Deserialize, Serialize};
use tokio::sync::Notify;

use crate::{record_workspace_activity, require_workspace_admin, ApiError, AppState, ManagingSubject};

const SEND_TIMEOUT: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_secs(3);
const BATCH: i64 = 50;
const MAX_NAME_CHARS: usize = repomemo_domain::limits::SHORT_NAME_CHARS;
const MAX_URL_CHARS: usize = 2_000;
/// The most pinned clients kept; past it the cache starts again.
const MAX_CLIENTS: usize = 64;

/// What names one client: who it says it is, the host and the addresses it may connect to.
type ClientKey = (&'static str, String, Vec<SocketAddr>);

/// HTTP clients that connect only to addresses that were checked (V0.11.32). Each client resolves its host to exactly those
/// addresses, so a name that answers differently a moment later is never connected to, and it is reused while the host keeps
/// resolving the same way.
#[derive(Clone, Default)]
pub(crate) struct PinnedClients {
    cache: Arc<Mutex<HashMap<ClientKey, reqwest::Client>>>,
}

impl PinnedClients {
    pub(crate) fn client(
        &self,
        user_agent: &'static str,
        host: &str,
        addresses: &[SocketAddr],
    ) -> Result<reqwest::Client, String> {
        let key = (user_agent, host.to_owned(), addresses.to_vec());
        let mut cache = self.cache.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(client) = cache.get(&key) {
            return Ok(client.clone());
        }
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(SEND_TIMEOUT)
            // A proxy would resolve the name again, which is what pinning prevents.
            .no_proxy()
            .resolve_to_addrs(host, addresses)
            .user_agent(user_agent)
            .build()
            .map_err(|error| error.to_string())?;
        if cache.len() >= MAX_CLIENTS {
            cache.clear();
        }
        cache.insert(key, client.clone());
        Ok(client)
    }
}

#[derive(Clone)]
pub(crate) struct OutboundService {
    core: RepoMemoCore,
    policy: Arc<RemoteGitPolicy>,
    clients: PinnedClients,
    wake: Arc<Notify>,
}

impl OutboundService {
    pub(crate) fn new(core: RepoMemoCore, allowed_hosts: Vec<String>) -> anyhow::Result<Self> {
        Ok(Self {
            core,
            policy: Arc::new(RemoteGitPolicy::with_allowed_hosts(allowed_hosts)),
            clients: PinnedClients::default(),
            wake: Arc::new(Notify::new()),
        })
    }

    /// Whether the operator has named any host.
    pub(crate) fn is_available(&self) -> bool {
        self.policy.is_enabled()
    }

    /// Checks an address and returns it in a normal form: `https` (`http` only to this machine), no credentials, on the list.
    pub(crate) fn check_destination(&self, raw: &str) -> Result<String, ApiError> {
        if !self.policy.is_enabled() {
            return Err(ApiError::bad_request(
                "Outbound webhooks are off on this server. Its operator turns them on by setting REPOMEMO_OUTBOUND_HOSTS to the hosts they may use.",
            ));
        }
        let raw = raw.trim();
        if raw.is_empty() || raw.len() > MAX_URL_CHARS {
            return Err(ApiError::bad_request("Enter the address events are sent to."));
        }
        let url = reqwest::Url::parse(raw).map_err(|_| ApiError::bad_request("That is not a valid address."))?;
        let host = url
            .host_str()
            .map(|host| host.trim_matches(['[', ']']).to_ascii_lowercase())
            .ok_or_else(|| ApiError::bad_request("That is not a valid address."))?;
        let local = matches!(host.as_str(), "localhost" | "127.0.0.1" | "::1");
        if url.scheme() != "https" && !(url.scheme() == "http" && local) {
            return Err(ApiError::bad_request("Only https addresses can receive events."));
        }
        if !url.username().is_empty() || url.password().is_some() || url.fragment().is_some() {
            return Err(ApiError::bad_request(
                "The address cannot carry a name, a password or a fragment. The signature authenticates the sender.",
            ));
        }
        self.policy
            .check_destination(&host, url.port())
            .map_err(|error| ApiError::bad_request(format!("{error:#}")))?;
        Ok(url.to_string())
    }

    /// A client that connects only to the addresses the host of `url` resolves to now, all of them allowed as destinations.
    pub(crate) async fn pinned_client(&self, user_agent: &'static str, url: &str) -> Result<reqwest::Client, String> {
        let (host, addresses) = check_resolved(url).await?;
        self.clients.client(user_agent, &host, &addresses)
    }

    /// Sends what is due, once. Returns how many deliveries were attempted.
    pub(crate) async fn dispatch_due(&self) -> usize {
        let due = match self.core.storage().due_outbound_deliveries(BATCH).await {
            Ok(due) => due,
            Err(error) => {
                tracing::warn!(error = %error, "Outbound deliveries could not be read");
                return 0;
            }
        };
        let mut attempted = 0;
        for delivery in due {
            if self.send(&delivery).await {
                attempted += 1;
            }
        }
        attempted
    }

    async fn send(&self, delivery: &DueDelivery) -> bool {
        let storage = self.core.storage();
        if !delivery.enabled {
            let _ = storage
                .cancel_outbound_delivery(&delivery.id, "The endpoint was turned off.")
                .await;
            return false;
        }
        // The operator may have taken the host off the list since the endpoint was made.
        if self.check_destination(&delivery.url).is_err() {
            let _ = storage
                .cancel_outbound_delivery(&delivery.id, "The address is no longer an approved destination.")
                .await;
            return false;
        }
        let client = match self.pinned_client("RepoMemo-Webhook", &delivery.url).await {
            Ok(client) => client,
            Err(reason) => {
                let _ = storage.record_outbound_attempt(delivery, None, Some(&reason)).await;
                return true;
            }
        };
        let Some(secret) = storage.open_outbound_secret(&delivery.endpoint_id).await.ok().flatten() else {
            let _ = storage
                .record_outbound_attempt(delivery, None, Some("The signing secret could not be opened."))
                .await;
            return true;
        };
        let timestamp = chrono::Utc::now().timestamp().to_string();
        let signature = sign(&secret, &timestamp, &delivery.payload);
        let attempt = delivery.attempts + 1;
        let outcome = client
            .post(&delivery.url)
            .header("Content-Type", "application/json")
            .header("X-RepoMemo-Event", &delivery.event_type)
            .header("X-RepoMemo-Event-Id", &delivery.event_id)
            .header("X-RepoMemo-Delivery", &delivery.id)
            .header("X-RepoMemo-Attempt", attempt.to_string())
            .header("X-RepoMemo-Timestamp", &timestamp)
            .header("X-RepoMemo-Signature", signature)
            .body(delivery.payload.clone())
            .send()
            .await;
        let (code, error) = match outcome {
            Ok(response) => {
                let code = response.status().as_u16();
                (
                    Some(code),
                    (!(200..300).contains(&code)).then(|| format!("The destination answered {code}.")),
                )
            }
            // The text can name the address but never the secret.
            Err(error) => (
                None,
                Some(format!("The destination could not be reached: {}", error.without_url())),
            ),
        };
        if let Err(error) = storage.record_outbound_attempt(delivery, code, error.as_deref()).await {
            tracing::warn!(error = %error, "An outbound delivery's outcome could not be recorded");
        }
        true
    }

    /// Sends what is due now and then every few seconds, or as soon as it is woken.
    pub(crate) fn start(&self) -> tokio::task::JoinHandle<()> {
        let service = self.clone();
        tokio::spawn(async move {
            loop {
                service.dispatch_due().await;
                tokio::select! {
                    _ = tokio::time::sleep(POLL) => {}
                    _ = service.wake.notified() => {}
                }
            }
        })
    }
}

/// The first address of a list that is never allowed as a destination (link-local, cloud metadata, multicast, unspecified).
pub(crate) fn first_forbidden(addresses: &[std::net::IpAddr]) -> Option<std::net::IpAddr> {
    addresses.iter().copied().find(repomemo_ai::is_forbidden_address)
}

/// Resolves the host of a destination and refuses it when any address it names is never allowed. The host list and the literal
/// address check cannot see where a name points, so this runs just before each send (V0.8.15). The addresses are returned so
/// that the connection uses them and nothing else (V0.11.32): a name resolved again by the connection could answer another one.
pub(crate) async fn check_resolved(url: &str) -> Result<(String, Vec<SocketAddr>), String> {
    let parsed = reqwest::Url::parse(url).map_err(|_| "The address is not valid.".to_owned())?;
    let host = parsed
        .host_str()
        .ok_or_else(|| "The address has no host.".to_owned())?
        .to_owned();
    let port = parsed.port_or_known_default().unwrap_or(443);
    let name = host.trim_matches(['[', ']']).to_owned();
    let addresses = tokio::net::lookup_host((name.clone(), port))
        .await
        .map_err(|_| "The host could not be resolved.".to_owned())?
        .collect::<Vec<_>>();
    allowed_addresses(&addresses)?;
    Ok((name, addresses))
}

/// Refuses an empty list and a list that names any address never allowed as a destination.
pub(crate) fn allowed_addresses(addresses: &[SocketAddr]) -> Result<(), String> {
    if addresses.is_empty() {
        return Err("The host could not be resolved.".to_owned());
    }
    let ips = addresses.iter().map(|socket| socket.ip()).collect::<Vec<_>>();
    match first_forbidden(&ips) {
        Some(_) => Err("The host resolves to an address that is never allowed as a destination.".to_owned()),
        None => Ok(()),
    }
}

/// `v1=` and the hex HMAC-SHA256 of `{timestamp}.{body}`: a receiver recomputes it with its secret and rejects an old timestamp.
pub(crate) fn sign(secret: &str, timestamp: &str, body: &str) -> String {
    let key = hmac::Key::new(hmac::HMAC_SHA256, secret.as_bytes());
    format!(
        "v1={}",
        hex::encode(hmac::sign(&key, format!("{timestamp}.{body}").as_bytes()).as_ref())
    )
}

#[derive(Debug, Serialize)]
pub(crate) struct EndpointsResponse {
    endpoints: Vec<OutboundEndpoint>,
    /// The events an endpoint may subscribe to.
    events: Vec<&'static str>,
    /// Whether the operator has named any host; without one nothing can be added or sent.
    available: bool,
}

#[derive(Debug, Serialize)]
pub(crate) struct EndpointCreated {
    endpoint: OutboundEndpoint,
    /// Shown once: it signs every delivery.
    secret: String,
}

#[derive(Debug, Deserialize)]
pub(crate) struct EndpointRequest {
    name: String,
    url: String,
    events: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct EndpointUpdate {
    name: Option<String>,
    events: Option<Vec<String>>,
    enabled: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct DeliveryQuery {
    limit: Option<i64>,
}

fn check_name(name: &str) -> Result<String, ApiError> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
        return Err(ApiError::bad_request(format!(
            "Name the endpoint in up to {MAX_NAME_CHARS} characters."
        )));
    }
    Ok(name.to_owned())
}

fn check_events(events: &[String]) -> Result<Vec<String>, ApiError> {
    let mut chosen = Vec::new();
    for event in events {
        if outbound_event(event).is_none() {
            return Err(ApiError::bad_request(format!(
                "{event} is not an event. Choose from: {}.",
                event_names().join(", ")
            )));
        }
        if !chosen.contains(event) {
            chosen.push(event.clone());
        }
    }
    if chosen.is_empty() {
        return Err(ApiError::bad_request("Choose at least one event."));
    }
    Ok(chosen)
}

fn event_names() -> Vec<&'static str> {
    OUTBOUND_EVENTS.iter().map(|event| event.name).collect()
}

fn map_error(error: anyhow::Error) -> ApiError {
    crate::map_storage_error(error)
}

async fn endpoint_of(state: &AppState, id: &str) -> Result<OutboundEndpoint, ApiError> {
    state.core.storage().outbound_endpoint(id).await.map_err(map_error)
}

pub(crate) async fn list_endpoints(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
) -> Result<Json<EndpointsResponse>, ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let endpoints = state
        .core
        .storage()
        .list_outbound_endpoints(&workspace_id)
        .await
        .map_err(map_error)?;
    Ok(Json(EndpointsResponse {
        endpoints,
        events: event_names(),
        available: state.outbound.policy.is_enabled(),
    }))
}

pub(crate) async fn create_endpoint(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(workspace_id): Path<String>,
    Json(request): Json<EndpointRequest>,
) -> Result<(StatusCode, Json<EndpointCreated>), ApiError> {
    require_workspace_admin(&state, &subject, &workspace_id).await?;
    let name = check_name(&request.name)?;
    let events = check_events(&request.events)?;
    let url = state.outbound.check_destination(&request.url)?;
    let (endpoint, secret) = state
        .core
        .storage()
        .create_outbound_endpoint(&workspace_id, &name, &url, &events, &subject.user_id)
        .await
        .map_err(map_error)?;
    record_workspace_activity(
        &state,
        &workspace_id,
        &subject.user_id,
        "outbound_endpoint_created",
        "outbound_endpoint",
        Some(&endpoint.id),
        format!("Approved {} to receive {} events.", endpoint.name, events.len()),
    )
    .await;
    Ok((StatusCode::CREATED, Json(EndpointCreated { endpoint, secret })))
}

pub(crate) async fn update_endpoint(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(endpoint_id): Path<String>,
    Json(request): Json<EndpointUpdate>,
) -> Result<Json<OutboundEndpoint>, ApiError> {
    let current = endpoint_of(&state, &endpoint_id).await?;
    require_workspace_admin(&state, &subject, &current.workspace_id).await?;
    let name = request.name.as_deref().map(check_name).transpose()?;
    let events = request.events.as_deref().map(check_events).transpose()?;
    let updated = state
        .core
        .storage()
        .update_outbound_endpoint(&endpoint_id, name.as_deref(), events.as_deref(), request.enabled)
        .await
        .map_err(map_error)?;
    if request.enabled.is_some() && request.enabled != Some(current.enabled) {
        record_workspace_activity(
            &state,
            &current.workspace_id,
            &subject.user_id,
            "outbound_endpoint_toggled",
            "outbound_endpoint",
            Some(&endpoint_id),
            format!(
                "Turned {} {}.",
                updated.name,
                if updated.enabled { "on" } else { "off" }
            ),
        )
        .await;
    }
    Ok(Json(updated))
}

pub(crate) async fn delete_endpoint(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(endpoint_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let current = endpoint_of(&state, &endpoint_id).await?;
    require_workspace_admin(&state, &subject, &current.workspace_id).await?;
    state
        .core
        .storage()
        .delete_outbound_endpoint(&endpoint_id)
        .await
        .map_err(map_error)?;
    record_workspace_activity(
        &state,
        &current.workspace_id,
        &subject.user_id,
        "outbound_endpoint_removed",
        "outbound_endpoint",
        Some(&endpoint_id),
        format!("Removed {}.", current.name),
    )
    .await;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
pub(crate) struct SecretResponse {
    secret: String,
}

pub(crate) async fn rotate_secret(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(endpoint_id): Path<String>,
) -> Result<Json<SecretResponse>, ApiError> {
    let current = endpoint_of(&state, &endpoint_id).await?;
    require_workspace_admin(&state, &subject, &current.workspace_id).await?;
    let secret = state
        .core
        .storage()
        .rotate_outbound_secret(&endpoint_id)
        .await
        .map_err(map_error)?;
    Ok(Json(SecretResponse { secret }))
}

pub(crate) async fn list_deliveries(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(endpoint_id): Path<String>,
    Query(query): Query<DeliveryQuery>,
) -> Result<Json<Vec<OutboundDelivery>>, ApiError> {
    let current = endpoint_of(&state, &endpoint_id).await?;
    require_workspace_admin(&state, &subject, &current.workspace_id).await?;
    state
        .core
        .storage()
        .list_outbound_deliveries(&endpoint_id, query.limit.unwrap_or(50))
        .await
        .map(Json)
        .map_err(map_error)
}

#[derive(Debug, Serialize)]
pub(crate) struct TestQueued {
    event_id: String,
}

/// Queues a `ping` for one endpoint so its owner can see a delivery arrive.
pub(crate) async fn test_endpoint(
    ManagingSubject(subject): ManagingSubject,
    State(state): State<AppState>,
    Path(endpoint_id): Path<String>,
) -> Result<(StatusCode, Json<TestQueued>), ApiError> {
    let current = endpoint_of(&state, &endpoint_id).await?;
    require_workspace_admin(&state, &subject, &current.workspace_id).await?;
    if !current.enabled {
        return Err(ApiError::conflict("Turn the endpoint on before sending it a test."));
    }
    let event_id = state
        .core
        .storage()
        .enqueue_outbound_ping(&endpoint_id)
        .await
        .map_err(map_error)?;
    state.outbound.wake.notify_one();
    Ok((StatusCode::ACCEPTED, Json(TestQueued { event_id })))
}

/// Queues an event for the workspace's endpoints. A failure is logged and never stops the work that caused it.
pub(crate) async fn emit(core: &RepoMemoCore, workspace_id: &str, event_type: &str, data: serde_json::Value) {
    if let Err(error) = core
        .storage()
        .enqueue_outbound_event(workspace_id, event_type, &data)
        .await
    {
        tracing::warn!(event = event_type, error = %error, "An outbound event could not be queued");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_that_names_a_forbidden_address_or_nothing_is_refused() {
        let public: std::net::SocketAddr = "93.184.216.34:443".parse().unwrap();
        let metadata: std::net::SocketAddr = "169.254.169.254:443".parse().unwrap();
        assert!(allowed_addresses(&[public]).is_ok());
        assert!(allowed_addresses(&[]).is_err());
        assert!(allowed_addresses(&[public, metadata]).is_err());
    }

    /// The connection goes to the pinned address even though the name would never resolve there: a second answer from the
    /// resolver is never asked for.
    #[tokio::test]
    async fn a_pinned_client_connects_only_to_the_checked_addresses() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0u8; 1024];
            let read = socket.read(&mut request).await.unwrap();
            socket
                .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                .await
                .unwrap();
            String::from_utf8_lossy(&request[..read]).into_owned()
        });
        let clients = PinnedClients::default();
        let client = clients.client("test", "pinned.invalid", &[address]).unwrap();
        let reply = client
            .get(format!("http://pinned.invalid:{}/hook", address.port()))
            .send()
            .await
            .unwrap();
        assert_eq!(reply.status().as_u16(), 200);
        assert!(server.await.unwrap().starts_with("GET /hook "));
    }

    #[test]
    fn a_signature_covers_the_time_and_the_body() {
        let a = sign("whsec_x", "1700000000", "{\"a\":1}");
        assert!(a.starts_with("v1="));
        assert_eq!(a, sign("whsec_x", "1700000000", "{\"a\":1}"));
        assert_ne!(a, sign("whsec_x", "1700000001", "{\"a\":1}"));
        assert_ne!(a, sign("whsec_x", "1700000000", "{\"a\":2}"));
        assert_ne!(a, sign("whsec_y", "1700000000", "{\"a\":1}"));
    }

    #[test]
    fn a_destination_that_resolves_to_a_forbidden_address_is_refused() {
        use std::net::IpAddr;
        let ok: Vec<IpAddr> = vec!["93.184.216.34".parse().unwrap(), "127.0.0.1".parse().unwrap()];
        assert_eq!(first_forbidden(&ok), None);
        for bad in [
            "169.254.169.254",
            "100.100.100.200",
            "fe80::1",
            "fd00:ec2::254",
            "::ffff:169.254.169.254",
            "0.0.0.0",
        ] {
            let mixed: Vec<IpAddr> = vec!["93.184.216.34".parse().unwrap(), bad.parse().unwrap()];
            assert!(first_forbidden(&mixed).is_some(), "{bad}");
        }
    }

    #[test]
    fn events_are_checked_and_deduplicated() {
        assert!(check_events(&[]).is_err());
        assert!(check_events(&["nope".to_owned()]).is_err());
        let chosen = check_events(&["ping".to_owned(), "ping".to_owned()]).unwrap();
        assert_eq!(chosen, vec!["ping".to_owned()]);
    }
}
