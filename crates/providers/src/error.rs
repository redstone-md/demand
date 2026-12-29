//! Why a cloud refused, as every adapter reports it.

/// Why a cloud call failed, in terms the console can show to the owner.
#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    /// The keys are wrong, or the role behind them lacks a permission.
    #[error("the cloud refused the keys: {0}")]
    Denied(String),
    /// The machine no longer exists in the cloud.
    #[error("the machine no longer exists in the cloud")]
    Gone,
    /// Asked for something the cloud does not offer, such as an unknown machine type.
    #[error("{0}")]
    Unsupported(String),
    /// The account may not run more machines of this kind.
    #[error("the cloud account reached its quota: {0}")]
    Quota(String),
    /// The account's plan leaves this machine type out, such as the larger ones on the AWS free plan.
    #[error("the cloud account's plan does not include this machine: {0}")]
    Plan(String),
    /// The cloud has no free machine of the type now; the same request can work later or elsewhere.
    #[error("the cloud has no free capacity for this machine: {0}")]
    Capacity(String),
    /// A spot machine the cloud took back, which only the cloud can start again.
    #[error(
        "the cloud took this spot machine back and starts it again itself when it has room; wait, or use another machine"
    )]
    Reclaimed,
    /// Any other failure the cloud reported.
    #[error("the cloud reported an error: {0}")]
    Api(String),
}

pub type Result<T> = std::result::Result<T, ProviderError>;
