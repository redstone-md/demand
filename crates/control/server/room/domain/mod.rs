//! Room for a start: the servers of a machine share its memory, those of a limit its places, and an empty
//! server goes to sleep when another one needs what it holds.

mod admission;
mod limit;
mod plan;
mod refusal;
mod swap;

pub use admission::{Capacity, Decision, Holding, Member, decide};
pub use limit::{Limit, LimitRepository};
pub use plan::{Grounds, Plan, Site, Target, occupied, plan};
pub use refusal::{Holder, Reason, Refusal};
pub use swap::{Swap, SwapStage};
