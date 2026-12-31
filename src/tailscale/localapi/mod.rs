pub mod client;
pub mod endpoints;
pub mod models;

pub use client::tailscaled_socket_path;
pub use endpoints::{
    edit_prefs, get_local_node_info, get_node_status, get_prefs, last_tailnet_names, node_info,
    start, tailnet_names, whois,
};
pub use models::{LocalApiStatus, LocalNodeInfo, MaskedPrefs, Options, Prefs, WhoIs};
