//! Where players connect to a server.

use voltrs::prelude::*;

/// The address players type to reach a server.
#[model]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PublicAddress {
    /// An IP address or host name; `None` while it is not known, such as when the machine is offline.
    pub host: Option<String>,
    pub port: u16,
    /// Players reach the server through a bridge, whose address stays when the game's machine changes.
    pub bridged: bool,
}
