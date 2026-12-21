//! The whole life of an EC2 machine against a real account or LocalStack. Ignored by default: it needs
//! `DEMAND_TEST_AWS_KEY_ID`, `DEMAND_TEST_AWS_SECRET` and `DEMAND_TEST_AWS_REGION`, and optionally
//! `DEMAND_TEST_EC2_ENDPOINT` for an emulator. It deletes the instance and the security group it made.

use std::time::Duration;

use aws_sdk_ec2::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_ec2::types::Filter;
use demand_providers::aws::{Aws, AwsKeys};
use demand_providers::{ComputeProvider, Market, VmHandle, VmSpec, VmState};

fn env(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("set {name}"))
}

async fn wait(cloud: &Aws, vm: &VmHandle, want: VmState) -> Result<(), String> {
    for _ in 0..60 {
        match cloud.status(vm).await {
            Ok(status) if status.state == want => return Ok(()),
            Ok(_) => tokio::time::sleep(Duration::from_secs(5)).await,
            Err(error) => return Err(error.to_string()),
        }
    }
    Err(format!("{vm:?} never became {want:?}"))
}

#[tokio::test]
#[ignore = "creates a real machine; needs cloud keys"]
async fn a_machine_is_created_stopped_and_deleted() {
    let keys = AwsKeys {
        access_key_id: env("DEMAND_TEST_AWS_KEY_ID"),
        secret_access_key: env("DEMAND_TEST_AWS_SECRET"),
        region: env("DEMAND_TEST_AWS_REGION"),
    };
    let endpoint = std::env::var("DEMAND_TEST_EC2_ENDPOINT").ok();
    let raw = aws_sdk_ec2::Client::from_conf({
        let mut config = aws_sdk_ec2::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(keys.region.clone()))
            .credentials_provider(Credentials::new(&keys.access_key_id, &keys.secret_access_key, None, None, "test"));
        if let Some(endpoint) = &endpoint {
            config = config.endpoint_url(endpoint);
        }
        config.build()
    });
    // An emulator has no Canonical images: boot whatever it has.
    let image = match &endpoint {
        Some(_) => raw.describe_images().send().await.unwrap().images()[0].image_id().map(str::to_owned),
        None => None,
    };
    let cloud = Aws::new(keys, endpoint.as_deref());
    cloud.verify().await.unwrap();
    let spec = VmSpec {
        name: "demand-test".into(),
        machine_type: "t3.micro".into(),
        disk_gb: 8,
        market: Market::OnDemand,
        user_data: "#!/bin/sh\necho demand\n".into(),
        machine_id: "test".into(),
        image,
    };
    let created = cloud.create(&spec).await.unwrap();
    let vm = VmHandle { id: created.id, machine_id: spec.machine_id, market: spec.market };
    let outcome = async {
        wait(&cloud, &vm, VmState::Running).await?;
        cloud.stop(&vm).await.map_err(|error| error.to_string())?;
        wait(&cloud, &vm, VmState::Stopped).await
    }
    .await;
    // Whatever happened, nothing is left on the account.
    cloud.delete(&vm).await.unwrap();
    wait(&cloud, &vm, VmState::Gone).await.unwrap();
    let groups = raw
        .describe_security_groups()
        .filters(Filter::builder().name("group-name").values("demand-game-servers").build())
        .send()
        .await
        .unwrap();
    // The group can be deleted only once the instance is fully terminated.
    for id in groups.security_groups().iter().filter_map(|group| group.group_id()) {
        for _ in 0..40 {
            if raw.delete_security_group().group_id(id).send().await.is_ok() {
                break;
            }
            tokio::time::sleep(Duration::from_secs(5)).await;
        }
    }
    outcome.unwrap();
}
