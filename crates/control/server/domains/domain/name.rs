//! Rules for the names Demand writes: plain hostnames under a zone, and addresses players can reach.

use std::net::IpAddr;

use voltrs::{Error, Result};

const MAX_LABEL: usize = 63;
const MAX_NAME: usize = 253;

/// The server's name in its zone, lower-cased: one or more labels of letters, digits and inner hyphens,
/// such as `smp` or `play.eu`. The zone apex and wildcards are refused, so Demand never takes over a
/// zone's own records.
pub fn check_name(name: &str) -> Result<String> {
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    if name.is_empty() || !name.split('.').all(valid_label) {
        return Err(Error::validation([(
            "name",
            "Use letters, digits and hyphens, such as smp or play.eu; a hyphen cannot start or end a part.".to_owned(),
        )]));
    }
    Ok(name)
}

/// A zone's domain as providers spell it, lower-cased and without the final dot.
pub fn check_zone(zone: &str) -> Result<String> {
    let zone = zone.trim().trim_end_matches('.').to_ascii_lowercase();
    if zone.len() > MAX_NAME || !zone.contains('.') || !zone.split('.').all(valid_label) {
        return Err(Error::bad_request(format!("{zone} is not a domain name")));
    }
    Ok(zone)
}

/// `name.zone`, or an error when it is longer than DNS allows.
pub fn fqdn(name: &str, zone: &str) -> Result<String> {
    let full = format!("{name}.{zone}");
    if full.len() > MAX_NAME {
        return Err(Error::validation([("name", format!("The full name must be at most {MAX_NAME} characters."))]));
    }
    Ok(full)
}

/// Whether players on the internet can reach the address. A machine on the same network as the panel
/// connects from a private address, which a public record would only break.
pub fn publishable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => {
            let [a, b, ..] = ip.octets();
            // 100.64.0.0/10 is carrier-grade NAT: shared, never reachable from outside.
            let shared = a == 100 && (64..128).contains(&b);
            !(ip.is_private()
                || ip.is_loopback()
                || ip.is_link_local()
                || ip.is_unspecified()
                || ip.is_broadcast()
                || ip.is_documentation()
                || shared)
        }
        IpAddr::V6(ip) => {
            let first = ip.segments()[0];
            let unique_local = first & 0xfe00 == 0xfc00;
            let link_local = first & 0xffc0 == 0xfe80;
            !(ip.is_loopback() || ip.is_unspecified() || unique_local || link_local)
        }
    }
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_LABEL
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|char| char.is_ascii_lowercase() || char.is_ascii_digit() || char == '-')
}
