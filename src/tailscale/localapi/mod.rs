pub mod client;
pub mod endpoints;
pub mod models;

pub use client::tailscaled_socket_path;
pub use endpoints::{
    edit_prefs, get_local_node_info, get_local_status, get_node_status, get_prefs, node_info, start,
};
pub use models::{LocalApiStatus, LocalNodeInfo, LocalStatus, MaskedPrefs, Options, Prefs};
