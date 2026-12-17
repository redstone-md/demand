use demand_eggs::{Egg, with_identity};
use uuid::Uuid;

#[test]
fn a_copy_gets_its_own_identity_and_leaves_upstream() {
    let source = r#"{"meta":{"version":"PTDL_v2","update_url":"https://example.com/egg.json"},
        "name":"Paper","author":"a@b.c","startup":"java -jar server.jar","config":{"stop":"stop"}}"#;
    let id = Uuid::from_u128(7);
    let copy = Egg::parse(&with_identity(source, id, Some("Paper (copy)")).unwrap()).unwrap();
    assert_eq!(copy.id, id);
    assert_eq!(copy.name, "Paper (copy)");
    assert_eq!(copy.update_url, None);
    assert_eq!(copy.startup, Egg::parse(source).unwrap().startup);
}
