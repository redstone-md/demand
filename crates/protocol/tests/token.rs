use demand_protocol::JoinToken;

#[test]
fn a_token_reads_back_and_rejects_other_text() {
    let token = JoinToken { secret: "0a1b".into(), authority_sha256: "f".repeat(64) };
    assert_eq!(JoinToken::parse(&format!(" {token}\n")), Some(token));
    assert_eq!(JoinToken::parse(&format!("dmd1_0a1b_{}", "f".repeat(63))), None);
    assert_eq!(JoinToken::parse(&format!("dmd2_0a1b_{}", "f".repeat(64))), None);
    assert_eq!(JoinToken::parse(&format!("dmd1_xyz_{}", "f".repeat(64))), None);
}

#[test]
fn a_token_retyped_in_capitals_reads_as_issued() {
    let parsed = JoinToken::parse(&format!("DMD1_0A1B_{}", "F".repeat(64))).expect("a valid token");
    assert_eq!(parsed, JoinToken { secret: "0a1b".into(), authority_sha256: "f".repeat(64) });
}
