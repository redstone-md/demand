use sea_orm_migration::SchemaManager;

use super::*;

const HOME: &str = "berlin";
const ELSEWHERE: &str = "moscow";

async fn bridges() -> SqlBridges {
    let mut options = sea_orm::ConnectOptions::new("sqlite::memory:");
    options.max_connections(1);
    let db = sea_orm::Database::connect(options).await.unwrap();
    for migration in migrations() {
        migration.up(&SchemaManager::new(&db)).await.unwrap();
    }
    SqlBridges::new(db)
}

#[tokio::test]
async fn a_further_bridge_has_its_own_place_and_the_rest_of_the_first() {
    let bridges = bridges().await;
    let first = Bridge {
        server_id: "smp".into(),
        machine_id: HOME.into(),
        port: 25565,
        transport: BridgeTransport::TcpUdp,
        links: 2,
        proxy_protocol: true,
        create_machine: true,
        public_host: Some("play.example.com".into()),
        language: Lang::default(),
        start_seconds: 0,
        entrance: false,
        extra: None,
        countries: Vec::new(),
        wakes: true,
        waiting_room: WaitingRoom::default(),
        wake_list: WakeList::default(),
        updated_at: 1,
    };
    bridges.save(&first).await.unwrap();
    let extra = ExtraBridge {
        id: "x".into(),
        server_id: "smp".into(),
        machine_id: ELSEWHERE.into(),
        port: 25570,
        links: 1,
        public_host: None,
        countries: vec!["BY".into(), "RU".into()],
        updated_at: 2,
    };
    bridges.save_extra(&extra).await.unwrap();

    let there = bridges.on_machine(ELSEWHERE).await.unwrap().remove(0);
    let place = (there.port, there.links, there.public_host.clone(), there.extra.as_deref());
    assert_eq!(place, (25570, 1, None, Some("x")));
    assert_eq!(there.countries, ["BY", "RU"]);
    assert!(there.proxy_protocol && there.create_machine && there.transport == BridgeTransport::TcpUdp);
    assert_eq!(bridges.on_machine(HOME).await.unwrap(), std::slice::from_ref(&first));
    assert_eq!(bridges.of_server("smp").await.unwrap(), [first.clone(), there.clone()]);
    assert_eq!(bridges.all().await.unwrap(), [first, there]);

    bridges.delete("smp").await.unwrap();
    assert!(bridges.on_machine(ELSEWHERE).await.unwrap().is_empty());
}
