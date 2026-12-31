//! Removes sensitive data from text that will be posted in a public issue. When in doubt, it redacts.

use std::net::Ipv6Addr;
use std::sync::LazyLock;

use regex::{Captures, Regex};

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("valid redaction pattern")
}

static URL: LazyLock<Regex> = LazyLock::new(|| regex(r#"(?i)\b[a-z][a-z0-9+.-]*://[^\s"'<>]+"#));
static TAILSCALE_KEY: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?i)tskey-[\w-]+|\b(?:nodekey|mkey|discokey|privkey|nlpub|nlpriv):[\w+/=]+")
});
static SHORT_KEY: LazyLock<Regex> =
    LazyLock::new(|| regex(r"\[[A-Za-z0-9+/]{5}\]|\bd:[0-9a-f]{16}\b"));
static EMAIL: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"[^\s@"'<>()\[\]{},;:=]+@[^\s"'<>()\[\]{},;:]+"#));
static TAG: LazyLock<Regex> = LazyLock::new(|| regex(r"\btag:[\w-]+"));
// From the first opening quote to the last quote, since quoted values are names and may contain quotes
static QUOTED: LazyLock<Regex> =
    LazyLock::new(|| regex(r#"(?s)(^|[\s=(\[{:])(?:["'`].*["'`]|["'`].*)"#));
static TS_NET: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)[\w.-]*\.ts\.net\b\.?"));
static COLONS: LazyLock<Regex> = LazyLock::new(|| regex(r"\w*(?::[\w.]*){2,}(?:%\w+)?"));
static TAILSCALE_IPV6: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)fd7a:115c[0-9a-f:]*"));
static MAC: LazyLock<Regex> = LazyLock::new(|| regex(r"(?i)\b(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}\b"));
// Single label host names are only recognizable by what comes before them
static HOST_REF: LazyLock<Regex> = LazyLock::new(|| {
    regex(r"(?i)\b(lookup |dial (?:(?:tcp|udp)[46]? )?|host(?:name)?[=:] ?)[\w-][\w.-]*")
});
// Split DNS and search domains can be single words, so the whole dump goes
static DNS_CONFIG: LazyLock<Regex> =
    LazyLock::new(|| regex(r"(\b(?:Routes|\w*Domains):[\[{])[^\n]*"));
static IPV4: LazyLock<Regex> = LazyLock::new(|| regex(r"(?:\d{1,3}\.){3}\d{1,3}"));
static DOTTED: LazyLock<Regex> = LazyLock::new(|| regex(r"[\w-]+(?:\.[\w-]+)+(?:(?::\d+)?/\S*)?"));
static OPAQUE: LazyLock<Regex> = LazyLock::new(|| regex(r"[\w+.-]{12,}={0,2}"));

/// Endings of dotted words that are file names rather than domains.
const FILE_EXTENSIONS: [&str; 7] = ["go", "json", "log", "rs", "sock", "state", "tmp"];

/// Known values per regex, in bytes. A single one with all of them could exceed the size limit of a regex.
const KNOWN_CHUNK: usize = 16 * 1024;

/// Redacts text, also removing every occurrence of the private values it was created with.
pub struct Redactor {
    /// Known values with separators and an address in them, which the patterns would redact only in part.
    phrases: Vec<Regex>,
    known: Vec<Regex>,
}

/// Regexes matching any of the `values`, the longest ones first so that a value containing another one is removed whole.
fn any_of(mut values: Vec<&str>) -> Vec<Regex> {
    values.sort_by_key(|value| std::cmp::Reverse(value.len()));
    values.dedup();

    let mut patterns: Vec<String> = Vec::new();
    for value in values {
        let value = regex::escape(value);
        match patterns.last_mut() {
            Some(pattern) if pattern.len() + value.len() < KNOWN_CHUNK => {
                pattern.push('|');
                pattern.push_str(&value);
            }
            _ => patterns.push(format!("(?i){value}")),
        }
    }
    patterns.iter().map(|pattern| regex(pattern)).collect()
}

/// Splits values longer than any regex should be, which only older versions could save.
fn pieces(value: &str) -> impl Iterator<Item = &str> {
    let mut rest = value;
    std::iter::from_fn(move || {
        let piece;
        (piece, rest) = rest.split_at(rest.floor_char_boundary(1024));
        (!piece.is_empty()).then_some(piece)
    })
}

/// Whether `value` is an address among other words, such as "Alice (alice@example.com)".
fn is_phrase(value: &str) -> bool {
    value.contains(['.', '@', ':'])
        && value.contains(|c: char| !c.is_alphanumeric() && !"._-+@:/".contains(c))
}

fn replace_known(patterns: &[Regex], mut text: String) -> String {
    let word = |c: char| c.is_alphanumeric();
    for pattern in patterns {
        text = pattern
            .replace_all(&text, |found: &Captures| {
                let range = found.get_match().range();
                // Short names such as "db" must not eat parts of other words
                let inside_word = found[0].len() < 8
                    && (text[..range.start].ends_with(word) || text[range.end..].starts_with(word));
                if inside_word {
                    found[0].to_string()
                } else {
                    "<redacted>".to_string()
                }
            })
            .into_owned();
    }
    text
}

impl Redactor {
    pub fn new(known: &[String]) -> Self {
        let known: Vec<&str> = known
            .iter()
            .map(|v| v.trim())
            .filter(|v| v.len() > 1)
            .flat_map(pieces)
            .collect();
        Self {
            phrases: any_of(known.iter().copied().filter(|v| is_phrase(v)).collect()),
            known: any_of(known),
        }
    }

    pub fn redact(&self, text: &str) -> String {
        let mut text = replace_known(&self.phrases, text.to_string());
        // Whole tokens go before the other known values, so that a short name cannot split them
        for (pattern, replacement) in [
            (&URL, "<url>"),
            (&TAILSCALE_KEY, "<key>"),
            (&SHORT_KEY, "<key>"),
            (&EMAIL, "<email>"),
            (&TS_NET, "<tailnet-name>"),
            (&TAILSCALE_IPV6, "<ip>"),
            (&MAC, "<mac>"),
        ] {
            text = pattern.replace_all(&text, replacement).into_owned();
        }
        text = COLONS
            .replace_all(&text, |found: &Captures| redact_ipv6(&found[0]))
            .into_owned();
        text = IPV4.replace_all(&text, "<ip>").into_owned();
        text = DOTTED
            .replace_all(&text, |found: &Captures| {
                let word = &found[0];
                let host = word.split(['/', ':']).next().unwrap_or_default();
                let ending = host.rsplit('.').next().unwrap_or_default();
                // i18n keys look like domains and are needed to understand the report
                let is_domain = ending.len() > 1
                    && ending.chars().all(char::is_alphabetic)
                    && !FILE_EXTENSIONS.contains(&ending)
                    && !host.starts_with("api.error.")
                    && !host.starts_with("api.warning.");
                if is_domain {
                    "<host>".to_string()
                } else {
                    word.to_string()
                }
            })
            .into_owned();
        text = DNS_CONFIG.replace_all(&text, "${1}<redacted>").into_owned();
        text = HOST_REF.replace_all(&text, "${1}<host>").into_owned();
        text = replace_known(&self.known, text);

        text = TAG.replace_all(&text, "tag:<redacted>").into_owned();
        text = QUOTED.replace_all(&text, "${1}<quoted>").into_owned();
        OPAQUE
            .replace_all(&text, |found: &Captures| {
                let word = &found[0];
                let mixed = word.contains(|c: char| c.is_ascii_digit())
                    && word.contains(|c: char| c.is_ascii_alphabetic());
                let hex = word.chars().all(|c| c.is_ascii_hexdigit());
                if mixed && (hex || word.len() >= 20) || word.len() >= 32 {
                    "<secret>".to_string()
                } else {
                    word.to_string()
                }
            })
            .into_owned()
    }
}

// The address may be glued to a label, as in "addr:fe80::1", so every suffix is tried
fn redact_ipv6(word: &str) -> String {
    let starts = std::iter::once(0).chain(word.match_indices(':').map(|(i, _)| i + 1));
    for start in starts {
        let rest = &word[start..];
        let mut address = rest
            .split('%')
            .next()
            .unwrap_or_default()
            .trim_end_matches('.');
        if address.ends_with(':') && !address.ends_with("::") {
            address = &address[..address.len() - 1];
        }
        if address.len() > 2 && address.parse::<Ipv6Addr>().is_ok() {
            return format!("{}<ip>{}", &word[..start], &rest[address.len()..]);
        }
    }
    word.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each input must lose every listed secret.
    #[test]
    fn removes_sensitive_data() {
        let cases: &[(&str, &[&str])] = &[
            (
                "key tskey-auth-kAbC123CNTRL-9xYz rejected",
                &["kAbC123", "9xYz"],
            ),
            (
                "visit https://login.tailscale.com/a/1a2b3c4d5e now",
                &["1a2b3c", "login."],
            ),
            (
                "visit login.tailscale.com/a/1a2b3c now",
                &["1a2b3c", "tailscale.com"],
            ),
            (
                "AuthURL is login.example.org:443/a/zzz",
                &["zzz", "example"],
            ),
            (
                "mysql://root:hunter2@db.internal:3306/app",
                &["hunter2", "internal"],
            ),
            (
                "token abcDEF123456ghiJKL789mnoPQR refused",
                &["abcDEF", "mnoPQR"],
            ),
            ("jwt eyJhbGciOi.eyJpZCI6IjEy.SflKxwRJSM", &["eyJ", "SflK"]),
            ("active login: john.doe+x@example.com", &["john", "example"]),
            ("active login: johndoe@github", &["johndoe"]),
            ("dial 100.101.102.103:5432 failed", &["100.101"]),
            ("dial tcp4:192.168.77.10 failed", &["192.168"]),
            (
                "ip fd7a:115c:a1e0::1 and [fd7a:115c:a1e0:ab12:4843:cd96:6258:b240]:41641",
                &["fd7a", "6258"],
            ),
            (
                "addr:fe80::1ff:fe23:4567%eth0, 2001:db8::8a2e:370:7334.",
                &["fe80", "4567", "2001", "7334"],
            ),
            ("v6=2001:db8:7c3a:91f5:1:2:3:4 ok", &["7c3a", "91f5"]),
            (
                "node box.tail1234.ts.net. is up in Tail-Scale.TS.NET",
                &["box", "tail1234", "Tail-Scale"],
            ),
            ("GET api.acme.dev failed", &["acme"]),
            (
                "connect postgres.prod.example.com refused",
                &["postgres", "example"],
            ),
            (
                "peer nodekey:0123abcd [AbC+1] d:0123456789abcdef",
                &["0123", "AbC+1"],
            ),
            ("advertising tag:client-acme", &["acme"]),
            (
                "Created tunnel 'Acme's database' id=5",
                &["Acme", "database"],
            ),
            (
                "tcp tunnel failed for 'acme\nprod': boom",
                &["acme", "prod"],
            ),
            ("Updated tunnel 'acme", &["acme"]),
            (r#"payload=Some("acme-db")"#, &["acme"]),
            (
                "id 3f2b8c1e-9a7d-4e21-b0c3-1f2e3d4c5b6a",
                &["3f2b8c1e", "1f2e3d"],
            ),
        ];
        for (input, secrets) in cases {
            let output = Redactor::new(&[]).redact(input);
            for secret in *secrets {
                assert!(!output.contains(secret), "{input:?} became {output:?}");
            }
        }
    }

    /// Lines in the shapes tailscaled and this app log, with the names that are known at report time.
    #[test]
    fn removes_sensitive_data_from_realistic_lines() {
        let known = ["login", "doe", "srv", "com", "acme-cache"].map(String::from);
        let cases: &[(&str, &[&str])] = &[
            // Short known names must not split a URL, an address or a domain
            (
                "control: AuthURL is https://login.tailscale.com/a/1f2e3d4c5b",
                &["1f2e3d"],
            ),
            ("active login: john.doe@example.com", &["john", "example"]),
            ("GET srv.acme-corp.net failed", &["acme"]),
            ("dns: resolving web.acme.com.br failed", &["acme", "web."]),
            // Names that are no longer configured, so nobody can list them
            (
                "dial tcp: lookup old-database on 127.0.0.11:53: no such host",
                &["old-database"],
            ),
            (
                "netstack: could not connect: dial tcp redis-old:6379: connection refused",
                &["redis-old"],
            ),
            ("Start: Hostinfo{Hostname:joao-pc OS:linux}", &["joao"]),
            ("peerapi: hostname=maria-laptop", &["maria"]),
            (
                "Deleted tunnel 'Cliente Acme' id=3f2b8c1e-9a7d-4e21-b0c3-1f2e3d4c5b6a",
                &["Cliente", "Acme"],
            ),
            (
                "arp: 192.168.77.9 is at 00:00:5e:00:53:af",
                &["192.168", "53:af"],
            ),
            (
                "dns: OScfg: {SearchDomains:[intra.] MatchDomains:[lab. corp.]}",
                &["intra", "lab.", "corp"],
            ),
            (
                "dns: Resolvercfg: {Routes:{lab.:[10.0.0.1]} Hosts:0}",
                &["lab."],
            ),
            ("retrying id=a1b2c3d4e5f6", &["a1b2c3"]),
            (
                "netmap: self: [AbC12] auth=machine-authorized u=alice@github [100.64.0.1/32]",
                &["AbC12", "alice", "100.64"],
            ),
            (
                "dns: Set: {Routes:{tail1234.ts.net.:[] corp.example.:[10.0.0.1]} Hosts:3}",
                &["tail1234", "10.0.0"],
            ),
        ];
        for (input, secrets) in cases {
            let output = Redactor::new(&known).redact(input);
            for secret in *secrets {
                assert!(!output.contains(secret), "{input:?} became {output:?}");
            }
        }
    }

    #[test]
    fn removes_known_values() {
        let known = ["db", "Postgres Prod", "internal-host", "s3cr3t"].map(String::from);
        assert_eq!(
            Redactor::new(&known).redact("DB postgres prod at myinternal-host1 debug s3cr3t"),
            "<redacted> <redacted> at my<redacted>1 debug <redacted>"
        );
    }

    #[test]
    fn removes_known_values_that_contain_an_address() {
        let known = [
            "Alice Doe (alice@example.com)",
            "Billing 192.0.2.5",
            "srv",
            "box.tail1234.ts.net",
        ]
        .map(String::from);
        let redactor = Redactor::new(&known);
        for (text, expected) in [
            (
                "owner Alice Doe (alice@example.com) is idle",
                "owner <redacted> is idle",
            ),
            ("billing 192.0.2.5 is down", "<redacted> is down"),
            ("GET https://box.tail1234.ts.net/a/1f2e", "GET <url>"),
            ("GET srv.example.com failed", "GET <host> failed"),
        ] {
            assert_eq!(redactor.redact(text), expected);
        }
    }

    #[test]
    fn handles_huge_names_and_tailnets() {
        let mut known: Vec<String> = (0..5000)
            .map(|i| format!("device-number-{i}.tail1234.ts.net"))
            .collect();
        known.push("é".repeat(200_000));
        known.push("Zoë".to_string());
        let redactor = Redactor::new(&known);
        assert_eq!(redactor.redact("ZOË is idle"), "<redacted> is idle");
        assert!(!redactor.redact(&"é".repeat(3000)).contains('é'));
    }

    #[test]
    fn keeps_what_helps_to_debug() {
        for text in [
            "2026-12-31T10:20:30.123456Z WARN api.error.node_unavailable",
            "[localapi] Request failed for /localapi/v0/status: client error (Connect)",
            "Invalid file /home/discloud/tunnels.json line=3 local_port=5432",
            "magicsock: derp-12 can't connect, won't retry; version 1.82.5",
            "tailscale_tunnel_manager::tunnels::service restored=2 failed=0",
            "key expires 2027-06-01T00:00:00Z",
            "api.error.unknown api.warning.port_closed",
        ] {
            assert_eq!(Redactor::new(&[]).redact(text), text);
        }
    }
}
