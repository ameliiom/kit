//! The game's monster-spawn darkness, the one rule every mod asks.

/// Block light at most this for monsters to spawn (since 1.18: none at all).
pub const MONSTER_BLOCK_MAX: i32 = 0;
/// Sky light at most this, after the time of day and weather took their share.
pub const MONSTER_SKY_MAX: i32 = 7;

/// Whether a spot is dark enough for monsters: no block light, and the sky's light after
/// `sky_darken` (the level's darkening now) at most 7.
pub fn monster_dark(block: i32, sky: i32, sky_darken: i32) -> bool {
    block <= MONSTER_BLOCK_MAX && sky - sky_darken <= MONSTER_SKY_MAX
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dark_is_monster_dark() {
        assert!(monster_dark(0, 0, 0), "a cave");
        assert!(!monster_dark(1, 0, 0), "a torch's light far off");
        assert!(!monster_dark(0, 15, 0), "noon outside");
        assert!(monster_dark(0, 15, 11), "midnight outside");
        assert!(!monster_dark(0, 15, 3), "an evening");
    }
}
