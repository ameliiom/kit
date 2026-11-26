//! How worn an item is.
use mod_api::{ComponentId, Host, ItemResource, Tag};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// Uses left before an item of `kind` breaks (`max_damage - damage`), None when it doesn't wear.
pub fn uses_left(host: &dyn Host, kind: &ItemResource) -> Option<i64> {
    let int = |id: &str| match ComponentId::new(id).and_then(|c| kind.value(host, &c)) {
        Some(Tag::Int(n)) => Some(i64::from(n)),
        _ => None,
    };
    left(int("minecraft:max_damage"), int("minecraft:damage"))
}

/// Uses left from the two components.
pub fn left(max_damage: Option<i64>, damage: Option<i64>) -> Option<i64> {
    max_damage.map(|max| max - damage.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    #[test]
    fn uses_left_are_max_less_damage() {
        assert_eq!(super::left(Some(250), Some(10)), Some(240));
        assert_eq!(super::left(Some(250), None), Some(250));
        assert_eq!(super::left(None, Some(3)), None, "doesn't wear");
    }
}
