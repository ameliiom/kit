//! Kit: the code ameliiom's mods share, one copy. Adds nothing to the game by itself.
//!
//! A mod uses it as `crate::kit`: the launcher links the installed Kit mod (`kit = "^0.1"` under
//! the mod's horizon-mod.toml `[dependencies]`); local builds and tests include this source in
//! place (`kit_local`, set by `horizon-mods/.cargo/config.toml`), since two copies of the SDK
//! can't share one cargo build. So no file here names `crate::`; modules reach each other by
//! `super::`.
pub mod comforts;
pub mod gui;
pub mod hud;
pub mod inventory;
pub mod lang;
pub mod light;
pub mod marker;
pub mod near;
pub mod outline;
pub mod players;
pub mod rand;
pub mod rtl;
pub mod setting;
pub mod sneak;
pub mod sync;
pub mod wear;
pub mod world_file;

/// The mod entry the launcher needs (Kit registers nothing); left out where a mod includes this
/// source in place, which has its own.
#[cfg(not(kit_local))]
#[derive(Default)]
pub struct Mod;

#[cfg(not(kit_local))]
#[mod_api::horizon_mod]
impl mod_api::Hooks for Mod {}
