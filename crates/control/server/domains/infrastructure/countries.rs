//! Which country an IP address is in: DB-IP's free database, CC BY 4.0, whose terms ask for a link to db-ip.com where it
//! is used. It is read once a month, and only once a server has a name by country.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read};
use std::net::{Ipv4Addr, Ipv6Addr};
use std::time::Duration;

use demand_protocol::v1::CountryRanges;
use flate2::read::GzDecoder;
use time::OffsetDateTime;
use tokio::sync::Mutex;
use tokio::time::Instant;
use voltrs::log;

const SOURCE: &str = "https://download.db-ip.com/free";
const DOWNLOAD: Duration = Duration::from_secs(60);
/// Between two tries after a failure; until one works, everyone gets the first bridge or the last known ranges.
const AGAIN: Duration = Duration::from_secs(15 * 60);
/// Far above the 25 MB of today's file.
const MAX_BYTES: u64 = 256 << 20;

type ByCode = HashMap<String, CountryRanges>;

pub struct Countries {
    http: reqwest::Client,
    kept: Mutex<Kept>,
}

#[derive(Default)]
struct Kept {
    /// The month of the database in use, such as `2026-12`.
    month: String,
    by_code: ByCode,
    tried: Option<Instant>,
}

impl Countries {
    pub fn new(http: reqwest::Client) -> Self {
        Self { http, kept: Mutex::default() }
    }

    /// The ranges of the countries it knows.
    pub async fn ranges(&self, codes: &[String]) -> Vec<CountryRanges> {
        let mut kept = self.kept.lock().await;
        let now = OffsetDateTime::now_utc();
        let current = month(now.year(), now.month().into());
        if kept.month != current && kept.tried.is_none_or(|at| at.elapsed() >= AGAIN) {
            kept.tried = Some(Instant::now());
            // The new file appears on the first days of a month.
            let before = now.replace_day(1).unwrap_or(now) - Duration::from_secs(86_400);
            for month in [current, month(before.year(), before.month().into())] {
                if kept.month == month {
                    break;
                }
                match self.download(&month).await {
                    Ok(by_code) => {
                        log::info(&format!("countries of IP addresses: {month}, {} countries", by_code.len()));
                        (kept.month, kept.by_code) = (month, by_code);
                        break;
                    }
                    Err(error) => log::warn(&format!("countries of IP addresses, {month}: {error}")),
                }
            }
        }
        codes.iter().filter_map(|code| kept.by_code.get(code).cloned()).collect()
    }

    async fn download(&self, month: &str) -> Result<ByCode, String> {
        let url = format!("{SOURCE}/dbip-country-lite-{month}.csv.gz");
        let answer = self.http.get(url).timeout(DOWNLOAD).send().await.and_then(reqwest::Response::error_for_status);
        let packed = answer.map_err(|error| error.to_string())?.bytes().await.map_err(|error| error.to_string())?;
        let read = move || parse(GzDecoder::new(packed.as_ref()).take(MAX_BYTES));
        let by_code = tokio::task::spawn_blocking(read).await.map_err(|error| error.to_string())?;
        let by_code = by_code.map_err(|error| error.to_string())?;
        if by_code.is_empty() { Err("the file is empty".into()) } else { Ok(by_code) }
    }
}

fn month(year: i32, month: u8) -> String {
    format!("{year}-{month:02}")
}

/// Reads lines of `first,last,country`, sorted by address.
fn parse(file: impl Read) -> std::io::Result<ByCode> {
    let mut by_code = ByCode::new();
    for line in BufReader::new(file).lines() {
        let line = line?;
        let mut parts = line.split(',').map(|part| part.trim_matches('"'));
        let (Some(first), Some(last), Some(code)) = (parts.next(), parts.next(), parts.next()) else { continue };
        // ZZ is what belongs to nobody.
        if code.len() != 2 || code == "ZZ" {
            continue;
        }
        let country = by_code
            .entry(code.to_owned())
            .or_insert_with(|| CountryRanges { code: code.to_owned(), ..Default::default() });
        if let (Ok(first), Ok(last)) = (first.parse::<Ipv4Addr>(), last.parse::<Ipv4Addr>()) {
            join(&mut country.v4, first.to_bits(), last.to_bits(), |end| end.checked_add(1));
        } else if let (Ok(first), Ok(last)) = (first.parse::<Ipv6Addr>(), last.parse::<Ipv6Addr>()) {
            let upper = |ip: Ipv6Addr| (ip.to_bits() >> 64) as u64;
            join(&mut country.v6, upper(first), upper(last), |end| end.checked_add(1));
        }
    }
    Ok(by_code)
}

/// Appends a range, or extends the last one when it goes on right there.
fn join<T: Copy + PartialEq>(ranges: &mut Vec<T>, first: T, last: T, after: impl Fn(T) -> Option<T>) {
    match ranges.last_mut() {
        Some(end) if after(*end) == Some(first) => *end = last,
        _ => ranges.extend([first, last]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranges_of_a_country_are_sorted_and_joined() {
        let file = "0.0.0.0,0.255.255.255,ZZ\n5.0.0.0,5.0.0.255,RU\n5.0.1.0,5.0.1.255,RU\n5.0.2.0,5.0.2.255,UA\n\
                    5.0.3.0,5.0.3.255,RU\n2a00::,2a00:0:ffff:ffff:ffff:ffff:ffff:ffff,RU\nnonsense\n";
        let found = parse(file.as_bytes()).unwrap();
        assert_eq!(found["RU"].v4, [0x0500_0000, 0x0500_01ff, 0x0500_0300, 0x0500_03ff]);
        assert_eq!(found["RU"].v6, [0x2a00_0000_0000_0000, 0x2a00_0000_ffff_ffff]);
        assert_eq!((found.len(), found["UA"].v4.len()), (2, 2));
    }
}
