//! Sneak means one thing in every mod: "the game's own way, just this once". A comfort that changes a
//! vanilla action (a vein, a felled tree, smelting, harvest by right-click, the tool switch) steps aside
//! while it is held. Read the key, not the pose: the crouch pose is false while flying, swimming or in a
//! low gap, and lags a tick behind the key.
use mod_api::{EntityRef, Host};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// Whether `entity` (a player) holds the sneak key now.
pub fn held(host: &dyn Host, entity: EntityRef) -> bool {
    entity.is_shift_key_down(host) == Some(true)
}
