use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::time::{Duration, Instant};

use ipnet::Ipv4Net;
use serde::{Deserialize, Serialize};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use url::Url;

use crate::error::{Result, TetherError};

/// Official / community EasyTier public node API endpoints.
pub const DEFAULT_PEER_API_SOURCES: &[&str] = &[
    "https://uptime.easytier.cn/api/nodes?page=1&per_page=50&is_active=true",
    "https://easytier.gd.nkbpal.cn/api/nodes?page=1&per_page=50&is_active=true",
];

/// Curated fallback seed peers (probed before selection; dead/NXDOMAIN ones are automatically filtered out).
pub const CURATED_SEED_PEERS: &[&str] = &[
    "tcp://easytier.weiai.org.cn:11010",
    "tcp://183.230.36.171:11010",
    "tcp://et.ie12ty.org:11010",
    "tcp://easytier.public.kkrainbow.top:11010",
    "tcp://public.easytier.cn:11010",
    "tcp://public2.easytier.cn:11010",
    "tcp://public.easytier.top:11010",
    "tcp://et.shiper.top:11010",
];

const DOH_ENDPOINTS: &[&str] = &[
    "https://dns.alidns.com/resolve",
    "https://cloudflare-dns.com/dns-query",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerProbeResult {
    pub uri: String,
    pub resolved_ip: Option<String>,
    pub fake_ip_bypassed: bool,
    pub reachable: bool,
    pub rtt_ms: Option<f64>,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PeerSelection {
    /// Deterministic rendezvous peers selected via `blake3(network_name, peer_uri)`.
    pub primary: Vec<String>,
    /// Local lowest-RTT backup peers.
    pub backups: Vec<String>,
    /// Combined ordered peer list written to EasyTier config.
    pub combined: Vec<String>,
    /// Full probe results for diagnostics & CLI display.
    pub probed: Vec<PeerProbeResult>,
}

/// Checks if an IPv4 address falls in the RFC 2544 `198.18.0.0/15` Fake-IP range
/// commonly used by Clash / FlClash / Mihomo TUN.
pub fn is_fake_ip(ip: IpAddr) -> bool {
    let fake_net: Ipv4Net = "198.18.0.0/15".parse().expect("valid const cidr");
    match ip {
        IpAddr::V4(v4) => fake_net.contains(&v4),
        IpAddr::V6(_) => false,
    }
}

/// Fetches candidate public EasyTier peer URIs from community APIs + curated seed fallback.
pub async fn fetch_candidate_peers() -> Vec<String> {
    let mut candidates: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();

    let mut sources: Vec<String> = DEFAULT_PEER_API_SOURCES
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    if let Ok(extra) = std::env::var("TETHERDESK_PEER_SOURCES") {
        for s in extra.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            sources.insert(0, s.to_string());
        }
    }

    if let Ok(client) = reqwest::Client::builder()
        .timeout(Duration::from_secs(4))
        .user_agent("TetherDesk/0.1")
        .build()
    {
        for url in &sources {
            if let Ok(resp) = client.get(url).send().await {
                if resp.status().is_success() {
                    if let Ok(body) = resp.text().await {
                        for uri in extract_peer_uris_from_json(&body) {
                            let norm = normalize_peer_uri(&uri);
                            if seen.insert(norm.clone()) {
                                candidates.push(norm);
                            }
                        }
                    }
                }
            }
        }
    }

    for seed in CURATED_SEED_PEERS {
        let norm = normalize_peer_uri(seed);
        if seen.insert(norm.clone()) {
            candidates.push(norm);
        }
    }

    candidates
}

/// Flexibly extracts `tcp://` / `udp://` / `ws://` / `wss://` peer URIs from community uptime JSON.
pub fn extract_peer_uris_from_json(raw: &str) -> Vec<String> {
    let Ok(val) = serde_json::from_str::<serde_json::Value>(raw) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    collect_uris_recursive(&val, &mut out);
    out
}

fn collect_uris_recursive(val: &serde_json::Value, out: &mut Vec<String>) {
    match val {
        serde_json::Value::String(s) => {
            let trimmed = s.trim();
            let is_supported_scheme = trimmed.starts_with("tcp://")
                || trimmed.starts_with("udp://")
                || trimmed.starts_with("ws://")
                || trimmed.starts_with("wss://");
            if is_supported_scheme && Url::parse(trimmed).is_ok() {
                out.push(trimmed.to_string());
            }
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                collect_uris_recursive(item, out);
            }
        }
        serde_json::Value::Object(map) => {
            // Skip explicitly inactive / offline nodes if marked
            if let Some(active) = map.get("is_active").and_then(|v| v.as_bool()) {
                if !active {
                    return;
                }
            }
            if let (Some(proto), Some(host), Some(port)) = (
                map.get("protocol").and_then(|v| v.as_str()),
                map.get("host")
                    .or_else(|| map.get("address"))
                    .and_then(|v| v.as_str()),
                map.get("port").and_then(|v| v.as_u64()),
            ) {
                let p = proto.to_ascii_lowercase();
                if matches!(p.as_str(), "tcp" | "udp" | "ws" | "wss") && !host.contains("://") {
                    out.push(format!("{p}://{host}:{port}"));
                }
            }
            for v in map.values() {
                collect_uris_recursive(v, out);
            }
        }
        _ => {}
    }
}

pub fn normalize_peer_uri(uri: &str) -> String {
    uri.trim().trim_end_matches('/').to_string()
}

/// Resolves a hostname to a real IPv4 address using DNS-over-HTTPS (bypassing Clash/FlClash Fake-IP).
pub async fn resolve_real_ipv4_doh(host: &str) -> Option<Ipv4Addr> {
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return Some(ip);
    }

    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(3))
        .user_agent("TetherDesk/0.1")
        .build()
        .ok()?;

    for endpoint in DOH_ENDPOINTS {
        let resp = client
            .get(*endpoint)
            .header("Accept", "application/dns-json")
            .query(&[("name", host), ("type", "A")])
            .send()
            .await;

        let Ok(resp) = resp else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(json) = resp.json::<serde_json::Value>().await else {
            continue;
        };

        // Status 3 == NXDOMAIN; no need to keep trying if authoritative NXDOMAIN.
        if json.get("Status").and_then(|v| v.as_u64()) == Some(3) {
            return None;
        }
        if let Some(answers) = json.get("Answer").and_then(|v| v.as_array()) {
            for ans in answers {
                // DNS type 1 == A record
                if ans.get("type").and_then(|v| v.as_u64()) == Some(1) {
                    if let Some(data) = ans.get("data").and_then(|v| v.as_str()) {
                        if let Ok(ip) = data.parse::<Ipv4Addr>() {
                            if !is_fake_ip(IpAddr::V4(ip)) {
                                return Some(ip);
                            }
                        }
                    }
                }
            }
        }
    }
    None
}

/// Probes a single EasyTier peer URI while actively bypassing Clash/FlClash Fake-IP traps.
pub async fn probe_peer(uri: &str, timeout: Duration) -> PeerProbeResult {
    let norm = normalize_peer_uri(uri);
    let Ok(parsed) = Url::parse(&norm) else {
        return PeerProbeResult {
            uri: norm,
            resolved_ip: None,
            fake_ip_bypassed: false,
            reachable: false,
            rtt_ms: None,
            reason: "invalid URI".into(),
        };
    };

    let Some(host) = parsed.host_str() else {
        return PeerProbeResult {
            uri: norm,
            resolved_ip: None,
            fake_ip_bypassed: false,
            reachable: false,
            rtt_ms: None,
            reason: "missing host".into(),
        };
    };
    let port = parsed.port().unwrap_or(11010);

    // 1. Check local DNS resolution first to detect Fake-IP interception
    let mut fake_ip_bypassed = false;
    let target_ip: Option<Ipv4Addr> = if let Ok(ip) = host.parse::<Ipv4Addr>() {
        if is_fake_ip(IpAddr::V4(ip)) {
            return PeerProbeResult {
                uri: norm,
                resolved_ip: Some(ip.to_string()),
                fake_ip_bypassed: false,
                reachable: false,
                rtt_ms: None,
                reason: "literal Fake-IP rejected".into(),
            };
        }
        Some(ip)
    } else {
        let local_addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, port))
            .await
            .map(|iter| iter.collect())
            .unwrap_or_default();

        let local_v4 = local_addrs.iter().find_map(|a| match a.ip() {
            IpAddr::V4(v4) => Some(v4),
            IpAddr::V6(_) => None,
        });

        match local_v4 {
            Some(ip) if !is_fake_ip(IpAddr::V4(ip)) => Some(ip),
            _ => {
                // Local DNS returned Fake-IP (198.18.0.0/15) or failed — resolve real IP via DoH!
                fake_ip_bypassed = true;
                resolve_real_ipv4_doh(host).await
            }
        }
    };

    let Some(real_ip) = target_ip else {
        return PeerProbeResult {
            uri: norm,
            resolved_ip: None,
            fake_ip_bypassed,
            reachable: false,
            rtt_ms: None,
            reason: if fake_ip_bypassed {
                "NXDOMAIN / offline (Fake-IP trap bypassed)".into()
            } else {
                "DNS resolution failed".into()
            },
        };
    };

    // 2. Real TCP connect + 32-byte protocol handshake probe directly to the real IPv4.
    // Under Clash/FlClash TUN, `TcpStream::connect()` returns a synthetic local SYN-ACK in ~0.2ms
    // even for dead/blackholed IPs. Sending a 32-byte frame forces a live EasyTier TCP listener
    // to parse the header and reply/FIN in the TRUE end-to-end RTT, whereas dead hosts time out.
    let addr = SocketAddr::new(IpAddr::V4(real_ip), port);
    let started = Instant::now();
    match tokio::time::timeout(timeout, TcpStream::connect(addr)).await {
        Ok(Ok(mut stream)) => {
            let _ = stream.set_nodelay(true);
            let probe_bytes = b"TETHER_PROBE_EASYTIER_HANDSHAKE!";
            let write_ok =
                tokio::time::timeout(Duration::from_millis(500), stream.write_all(probe_bytes))
                    .await
                    .map(|r| r.is_ok())
                    .unwrap_or(false);

            if !write_ok {
                return PeerProbeResult {
                    uri: norm,
                    resolved_ip: Some(real_ip.to_string()),
                    fake_ip_bypassed,
                    reachable: false,
                    rtt_ms: None,
                    reason: "connection reset during handshake probe".into(),
                };
            }

            let mut buf = [0u8; 64];
            let liveness = tokio::time::timeout(timeout, stream.read(&mut buf)).await;
            let total_rtt_ms = (started.elapsed().as_secs_f64() * 1000.0 * 10.0).round() / 10.0;

            match liveness {
                // Live EasyTier TCP listener parsed our 32-byte frame and responded or closed cleanly (FIN).
                Ok(Ok(0)) | Ok(Ok(1..)) => PeerProbeResult {
                    uri: norm,
                    resolved_ip: Some(real_ip.to_string()),
                    fake_ip_bypassed,
                    reachable: true,
                    rtt_ms: Some(total_rtt_ms),
                    reason: if fake_ip_bypassed {
                        "ok (real IP handshake, Fake-IP bypassed)".into()
                    } else {
                        "ok (protocol handshake verified)".into()
                    },
                },
                Ok(Err(e)) => PeerProbeResult {
                    uri: norm,
                    resolved_ip: Some(real_ip.to_string()),
                    fake_ip_bypassed,
                    reachable: false,
                    rtt_ms: None,
                    reason: format!("TCP reset after connect ({e})"),
                },
                Err(_) => PeerProbeResult {
                    uri: norm,
                    resolved_ip: Some(real_ip.to_string()),
                    fake_ip_bypassed,
                    reachable: false,
                    rtt_ms: None,
                    reason: "handshake timeout (dead host or TUN blackhole)".into(),
                },
            }
        }
        Ok(Err(e)) => PeerProbeResult {
            uri: norm,
            resolved_ip: Some(real_ip.to_string()),
            fake_ip_bypassed,
            reachable: false,
            rtt_ms: None,
            reason: format!("connect failed: {e}"),
        },
        Err(_) => PeerProbeResult {
            uri: norm,
            resolved_ip: Some(real_ip.to_string()),
            fake_ip_bypassed,
            reachable: false,
            rtt_ms: None,
            reason: "connect timeout".into(),
        },
    }
}

/// Concurrently probes candidate peers and returns all results sorted by reachability & RTT.
pub async fn probe_peers(candidates: &[String], timeout: Duration) -> Vec<PeerProbeResult> {
    let mut set = JoinSet::new();
    for uri in candidates {
        let u = uri.clone();
        set.spawn(async move { probe_peer(&u, timeout).await });
    }

    let mut results = Vec::with_capacity(candidates.len());
    while let Some(res) = set.join_next().await {
        if let Ok(r) = res {
            results.push(r);
        }
    }

    results.sort_by(|a, b| {
        b.reachable.cmp(&a.reachable).then_with(|| {
            a.rtt_ms
                .unwrap_or(f64::MAX)
                .partial_cmp(&b.rtt_ms.unwrap_or(f64::MAX))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });
    results
}

/// Deterministic rendezvous score: `blake3(network_name || "\0" || peer_uri)`.
/// Every node with the same `network_name` sorts healthy peers identically without coordination.
pub fn rendezvous_hash(network_name: &str, peer_uri: &str) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(network_name.as_bytes());
    hasher.update(&[0u8]);
    hasher.update(normalize_peer_uri(peer_uri).as_bytes());
    *hasher.finalize().as_bytes()
}

/// Selects deterministic primary rendezvous peers + lowest-RTT local backups from probe results.
pub fn select_rendezvous_peers(
    network_name: &str,
    probed: Vec<PeerProbeResult>,
    primary_count: usize,
    backup_count: usize,
) -> Result<PeerSelection> {
    let mut healthy: Vec<&PeerProbeResult> = probed.iter().filter(|p| p.reachable).collect();
    if healthy.is_empty() {
        return Err(TetherError::Peer(
            "no reachable EasyTier public peers found; check internet/proxy or supply --peer"
                .into(),
        ));
    }

    // Deduplicate by normalized URI keeping best RTT
    let mut best_by_uri: HashMap<String, &PeerProbeResult> = HashMap::new();
    for p in healthy.drain(..) {
        best_by_uri
            .entry(p.uri.clone())
            .and_modify(|cur| {
                if p.rtt_ms.unwrap_or(f64::MAX) < cur.rtt_ms.unwrap_or(f64::MAX) {
                    *cur = p;
                }
            })
            .or_insert(p);
    }

    let mut by_hash: Vec<&PeerProbeResult> = best_by_uri.values().copied().collect();
    by_hash.sort_by(|a, b| {
        rendezvous_hash(network_name, &a.uri).cmp(&rendezvous_hash(network_name, &b.uri))
    });

    let primary: Vec<String> = by_hash
        .iter()
        .take(primary_count.max(1))
        .map(|p| p.uri.clone())
        .collect();
    let primary_set: HashSet<&str> = primary.iter().map(String::as_str).collect();

    let mut by_rtt: Vec<&PeerProbeResult> = best_by_uri.values().copied().collect();
    by_rtt.sort_by(|a, b| {
        a.rtt_ms
            .unwrap_or(f64::MAX)
            .partial_cmp(&b.rtt_ms.unwrap_or(f64::MAX))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let backups: Vec<String> = by_rtt
        .iter()
        .filter(|p| !primary_set.contains(p.uri.as_str()))
        .take(backup_count)
        .map(|p| p.uri.clone())
        .collect();

    let mut combined = primary.clone();
    combined.extend(backups.iter().cloned());

    Ok(PeerSelection {
        primary,
        backups,
        combined,
        probed,
    })
}

/// Full peer discovery + Fake-IP-bypass probe + deterministic rendezvous selection pipeline.
pub async fn discover_and_select_peers(
    network_name: &str,
    extra_candidates: &[String],
) -> Result<PeerSelection> {
    let mut candidates = fetch_candidate_peers().await;
    for extra in extra_candidates {
        let norm = normalize_peer_uri(extra);
        if !candidates.contains(&norm) {
            candidates.insert(0, norm);
        }
    }
    let probed = probe_peers(&candidates, Duration::from_secs(3)).await;
    select_rendezvous_peers(network_name, probed, 2, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_probe(uri: &str, reachable: bool, rtt: f64) -> PeerProbeResult {
        PeerProbeResult {
            uri: uri.into(),
            resolved_ip: Some("1.2.3.4".into()),
            fake_ip_bypassed: false,
            reachable,
            rtt_ms: if reachable { Some(rtt) } else { None },
            reason: "ok".into(),
        }
    }

    #[test]
    fn deterministic_rendezvous_is_order_independent() {
        let peers_a = vec![
            mk_probe("tcp://node-a.example:11010", true, 50.0),
            mk_probe("tcp://node-b.example:11010", true, 12.0),
            mk_probe("tcp://node-c.example:11010", true, 80.0),
            mk_probe("tcp://node-d.example:11010", false, 0.0),
            mk_probe("tcp://node-e.example:11010", true, 25.0),
        ];
        let mut peers_b = peers_a.clone();
        peers_b.reverse();

        let sel_a = select_rendezvous_peers("studio-mesh-01", peers_a, 2, 1).unwrap();
        let sel_b = select_rendezvous_peers("studio-mesh-01", peers_b, 2, 1).unwrap();

        assert_eq!(sel_a.primary, sel_b.primary);
        assert_eq!(sel_a.primary.len(), 2);
        assert_eq!(sel_a.combined.len(), 3);
        assert!(!sel_a
            .combined
            .contains(&"tcp://node-d.example:11010".to_string()));
    }

    #[test]
    fn fake_ip_detection_matches_rfc2544() {
        assert!(is_fake_ip(IpAddr::V4(Ipv4Addr::new(198, 18, 0, 1))));
        assert!(is_fake_ip(IpAddr::V4(Ipv4Addr::new(198, 19, 255, 254))));
        assert!(!is_fake_ip(IpAddr::V4(Ipv4Addr::new(10, 127, 42, 1))));
        assert!(!is_fake_ip(IpAddr::V4(Ipv4Addr::new(183, 230, 36, 171))));
    }

    #[test]
    fn extracts_peers_from_community_json() {
        let json = r#"{
            "data": [
                {"is_active": true, "address": "tcp://a.example.com:11010"},
                {"is_active": false, "address": "tcp://dead.example.com:11010"},
                {"is_active": true, "protocol": "tcp", "host": "1.2.3.4", "port": 11010}
            ]
        }"#;
        let uris = extract_peer_uris_from_json(json);
        assert!(uris.contains(&"tcp://a.example.com:11010".to_string()));
        assert!(uris.contains(&"tcp://1.2.3.4:11010".to_string()));
        assert!(!uris.contains(&"tcp://dead.example.com:11010".to_string()));
    }
}
