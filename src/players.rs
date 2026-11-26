//! Players on the server, found by who they are.
use mod_api::{PlayerRef, ServerHost};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// The online player with this UUID.
pub fn by_uuid(host: &dyn ServerHost, uuid: u128) -> Option<PlayerRef> {
    host.players().server_players().into_iter().find(|p| p.uuid() == uuid)
}
