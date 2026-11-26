//! The client's words and items by name.
use mod_api::{ClientHost, Identifier, ItemKey};

/// The player's language's line for `key`, else `fallback`.
pub fn tr(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    host.translate(key).unwrap_or_else(|| fallback.to_owned())
}

/// The item `id` (`minecraft:torch`) as this client knows it, for its icon.
pub fn item_key(host: &dyn ClientHost, id: &str) -> Option<ItemKey> {
    host.item_key(&Identifier::parse(id).ok()?)
}
