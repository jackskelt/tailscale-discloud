use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize)]
pub struct LocalNodeInfo {
    /// MagicDNS short hostname (without suffix).
    pub magicdns_hostname: String,
    /// MagicDNS fully-qualified DNS name.
    pub dns_name: String,
    /// Primary IPv4 address for the node (if any).
    pub ipv4: String,
    /// Primary IPv6 address for the node (if any).
    pub ipv6: String,
}

#[derive(Debug, Deserialize)]
pub struct LocalApiStatus {
    #[serde(rename = "BackendState")]
    pub backend_state: String,
    #[serde(rename = "Health")]
    pub health: Option<Vec<String>>,
    #[serde(rename = "Self")]
    pub self_node: LocalApiSelf,
    #[serde(rename = "MagicDNSSuffix")]
    pub magicdns_suffix: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LocalApiSelf {
    #[serde(rename = "DNSName")]
    pub dns_name: Option<String>,
    /// `null` while the node is logged out.
    #[serde(rename = "TailscaleIPs")]
    pub tailscale_ips: Option<Vec<String>>,
    /// Omitted when key expiry is disabled.
    #[serde(rename = "KeyExpiry")]
    pub key_expiry: Option<String>,
    #[serde(rename = "ExitNodeOption", default)]
    pub exit_node_option: bool,
}

#[derive(Debug, Deserialize, Clone)]
pub struct LocalStatus {
    #[serde(rename = "BackendState")]
    pub backend_state: String,
    #[serde(rename = "AuthURL")]
    pub auth_url: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Options {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frontend_log_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub update_prefs: Option<Prefs>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Default)]
#[serde(rename_all = "PascalCase")]
pub struct Prefs {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hostname: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub route_all: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub corp_dns: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub want_running: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advertise_routes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub advertise_tags: Option<Vec<String>>,

    #[serde(flatten)]
    pub extra: std::collections::HashMap<String, serde_json::Value>,
}

/// Partial prefs update, mirroring `ipn.MaskedPrefs`: only fields flagged `*Set` are applied.
#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct MaskedPrefs {
    pub advertise_routes: Vec<String>,
    pub advertise_routes_set: bool,
}
