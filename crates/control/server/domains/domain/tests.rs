//! The record diff: what Demand creates, changes and deletes, and the records it refuses to touch.

use std::net::IpAddr;

use super::*;

const SERVER: &str = "srv-1";
const HOST: &str = "smp.example.com";

fn ip(text: &str) -> IpAddr {
    text.parse().expect("an IP address")
}

fn minecraft(address: &str) -> Vec<DesiredRecord> {
    desired(HOST, ip(address), 25565, &["_minecraft._tcp".to_owned()])
}

/// The record a provider would hold after Demand created `record` with `comment`.
fn stored(id: &str, record: &DesiredRecord, comment: Option<String>) -> ExistingRecord {
    ExistingRecord {
        id: id.to_owned(),
        kind: record.data.kind().to_owned(),
        name: record.name.clone(),
        data: Some(record.data.clone()),
        ttl: TTL,
        proxied: false,
        comment,
    }
}

fn ours(id: &str, record: &DesiredRecord) -> ExistingRecord {
    stored(id, record, Some(marker(SERVER)))
}

#[test]
fn a_minecraft_server_gets_an_address_and_an_srv_record() {
    let records = minecraft("203.0.113.7");
    assert_eq!(records[0], DesiredRecord { name: HOST.into(), data: RecordData::Address(ip("203.0.113.7")) });
    assert_eq!(records[1].name, "_minecraft._tcp.smp.example.com");
    assert_eq!(records[1].data, RecordData::Srv { priority: 0, weight: 5, port: 25565, target: HOST.into() });
    let plan = plan(SERVER, &records, &[]).unwrap();
    assert_eq!(plan.create, records);
    assert!(plan.update.is_empty() && plan.delete.is_empty());
}

#[test]
fn records_that_match_are_kept_and_a_new_address_updates_only_the_address() {
    let before = minecraft("203.0.113.7");
    let existing = [ours("a", &before[0]), ours("s", &before[1])];
    assert!(plan(SERVER, &before, &existing).unwrap().is_empty());

    let after = minecraft("198.51.100.9");
    let plan = plan(SERVER, &after, &existing).unwrap();
    assert_eq!(plan.update, vec![("a".to_owned(), after[0].clone())]);
    assert_eq!(plan.keep, vec!["s".to_owned()]);
    assert!(plan.create.is_empty() && plan.delete.is_empty());
}

#[test]
fn a_move_to_ipv6_replaces_the_a_record_with_aaaa() {
    let before = minecraft("203.0.113.7");
    let after = minecraft("2001:db8::7");
    let plan = plan(SERVER, &after, &[ours("a", &before[0]), ours("s", &before[1])]).unwrap();
    assert_eq!(plan.create, vec![after[0].clone()]);
    assert_eq!(plan.delete, vec!["a".to_owned()]);
}

#[test]
fn a_record_changed_by_hand_is_set_back() {
    let records = minecraft("203.0.113.7");
    let mut proxied = ours("a", &records[0]);
    proxied.proxied = true;
    let plan = plan(SERVER, &records, &[proxied, ours("s", &records[1])]).unwrap();
    assert_eq!(plan.update, vec![("a".to_owned(), records[0].clone())]);
}

#[test]
fn a_name_held_by_an_unmanaged_record_is_refused() {
    let records = minecraft("203.0.113.7");
    let cname = ExistingRecord {
        id: "c".into(),
        kind: "CNAME".into(),
        name: HOST.into(),
        data: None,
        ttl: 300,
        proxied: true,
        comment: Some("our website".into()),
    };
    assert_eq!(plan(SERVER, &records, &[cname]), Err(HOST.to_owned()));
    let other = stored("o", &records[0], Some(marker("srv-2")));
    assert_eq!(plan(SERVER, &records, &[other]), Err(HOST.to_owned()));
}

#[test]
fn unmanaged_records_of_other_kinds_stay_untouched() {
    let records = minecraft("203.0.113.7");
    let txt = ExistingRecord {
        id: "t".into(),
        kind: "TXT".into(),
        name: HOST.into(),
        data: None,
        ttl: 300,
        proxied: false,
        comment: None,
    };
    let plan = plan(SERVER, &records, &[txt]).unwrap();
    assert_eq!(plan.create.len(), 2);
    assert!(plan.delete.is_empty());
}

#[test]
fn names_and_addresses_are_checked() {
    assert_eq!(check_name(" Play.EU ").unwrap(), "play.eu");
    for bad in ["", "-smp", "smp_1", "*.smp", "a..b"] {
        assert!(check_name(bad).is_err(), "{bad} should be refused");
    }
    for public in ["8.8.8.8", "1.1.1.1", "2606:4700::1111", "::ffff:8.8.8.8"] {
        assert!(publishable(ip(public)), "{public} is reachable");
    }
    let unreachable = [
        "10.0.0.5",
        "192.168.1.2",
        "127.0.0.1",
        "100.64.1.1",
        "0.0.0.0",
        "255.255.255.255",
        "224.0.0.1",
        "240.0.0.1",
        "192.0.2.1",
        "198.51.100.1",
        "203.0.113.7",
        "::",
        "::1",
        "fd00::1",
        "fc00::1",
        "fe80::1",
        "ff02::1",
        "2001:db8::1",
        "3fff::1",
        "::ffff:192.168.1.2",
    ];
    for private in unreachable {
        assert!(!publishable(ip(private)), "{private} is not reachable from the internet");
    }
}

#[test]
fn a_name_is_handed_over_and_taken_back_without_two_answers_at_once() {
    let plain = minecraft("8.8.4.4");
    let both = delegated(HOST, &[(1, ip("8.8.4.4")), (2, ip("1.0.0.1"))]);
    let over = plan(SERVER, &both, &[ours("a", &plain[0]), ours("s", &plain[1])]).unwrap();
    assert_eq!(over.create, both);
    assert_eq!((over.replace, over.delete), (vec!["a".to_owned()], vec!["s".to_owned()]));

    // In any order, what is there already stays.
    let existing: Vec<_> = both.iter().rev().enumerate().map(|(at, record)| ours(&at.to_string(), record)).collect();
    assert!(plan(SERVER, &both, &existing).unwrap().is_empty());

    let back = plan(SERVER, &plain, &existing).unwrap();
    assert_eq!((back.create.len(), back.replace.len(), back.delete.len()), (2, 2, 2));

    let foreign = stored("t", &plain[0], None);
    assert_eq!(plan(SERVER, &both, &[foreign]), Err(HOST.to_owned()));
}
