//! Amazon EC2: machines are instances that boot Ubuntu LTS, run the agent's setup script once, and are
//! stopped between sessions so only their disk is billed.

mod images;
mod network;
mod offers;
mod prices;
mod spot;

use async_trait::async_trait;
use aws_sdk_ec2::Client;
use aws_sdk_ec2::config::{BehaviorVersion, Credentials, Region};
use aws_sdk_ec2::error::{DisplayErrorContext, ProvideErrorMetadata, SdkError};
use aws_sdk_ec2::types::{
    BlockDeviceMapping, EbsBlockDevice, HttpTokensState, InstanceMetadataOptionsRequest, InstanceStateName,
    InstanceType, ResourceType, Tag, TagSpecification, VolumeType,
};
use base64::Engine;

use crate::{
    Catalog, ComputeProvider, Created, Market, ProviderError, Result, SpotRate, VmHandle, VmSpec, VmState, VmStatus,
};

use offers::{OFFERS, REGIONS};

pub static CATALOG: Catalog = Catalog {
    regions: REGIONS,
    offers: OFFERS,
    // The size of Canonical's image.
    min_disk_gb: 8,
    priced_on: prices::PRICED_ON,
    price: |region, offer| Some(prices::price(region, offer)),
};

/// The tag that links an instance to its Demand machine.
const MACHINE_TAG: &str = "demand:machine";

/// An IAM user's access key, and the region its machines live in.
#[derive(Clone)]
pub struct AwsKeys {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub region: String,
}

pub struct Aws {
    client: Client,
}

impl Aws {
    /// A client for these keys; `endpoint` points it at an emulator such as LocalStack instead of AWS.
    pub fn new(keys: AwsKeys, endpoint: Option<&str>) -> Self {
        let credentials = Credentials::new(keys.access_key_id, keys.secret_access_key, None, None, "demand");
        let mut config = aws_sdk_ec2::Config::builder()
            .behavior_version(BehaviorVersion::latest())
            .region(Region::new(keys.region))
            .credentials_provider(credentials);
        if let Some(endpoint) = endpoint {
            config = config.endpoint_url(endpoint);
        }
        Self { client: Client::from_conf(config.build()) }
    }

    async fn terminate(&self, id: &str) -> Result<()> {
        match self.client.terminate_instances().instance_ids(id).send().await.map_err(api) {
            Ok(_) | Err(ProviderError::Gone) => Ok(()),
            Err(error) => Err(error),
        }
    }

    /// Ends everything bought as spot for a machine: its requests first, or they would launch it again, then
    /// `known` and any instance they launched in its place.
    async fn sweep(&self, machine_id: &str, known: Option<&str>) -> Result<()> {
        let launched = spot::cancel(&self.client, machine_id).await?;
        let others = launched.iter().map(String::as_str).filter(|id| Some(*id) != known);
        for id in known.into_iter().chain(others) {
            self.terminate(id).await?;
        }
        Ok(())
    }
}

#[async_trait]
impl ComputeProvider for Aws {
    // A call Demand needs anyway: accounts on the AWS free plan deny some read calls, such as DescribeRegions.
    async fn verify(&self) -> Result<()> {
        self.client.describe_instances().max_results(5).send().await.map_err(api)?;
        Ok(())
    }

    fn catalog(&self) -> &'static Catalog {
        &CATALOG
    }

    async fn spot_rates(&self) -> Result<Vec<SpotRate>> {
        spot::rates(&self.client).await
    }

    async fn create(&self, spec: &VmSpec) -> Result<Created> {
        let offer = CATALOG
            .offer(&spec.machine_type)
            .ok_or_else(|| ProviderError::Unsupported(format!("{} is not offered", spec.machine_type)))?;
        let image = images::pick(&self.client, offer.arch, spec.image.as_deref()).await?;
        let group = network::game_ports(&self.client).await?;
        let disk = EbsBlockDevice::builder()
            .volume_size(i32::try_from(spec.disk_gb).unwrap_or(i32::MAX))
            .volume_type(VolumeType::Gp3)
            .delete_on_termination(true)
            .build();
        let spot = spec.market == Market::Spot;
        let mut kinds = vec![ResourceType::Instance];
        if spot {
            kinds.push(ResourceType::SpotInstancesRequest);
        }
        let created = self
            .client
            .run_instances()
            .image_id(image.id)
            .instance_type(InstanceType::from(spec.machine_type.as_str()))
            .min_count(1)
            .max_count(1)
            .user_data(base64::engine::general_purpose::STANDARD.encode(&spec.user_data))
            .security_group_ids(group)
            .block_device_mappings(BlockDeviceMapping::builder().device_name(image.root_device).ebs(disk).build())
            .metadata_options(InstanceMetadataOptionsRequest::builder().http_tokens(HttpTokensState::Required).build())
            .set_tag_specifications(Some(kinds.into_iter().map(|kind| tags(kind, spec)).collect()))
            .set_instance_market_options(spot.then(spot::market_options))
            .send()
            .await
            .map_err(api);
        match created {
            Ok(created) => {
                let instance = created.instances().first();
                let id = instance.and_then(|instance| instance.instance_id());
                let id = id.ok_or_else(|| ProviderError::Api("no instance was created".into()))?;
                let zone = instance.and_then(|instance| instance.placement()).and_then(|at| at.availability_zone());
                Ok(Created { id: id.to_owned(), zone: zone.map(str::to_owned) })
            }
            Err(error) => {
                // A refused launch can leave its persistent request open, to be fulfilled hours later.
                if spot && let Err(left) = self.sweep(&spec.machine_id, None).await {
                    return Err(ProviderError::Api(format!("{error}; its spot request may still be open: {left}")));
                }
                Err(error)
            }
        }
    }

    async fn start(&self, vm: &VmHandle) -> Result<()> {
        self.client.start_instances().instance_ids(&vm.id).send().await.map_err(api)?;
        Ok(())
    }

    async fn stop(&self, vm: &VmHandle) -> Result<()> {
        self.client.stop_instances().instance_ids(&vm.id).send().await.map_err(api)?;
        Ok(())
    }

    async fn delete(&self, vm: &VmHandle) -> Result<()> {
        match vm.market {
            Market::OnDemand => self.terminate(&vm.id).await,
            Market::Spot => self.sweep(&vm.machine_id, Some(&vm.id)).await,
        }
    }

    async fn status(&self, vm: &VmHandle) -> Result<VmStatus> {
        let found = self.client.describe_instances().instance_ids(&vm.id).send().await.map_err(api)?;
        let instance = found.reservations().iter().flat_map(|reservation| reservation.instances()).next();
        let Some(instance) = instance else { return Ok(VmStatus { state: VmState::Gone, public_ip: None }) };
        let state = match instance.state().and_then(|state| state.name()) {
            Some(InstanceStateName::Pending) => VmState::Pending,
            Some(InstanceStateName::Running) => VmState::Running,
            Some(InstanceStateName::Stopping) => VmState::Stopping,
            Some(InstanceStateName::Stopped) => VmState::Stopped,
            _ => VmState::Gone,
        };
        Ok(VmStatus { state, public_ip: instance.public_ip_address().map(str::to_owned) })
    }
}

fn tags(kind: ResourceType, spec: &VmSpec) -> TagSpecification {
    TagSpecification::builder()
        .resource_type(kind)
        .tags(Tag::builder().key("Name").value(&spec.name).build())
        .tags(Tag::builder().key(MACHINE_TAG).value(&spec.machine_id).build())
        .build()
}

/// Sorts an EC2 error into what the owner can act on.
fn api<E, R>(error: SdkError<E, R>) -> ProviderError
where
    E: ProvideErrorMetadata + std::error::Error + 'static,
    R: std::fmt::Debug,
{
    let message = error.message().or(error.code()).map(str::to_owned);
    match error.code() {
        Some(
            "AuthFailure"
            | "UnauthorizedOperation"
            | "InvalidClientTokenId"
            | "SignatureDoesNotMatch"
            | "OptInRequired",
        ) => ProviderError::Denied(message.unwrap_or_default()),
        Some(code) if code.starts_with("AuthFailure.") => ProviderError::Denied(message.unwrap_or_default()),
        Some(code) if code.starts_with("InvalidInstanceID") => ProviderError::Gone,
        Some("InstanceLimitExceeded" | "VcpuLimitExceeded" | "MaxSpotInstanceCountExceeded") => {
            ProviderError::Quota(message.unwrap_or_default())
        }
        Some("InsufficientInstanceCapacity") => ProviderError::Capacity(message.unwrap_or_default()),
        // Shares its code with requests that contradict themselves; only the words tell it apart.
        Some("InvalidParameterCombination")
            if message.as_deref().is_some_and(|text| text.contains("not eligible for Free Tier")) =>
        {
            ProviderError::Plan(message.unwrap_or_default())
        }
        Some("IncorrectSpotRequestState") => ProviderError::Reclaimed,
        _ => ProviderError::Api(message.unwrap_or_else(|| DisplayErrorContext(&error).to_string())),
    }
}
