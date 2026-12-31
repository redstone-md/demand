//! The name server over real sockets.

use std::time::Duration;

use demand_agent::names::Names;
use demand_protocol::v1::{NameAnswer, NameSet, ServedName};
use hickory_proto::op::{Message, Query};
use hickory_proto::rr::{Name, RecordType};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream, UdpSocket};

fn set(names: Vec<ServedName>) -> NameSet {
    NameSet { addresses: vec!["127.0.0.1".into()], names, countries: Vec::new() }
}

#[tokio::test]
async fn it_answers_over_udp_and_tcp_until_its_names_are_taken_away() {
    let port = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
    let names = Names::on_port(port);
    let answers = vec![NameAnswer { address: "8.8.4.4".into(), port: 25565, countries: Vec::new() }];
    names
        .apply(set(vec![ServedName { host: "play.example.com".into(), answers, ttl: 60, ..Default::default() }]))
        .await;
    let mut query = Message::query();
    query.queries.push(Query::query(Name::from_ascii("play.example.com.").unwrap(), RecordType::A));
    let query = query.to_vec().unwrap();

    let mut stream = loop {
        match TcpStream::connect(("127.0.0.1", port)).await {
            Ok(stream) => break stream,
            Err(_) => tokio::time::sleep(Duration::from_millis(10)).await,
        }
    };
    // Two questions on one connection.
    for _ in 0..2 {
        stream.write_u16(query.len().try_into().unwrap()).await.unwrap();
        stream.write_all(&query).await.unwrap();
        let mut answer = vec![0; stream.read_u16().await.unwrap().into()];
        stream.read_exact(&mut answer).await.unwrap();
        assert_eq!(Message::from_vec(&answer).unwrap().answers[0].data.to_string(), "8.8.4.4");
    }

    let socket = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    socket.send_to(&query, ("127.0.0.1", port)).await.unwrap();
    let mut answer = [0; 512];
    let (length, _) =
        tokio::time::timeout(Duration::from_secs(5), socket.recv_from(&mut answer)).await.unwrap().unwrap();
    assert_eq!(Message::from_vec(&answer[..length]).unwrap().answers.len(), 1);

    names.apply(set(Vec::new())).await;
    assert!(TcpStream::connect(("127.0.0.1", port)).await.is_err(), "the port is closed");
    assert!(UdpSocket::bind(("127.0.0.1", port)).await.is_ok());
}
