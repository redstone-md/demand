//! EC2 spot machines against a local fake of the Query API: what is sent, in which order, and how refusals read.

use demand_providers::aws::{Aws, AwsKeys};
use demand_providers::{ComputeProvider, Market, ProviderError, VmHandle, VmSpec};
use wiremock::matchers::body_string_contains;
use wiremock::{Mock, MockServer, ResponseTemplate};

const MACHINE: &str = "0197-machine";

fn cloud(server: &MockServer) -> Aws {
    let keys =
        AwsKeys { access_key_id: "AKIA".into(), secret_access_key: "secret".into(), region: "eu-north-1".into() };
    Aws::new(keys, Some(&server.uri()))
}

fn spec(market: Market) -> VmSpec {
    VmSpec {
        name: "demand box".into(),
        machine_type: "t3.small".into(),
        disk_gb: 16,
        market,
        user_data: "#!/bin/sh\n".into(),
        machine_id: MACHINE.into(),
        image: None,
    }
}

async fn answer(server: &MockServer, action: &str, inner: &str) {
    let body = format!("<{action}Response><requestId>r</requestId>{inner}</{action}Response>");
    Mock::given(body_string_contains(format!("Action={action}&")))
        .respond_with(ResponseTemplate::new(200).set_body_raw(body, "text/xml"))
        .mount(server)
        .await;
}

async fn refuse(server: &MockServer, action: &str, code: &str) {
    refuse_with(server, action, code, "no luck").await;
}

async fn refuse_with(server: &MockServer, action: &str, code: &str, message: &str) {
    let body =
        format!("<Response><Errors><Error><Code>{code}</Code><Message>{message}</Message></Error></Errors></Response>");
    Mock::given(body_string_contains(format!("Action={action}&")))
        .respond_with(ResponseTemplate::new(400).set_body_raw(body, "text/xml"))
        .mount(server)
        .await;
}

/// The network and image lookups of every launch.
async fn launchable() -> MockServer {
    let server = MockServer::start().await;
    let image =
        "<imagesSet><item><imageId>ami-1</imageId><rootDeviceName>/dev/sda1</rootDeviceName></item></imagesSet>";
    answer(&server, "DescribeImages", image).await;
    answer(&server, "DescribeVpcs", "<vpcSet><item><vpcId>vpc-1</vpcId></item></vpcSet>").await;
    let rules = "<item><ipProtocol>tcp</ipProtocol></item><item><ipProtocol>udp</ipProtocol></item>";
    let group = format!("<item><groupId>sg-1</groupId><ipPermissions>{rules}</ipPermissions></item>");
    answer(&server, "DescribeSecurityGroups", &format!("<securityGroupInfo>{group}</securityGroupInfo>")).await;
    server
}

/// The actions called, in order, with their bodies.
async fn calls(server: &MockServer) -> Vec<String> {
    let requests = server.received_requests().await.unwrap();
    requests.iter().map(|request| String::from_utf8_lossy(&request.body).into_owned()).collect()
}

fn position(calls: &[String], action: &str) -> usize {
    calls.iter().position(|body| body.contains(&format!("Action={action}&"))).unwrap_or_else(|| panic!("no {action}"))
}

fn requests(state: &str, instance: &str) -> String {
    format!(
        "<spotInstanceRequestSet><item><spotInstanceRequestId>sir-1</spotInstanceRequestId><state>{state}</state>\
         <instanceId>{instance}</instanceId></item></spotInstanceRequestSet>"
    )
}

#[tokio::test]
async fn a_spot_machine_comes_from_a_tagged_persistent_request_that_stops_on_interruption() {
    let server = launchable().await;
    let instance = "<instancesSet><item><instanceId>i-1</instanceId><placement>\
                    <availabilityZone>eu-north-1b</availabilityZone></placement></item></instancesSet>";
    answer(&server, "RunInstances", instance).await;
    let created = cloud(&server).create(&spec(Market::Spot)).await.unwrap();
    assert_eq!((created.id.as_str(), created.zone.as_deref()), ("i-1", Some("eu-north-1b")));
    cloud(&server).create(&spec(Market::OnDemand)).await.unwrap();
    let calls = calls(&server).await;
    let launches: Vec<&String> = calls.iter().filter(|body| body.contains("Action=RunInstances&")).collect();
    for part in [
        "InstanceMarketOptions.MarketType=spot",
        "SpotInstanceType=persistent",
        "InstanceInterruptionBehavior=stop",
        "ResourceType=spot-instances-request",
    ] {
        assert!(launches[0].contains(part), "{part} in {}", launches[0]);
        assert!(!launches[1].contains(part), "on-demand stays the plain launch it was: {part}");
    }
}

#[tokio::test]
async fn deleting_a_spot_machine_cancels_its_request_before_ending_every_instance_it_launched() {
    let server = MockServer::start().await;
    // The request already launched a replacement for the instance Demand knows.
    answer(&server, "DescribeSpotInstanceRequests", &requests("active", "i-2")).await;
    answer(&server, "CancelSpotInstanceRequests", "<spotInstanceRequestSet/>").await;
    answer(&server, "TerminateInstances", "<instancesSet/>").await;
    let vm = VmHandle { id: "i-1".into(), machine_id: MACHINE.into(), market: Market::Spot };
    cloud(&server).delete(&vm).await.unwrap();
    let calls = calls(&server).await;
    assert!(calls[0].contains("tag%3Ademand%3Amachine") && calls[0].contains(MACHINE), "{}", calls[0]);
    assert!(calls[position(&calls, "CancelSpotInstanceRequests")].contains("sir-1"));
    assert!(position(&calls, "CancelSpotInstanceRequests") < position(&calls, "TerminateInstances"));
    let ended: Vec<&String> = calls.iter().filter(|body| body.contains("Action=TerminateInstances&")).collect();
    assert!(ended.len() == 2 && ended[0].contains("i-1") && ended[1].contains("i-2"));
}

#[tokio::test]
async fn a_request_that_cannot_be_cancelled_keeps_the_machine_so_the_delete_is_tried_again() {
    let server = MockServer::start().await;
    answer(&server, "DescribeSpotInstanceRequests", &requests("active", "i-1")).await;
    refuse(&server, "CancelSpotInstanceRequests", "UnauthorizedOperation").await;
    let vm = VmHandle { id: "i-1".into(), machine_id: MACHINE.into(), market: Market::Spot };
    assert!(matches!(cloud(&server).delete(&vm).await, Err(ProviderError::Denied(_))));
    assert!(!calls(&server).await.iter().any(|body| body.contains("Action=TerminateInstances&")));
}

#[tokio::test]
async fn deleting_an_on_demand_machine_needs_no_spot_permissions() {
    let server = MockServer::start().await;
    answer(&server, "TerminateInstances", "<instancesSet/>").await;
    let vm = VmHandle { id: "i-1".into(), machine_id: MACHINE.into(), market: Market::OnDemand };
    cloud(&server).delete(&vm).await.unwrap();
    assert_eq!(calls(&server).await.len(), 1);
}

#[tokio::test]
async fn a_refused_spot_launch_says_why_and_leaves_no_open_request() {
    for (code, quota) in [("MaxSpotInstanceCountExceeded", true), ("InsufficientInstanceCapacity", false)] {
        let server = launchable().await;
        refuse(&server, "RunInstances", code).await;
        answer(&server, "DescribeSpotInstanceRequests", &requests("open", "")).await;
        answer(&server, "CancelSpotInstanceRequests", "<spotInstanceRequestSet/>").await;
        answer(&server, "TerminateInstances", "<instancesSet/>").await;
        let error = cloud(&server).create(&spec(Market::Spot)).await.unwrap_err();
        assert!(matches!((&error, quota), (ProviderError::Quota(_), true) | (ProviderError::Capacity(_), false)));
        position(&calls(&server).await, "CancelSpotInstanceRequests");
    }
}

#[tokio::test]
async fn a_type_the_free_plan_leaves_out_is_told_from_a_wrong_request() {
    let left_out = "The specified instance type is not eligible for Free Tier.";
    for (message, plan) in [(left_out, true), ("The parameters contradict each other.", false)] {
        let server = launchable().await;
        refuse_with(&server, "RunInstances", "InvalidParameterCombination", message).await;
        let error = cloud(&server).create(&spec(Market::OnDemand)).await.unwrap_err();
        assert_eq!(matches!(error, ProviderError::Plan(_)), plan, "{error}");
    }
}

#[tokio::test]
async fn only_the_cloud_restarts_an_interrupted_machine() {
    let server = MockServer::start().await;
    refuse(&server, "StartInstances", "IncorrectSpotRequestState").await;
    let vm = VmHandle { id: "i-1".into(), machine_id: MACHINE.into(), market: Market::Spot };
    assert!(matches!(cloud(&server).start(&vm).await, Err(ProviderError::Reclaimed)));
}

#[tokio::test]
async fn spot_rates_are_the_latest_price_of_each_zone_with_the_address() {
    let server = MockServer::start().await;
    let item = |zone: &str, price: &str, at: &str| {
        format!(
            "<item><instanceType>t3.small</instanceType><productDescription>Linux/UNIX</productDescription>\
             <spotPrice>{price}</spotPrice><timestamp>{at}</timestamp><availabilityZone>{zone}</availabilityZone></item>"
        )
    };
    let history = [
        item("eu-north-1a", "0.009", "2026-12-20T10:00:00.000Z"),
        item("eu-north-1a", "0.006", "2026-12-21T10:00:00.000Z"),
        item("eu-north-1b", "0.007", "2026-12-21T09:00:00.000Z"),
    ];
    let history = format!("<spotPriceHistorySet>{}</spotPriceHistorySet><nextToken/>", history.concat());
    answer(&server, "DescribeSpotPriceHistory", &history).await;
    let mut rates = cloud(&server).spot_rates().await.unwrap();
    rates.sort_by(|a, b| a.zone.cmp(&b.zone));
    let found: Vec<_> = rates.iter().map(|rate| (rate.zone.as_deref().unwrap(), rate.running_per_hour)).collect();
    assert_eq!(found, [("eu-north-1a", 0.006 + 0.005), ("eu-north-1b", 0.007 + 0.005)]);
}
