//! The providers RepoMemo knows by name (V0.13.1). They are data, in `providers.json`, that the web client reads too: a provider that
//! speaks the OpenAI-compatible API is added there and nowhere else.

use std::sync::LazyLock;

use serde::Deserialize;

/// A provider of the list. The file has more fields than these; the rest is for the page.
#[derive(Debug, Deserialize)]
pub struct ListedProvider {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub base_url: String,
    /// `local` or `cloud`.
    pub place: String,
}

static PROVIDERS: LazyLock<Vec<ListedProvider>> = LazyLock::new(|| {
    // The file is part of the program and a test reads it, so it cannot be wrong where this runs.
    serde_json::from_str(include_str!("../providers.json")).unwrap_or_default()
});

/// The hosts AI providers may be reached at when the operator lists none: this machine's Ollama (its own port only, so no other
/// service on this machine can be reached through a provider address), and the listed cloud providers on the HTTPS port. A connection
/// to any of the cloud ones still needs an administrator's confirmation before it can be on.
static DEFAULT_HOSTS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let local = ["127.0.0.1:11434", "localhost:11434", "[::1]:11434"].map(str::to_owned);
    let cloud = PROVIDERS.iter().filter(|provider| provider.kind != "ollama");
    let cloud = cloud.filter_map(|provider| host_and_path(&provider.base_url));
    local
        .into_iter()
        .chain(cloud.map(|(host, _)| format!("{host}:443")))
        .collect()
});

pub fn default_allowed_hosts() -> &'static [String] {
    &DEFAULT_HOSTS
}

/// `https://api.example.com/v1` as its host and its path.
fn host_and_path(base_url: &str) -> Option<(&str, &str)> {
    let rest = base_url.strip_prefix("https://")?;
    Some(rest.find('/').map_or((rest, ""), |slash| rest.split_at(slash)))
}

/// The hosts of the listed providers that are reached as OpenAI-compatible, each with the one path it answers at.
pub(crate) fn listed_hosts() -> impl Iterator<Item = (&'static str, &'static str)> {
    PROVIDERS
        .iter()
        .filter(|provider| provider.kind == "openai_compatible")
        .filter_map(|provider| host_and_path(&provider.base_url))
}

/// The path a listed host answers at; `None` for a host that is not on the list.
pub(crate) fn listed_path(host: &str) -> Option<&'static str> {
    listed_hosts().find_map(|(listed, path)| (listed == host).then_some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_said_of_terms_has_a_link_and_a_day() {
        let read: Vec<serde_json::Value> = serde_json::from_str(include_str!("../providers.json")).unwrap();
        let told = read.iter().filter_map(|provider| provider.get("terms"));
        for terms in told {
            assert!(terms["url"].as_str().unwrap().starts_with("https://"), "{terms}");
            assert_eq!(terms["read"].as_str().unwrap().len(), 10, "{terms}");
            assert!(terms["says"].as_str().unwrap().len() <= 120, "{terms}");
        }
    }

    #[test]
    fn the_list_reads_and_every_cloud_provider_has_an_https_host() {
        let read: Vec<ListedProvider> = serde_json::from_str(include_str!("../providers.json")).unwrap();
        assert!(read.len() >= 23);
        for provider in read.iter().filter(|provider| provider.place == "cloud") {
            assert!(host_and_path(&provider.base_url).is_some(), "{}", provider.id);
        }
        assert_eq!(listed_path("api.groq.com"), Some("/openai/v1"));
        assert_eq!(listed_path("api.deepseek.com"), Some(""));
        assert_eq!(listed_path("api.z.ai"), Some("/api/paas/v4"));
        // Two regions of one provider are two entries, since a key works in one of them.
        assert_eq!(
            listed_path("dashscope.aliyuncs.com"),
            listed_path("dashscope-intl.aliyuncs.com")
        );
        assert_eq!(listed_path("openrouter.ai"), None, "it has its own kind");
        assert!(default_allowed_hosts().iter().any(|host| host == "openrouter.ai:443"));
        assert!(!default_allowed_hosts().iter().any(|host| host == "127.0.0.1:443"));
        assert!(
            !default_allowed_hosts().iter().any(|host| host.ends_with(":1234")),
            "a server of one's own is added by the operator"
        );
    }
}
