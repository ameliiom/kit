//! Comforts earned in Skills' trees, read with no code tie to Skills: an unlocked node gives the
//! player a vanilla tag (`<mod>.<comfort>` or `<mod>.<comfort>.<n>`) that the mod reads. Without
//! Skills, each mod's server setting `all_comforts` ([`ALL`], one shared label) opens them all.
use super::setting::Toggle;
use mod_api::{Host, PlayerRef};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// Every comfort without Skills; off unless switched on. Label `kit.config.all_comforts`.
pub const ALL: Toggle = Toggle { key: "all_comforts", default: false, label: Some("kit.config.all_comforts") };

/// Whether `mod_id`'s server opens every comfort.
pub fn all(host: &dyn Host, mod_id: &str) -> bool {
    ALL.read(host, mod_id)
}

/// A player's tags (none when they can't be read).
pub fn tags(host: &dyn Host, p: PlayerRef) -> Vec<String> {
    p.entity().tags(host).unwrap_or_default()
}

/// A player's comforts for `mod_id`: `of(their tags, all_comforts)`.
pub fn read<T>(host: &dyn Host, mod_id: &str, p: PlayerRef, of: impl FnOnce(&[String], bool) -> T) -> T {
    of(&tags(host, p), all(host, mod_id))
}

/// Whether `tags` hold `tag`.
pub fn has(tags: &[String], tag: &str) -> bool {
    tags.iter().any(|t| t == tag)
}

/// The largest `<prefix><n>` among `tags` (0 without any), at most `max`.
pub fn best(tags: &[String], prefix: &str, max: usize) -> usize {
    tags.iter().filter_map(|t| t.strip_prefix(prefix)?.parse::<usize>().ok()).max().unwrap_or(0).min(max)
}

/// Whether `tag` is `<prefix><n>` for one of `prefixes` (a level tag a mod reads).
pub fn is_level(tag: &str, prefixes: &[&str]) -> bool {
    prefixes.iter().any(|p| tag.strip_prefix(p).is_some_and(|n| n.parse::<usize>().is_ok()))
}

/// Every `"tag"` a Skills tree file gives (its nodes' tag perks), in order.
pub fn tree_tags(tree: &str) -> Vec<String> {
    tree.split("\"tag\"").skip(1).filter_map(|rest| rest.split('"').nth(1).map(str::to_owned)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn the_biggest_level_wins_within_bounds() {
        assert_eq!(best(&t(&[]), "m.vein.", 64), 0);
        assert_eq!(best(&t(&["m.vein.8", "m.vein.24", "m.timber.256"]), "m.vein.", 64), 24);
        assert_eq!(best(&t(&["m.vein.9999", "m.vein.x", "m.vein.-3"]), "m.vein.", 64), 64);
        assert!(has(&t(&["m.bag"]), "m.bag") && !has(&t(&["m.bags"]), "m.bag"));
        assert!(is_level("m.vein.8", &["m.timber.", "m.vein."]) && !is_level("m.vein.x", &["m.vein."]));
    }

    #[test]
    fn all_comforts_is_off_by_default_with_one_shared_label() {
        assert!(!ALL.of(None) && ALL.of(Some("true")));
        assert_eq!(ALL.spec("hands").label, "kit.config.all_comforts");
        assert_eq!(ALL.spec("hands").key, "all_comforts");
    }

    #[test]
    fn a_tree_file_gives_its_tags() {
        let tree = r#"{"nodes": [{"id": "a", "perks": [{"tag": "m.vein.8"}]}, {"perks": [{"tag": "m.bag"}]}]}"#;
        assert_eq!(tree_tags(tree), ["m.vein.8", "m.bag"]);
    }
}
