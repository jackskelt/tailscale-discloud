use std::net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket};
use std::time::Duration;

use tokio::net::{lookup_host, TcpListener};

pub const PANEL_PORT: u16 = 3000;

/// Address for the panel and tunnel listeners, overridable with `BIND_ADDRESS`.
pub fn bind_address() -> IpAddr {
    // Tailscale userspace mode delivers tailnet traffic on loopback, so this also hides us from the VLAN
    let loopback = IpAddr::V4(Ipv4Addr::LOCALHOST);
    match std::env::var("BIND_ADDRESS") {
        Ok(value) if !value.trim().is_empty() => value.trim().parse().unwrap_or_else(|_| {
            tracing::warn!(value = %value, "Invalid BIND_ADDRESS, using {loopback}");
            loopback
        }),
        _ => loopback,
    }
}

/// Whether `address` belongs to one of this machine's interfaces, since only those can be bound.
pub fn is_local_address(address: SocketAddr) -> bool {
    let mut probe = SocketAddr::new(address.ip().to_canonical(), 0);
    if let (SocketAddr::V6(probe), SocketAddr::V6(address)) = (&mut probe, address) {
        probe.set_scope_id(address.scope_id());
    }
    UdpSocket::bind(probe).is_ok()
}

/// Whether any address of `host` belongs to this machine. A name that does not resolve does not.
pub async fn resolves_to_this_machine(host: &str) -> bool {
    let host = host.trim_start_matches('[').trim_end_matches(']');
    let lookup = tokio::time::timeout(Duration::from_secs(3), lookup_host((host, 0)));
    match lookup.await {
        Ok(Ok(mut addresses)) => addresses.any(is_local_address),
        _ => false,
    }
}

/// Check whether a given TCP port is available by attempting to bind to it.
pub async fn is_port_available(port: u16) -> bool {
    let is_avail = TcpListener::bind((bind_address(), port)).await.is_ok();
    tracing::trace!(
        port = port,
        available = is_avail,
        "Port availability check result"
    );
    is_avail
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn recognizes_every_spelling_of_this_machine() {
        for host in [
            "localhost",
            "127.0.0.1",
            "127.1",
            "127.0.0.53",
            "0.0.0.0",
            "::ffff:127.0.0.1",
            "[::ffff:127.0.0.1]",
        ] {
            assert!(resolves_to_this_machine(host).await, "{host}");
        }
        for host in ["192.0.2.1", "2001:db8::1", "missing.invalid"] {
            assert!(!resolves_to_this_machine(host).await, "{host}");
        }
    }

    #[test]
    fn recognizes_the_addresses_of_other_interfaces() {
        // Connecting a UDP socket sends nothing, it only picks the outgoing interface
        let socket = UdpSocket::bind("0.0.0.0:0").unwrap();
        if socket.connect("192.0.2.1:9").is_ok() {
            assert!(is_local_address(socket.local_addr().unwrap()));
        }
    }
}
