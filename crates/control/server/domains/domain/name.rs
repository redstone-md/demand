//! Rules for the names Demand writes: plain hostnames under a zone, and addresses players can reach.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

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

/// Every record name the server would use, its SRV names included, fits the length DNS allows.
pub fn check_record_names(host: &str, services: &[String]) -> Result<()> {
    if super::names(host, services).iter().any(|name| name.len() > MAX_NAME) {
        return Err(Error::validation([(
            "name",
            format!("The name is too long for the game's SRV records; they must be at most {MAX_NAME} characters."),
        )]));
    }
    Ok(())
}

/// Whether players on the internet can reach the address: global unicast only. A machine on the same
/// network as the panel connects from a private address, which a public record would only break.
pub fn publishable(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => global_v4(ip),
        // An IPv4 client of a dual-stack listener shows up mapped into IPv6; it is judged as itself.
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => global_v4(v4),
            None => global_v6(ip),
        },
    }
}

/// IPv4 ranges inside 1.0.0.0 to 223.255.255.255 (unicast, before multicast and the reserved 240/4) that
/// are not routed on the internet.
const NOT_GLOBAL_V4: [(Ipv4Addr, u8); 11] = [
    (Ipv4Addr::new(10, 0, 0, 0), 8),
    (Ipv4Addr::new(100, 64, 0, 0), 10),
    (Ipv4Addr::new(127, 0, 0, 0), 8),
    (Ipv4Addr::new(169, 254, 0, 0), 16),
    (Ipv4Addr::new(172, 16, 0, 0), 12),
    (Ipv4Addr::new(192, 0, 0, 0), 24),
    (Ipv4Addr::new(192, 0, 2, 0), 24),
    (Ipv4Addr::new(192, 168, 0, 0), 16),
    (Ipv4Addr::new(198, 18, 0, 0), 15),
    (Ipv4Addr::new(198, 51, 100, 0), 24),
    (Ipv4Addr::new(203, 0, 113, 0), 24),
];

fn global_v4(ip: Ipv4Addr) -> bool {
    let unicast = (1..=223).contains(&ip.octets()[0]);
    let inside = |&(net, prefix): &(Ipv4Addr, u8)| {
        let mask = u32::MAX << (32 - u32::from(prefix));
        u32::from(ip) & mask == u32::from(net)
    };
    unicast && !NOT_GLOBAL_V4.iter().any(inside)
}

/// Global unicast is 2000::/3, less the documentation blocks 2001:db8::/32 and 3fff::/20 and the protocol
/// assignments of 2001::/23; this leaves out loopback, unique-local, link-local and multicast.
fn global_v6(ip: Ipv6Addr) -> bool {
    let [first, second, ..] = ip.segments();
    let global_unicast = first & 0xe000 == 0x2000;
    let documentation = (first == 0x2001 && second == 0x0db8) || (first == 0x3fff && second < 0x1000);
    let protocol = first == 0x2001 && second < 0x0200;
    global_unicast && !documentation && !protocol
}

fn valid_label(label: &str) -> bool {
    !label.is_empty()
        && label.len() <= MAX_LABEL
        && !label.starts_with('-')
        && !label.ends_with('-')
        && label.chars().all(|char| char.is_ascii_lowercase() || char.is_ascii_digit() || char == '-')
}
