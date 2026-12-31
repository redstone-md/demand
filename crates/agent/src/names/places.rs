//! Which of a name's bridges a player gets, by the country their address is in.

use std::collections::HashMap;
use std::net::IpAddr;

use demand_protocol::v1::{CountryRanges, NameAnswer};

/// Address ranges by country, each a sorted list of first and last addresses.
#[derive(Default)]
pub struct Places(HashMap<String, CountryRanges>);

impl Places {
    pub fn new(countries: Vec<CountryRanges>) -> Self {
        Self(countries.into_iter().map(|country| (country.code.clone(), country)).collect())
    }

    /// The first answer that lists the country of `client`, or the first of all.
    pub fn choose<'a>(&self, answers: &'a [NameAnswer], client: IpAddr) -> Option<&'a NameAnswer> {
        let near = |answer: &&NameAnswer| answer.countries.iter().any(|code| self.within(code, client));
        answers.iter().find(near).or(answers.first())
    }

    fn within(&self, code: &str, client: IpAddr) -> bool {
        let Some(country) = self.0.get(code) else { return false };
        match client.to_canonical() {
            IpAddr::V4(ip) => holds(&country.v4, ip.to_bits()),
            IpAddr::V6(ip) => holds(&country.v6, (ip.to_bits() >> 64) as u64),
        }
    }
}

/// Whether one of the ranges, `[first, last, first, last, …]`, has `address` in it.
fn holds<T: Copy + Ord>(ranges: &[T], address: T) -> bool {
    let (pairs, _) = ranges.as_chunks::<2>();
    let after = pairs.partition_point(|[first, _]| *first <= address);
    after.checked_sub(1).is_some_and(|at| address <= pairs[at][1])
}
