//! Where a server lives and where else copies of its data are. A home has an epoch, which grows each time the
//! server changes machines: an agent that was away tells by it that the server went on without it.

use async_trait::async_trait;
use voltrs::Result;

/// The epoch of a server that never moved.
pub const FIRST_EPOCH: u64 = 1;
/// How often a server people play on is copied, unless its owner says otherwise.
pub const DEFAULT_COPY_MINUTES: u32 = 15;

/// The times between copies an owner can choose from; 0 for none.
pub const COPY_MINUTES: [u32; 5] = [0, 5, 15, 30, 60];

/// What is known of a server's home beyond the machine in its settings. Times are Unix milliseconds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HomeRecord {
    pub server_id: String,
    pub epoch: u64,
    /// The machine that still holds the server's data while it is on its way to the one in the settings.
    pub origin: Option<String>,
    /// When its files last changed, as far as Demand can tell.
    pub changed_at: i64,
    /// The time of the copy it went on from when its machine was gone; 0 when it never did.
    pub resumed_at: i64,
    /// Whether it may go on from an older copy without asking.
    pub resume_alone: bool,
    /// Minutes between copies while people play; 0 for none.
    pub copy_minutes: u32,
}

impl HomeRecord {
    pub fn new(server_id: &str) -> Self {
        Self {
            server_id: server_id.to_owned(),
            epoch: FIRST_EPOCH,
            origin: None,
            changed_at: 0,
            resumed_at: 0,
            resume_alone: false,
            copy_minutes: DEFAULT_COPY_MINUTES,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKind {
    /// A copy of one moment the server can go on from.
    Spare,
    /// The data on the machine the server is leaving; a spare as soon as the server runs at its new home.
    Leaving,
    /// Data newer than what the server went on from, on a machine that was gone; the owner decides about it.
    Aside,
}

impl CopyKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Spare => "spare",
            Self::Leaving => "leaving",
            Self::Aside => "aside",
        }
    }

    pub fn parse(text: &str) -> Self {
        match text {
            "aside" => Self::Aside,
            "leaving" => Self::Leaving,
            _ => Self::Spare,
        }
    }
}

/// A server's data on a machine it does not run on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerCopy {
    pub server_id: String,
    pub machine_id: String,
    pub kind: CopyKind,
    /// The moment the copy shows, Unix milliseconds; 0 for one that only saves sending files again.
    pub taken_at: i64,
    pub bytes: u64,
    /// Made while the server was stopped, so nothing in it is torn.
    pub at_rest: bool,
}

impl ServerCopy {
    /// Whether a server can go on from it.
    pub fn usable(&self) -> bool {
        self.kind != CopyKind::Aside && self.taken_at > 0
    }

    /// Whether it holds everything the server had: nothing changed after it was made.
    pub fn complete(&self, home: &HomeRecord) -> bool {
        self.usable() && self.at_rest && self.taken_at > home.changed_at
    }
}

/// Whether a server someone plays on needs a new copy at `now`.
pub fn due(home: &HomeRecord, copies: &[ServerCopy], now: i64) -> bool {
    let last = copies.iter().filter(|copy| copy.usable()).map(|copy| copy.taken_at).max().unwrap_or(0);
    home.copy_minutes > 0 && now - last >= i64::from(home.copy_minutes) * 60_000
}

/// The copy a server would go on from.
pub fn newest(copies: Vec<ServerCopy>) -> Option<ServerCopy> {
    copies.into_iter().filter(ServerCopy::usable).max_by_key(|copy| copy.taken_at)
}

/// The copies that may go, so that `keep` of the newest stay. Data set aside is never among them.
pub fn surplus(mut copies: Vec<ServerCopy>, keep: usize) -> Vec<ServerCopy> {
    copies.retain(|copy| copy.kind == CopyKind::Spare);
    copies.sort_by_key(|copy| std::cmp::Reverse(copy.taken_at));
    copies.split_off(keep.min(copies.len()))
}

#[async_trait]
pub trait HomeRepository: Send + Sync {
    async fn get(&self, server_id: &str) -> Result<HomeRecord>;
    /// Raises the server's epoch and returns the new one.
    async fn next_epoch(&self, server_id: &str) -> Result<u64>;
    async fn set_origin(&self, server_id: &str, origin: Option<&str>) -> Result<()>;
    async fn set_changed(&self, server_id: &str, at: i64) -> Result<()>;
    async fn set_resumed(&self, server_id: &str, at: i64) -> Result<()>;
    async fn set_preferences(&self, server_id: &str, resume_alone: bool, copy_minutes: u32) -> Result<()>;
    /// Servers whose data is still on `machine_id` while they are on their way elsewhere.
    async fn leaving(&self, machine_id: &str) -> Result<Vec<HomeRecord>>;
    async fn copies(&self, server_id: &str) -> Result<Vec<ServerCopy>>;
    async fn copies_on(&self, machine_id: &str) -> Result<Vec<ServerCopy>>;
    /// Stores a copy in the place of the one of its kind on that machine; a spare also of one that was leaving.
    async fn keep(&self, copy: &ServerCopy) -> Result<()>;
    async fn drop_copy(&self, server_id: &str, machine_id: &str, kind: CopyKind) -> Result<()>;
    async fn forget_server(&self, server_id: &str) -> Result<()>;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn copy(kind: CopyKind, taken_at: i64) -> ServerCopy {
        ServerCopy { server_id: "s".into(), machine_id: taken_at.to_string(), kind, taken_at, bytes: 1, at_rest: true }
    }

    #[test]
    fn data_set_aside_is_never_surplus() {
        let copies = vec![copy(CopyKind::Aside, 1), copy(CopyKind::Spare, 2), copy(CopyKind::Spare, 9)];
        assert_eq!(surplus(copies.clone(), 1), [copy(CopyKind::Spare, 2)]);
        assert!(surplus(copies, 5).is_empty());
    }

    #[test]
    fn a_copy_is_complete_only_when_nothing_changed_after_it() {
        let home = HomeRecord { changed_at: 100, ..HomeRecord::new("s") };
        assert!(copy(CopyKind::Spare, 101).complete(&home));
        assert!(!copy(CopyKind::Spare, 100).complete(&home));
        assert!(!ServerCopy { at_rest: false, ..copy(CopyKind::Spare, 200) }.complete(&home));
        assert!(!copy(CopyKind::Aside, 200).usable());
    }

    #[test]
    fn a_copy_is_due_only_after_its_minutes_and_never_when_turned_off() {
        let home = HomeRecord::new("s");
        let minutes = |minutes: i64| 1 + minutes * 60_000;
        assert!(due(&home, &[], minutes(15)));
        assert!(!due(&home, &[copy(CopyKind::Spare, 1)], minutes(14)));
        assert!(due(&home, &[copy(CopyKind::Spare, 1), copy(CopyKind::Aside, minutes(14))], minutes(15)));
        assert!(!due(&HomeRecord { copy_minutes: 0, ..home }, &[], minutes(99)));
    }
}
