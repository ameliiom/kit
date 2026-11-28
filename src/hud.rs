//! Where a mod's piece of the HUD sits. A mod names a reading side (start or end) and an edge;
//! a right-to-left language mirrors the side. The game's own corner, top right, holds its effect
//! icons and toasts in every language, so a piece that lands there starts below them, and a
//! mod's own toast goes there too (`GAME`).
use mod_api::ClientHost;

/// A reading side: the start is the left in English, the right in Arabic.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Side {
    Start,
    End,
}

/// A screen corner.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Corner {
    pub right: bool,
    pub top: bool,
}

/// The game's corner: effect icons and toasts, top right in every language.
pub const GAME: Corner = Corner { right: true, top: true };
/// One row of the game's toasts (advancements, recipes).
pub const TOAST_ROW: f32 = 32.0;
/// One row of effect icons; a harmful effect adds a second row.
pub const EFFECT_ROW: f32 = 25.0;

/// The screen corner of a reading side and an edge.
pub fn corner(side: Side, top: bool, rtl: bool) -> Corner {
    Corner { right: (side == Side::End) != rtl, top }
}

/// How far down a piece in `at` starts so the game's corner stays readable: below the effect
/// rows shown, and below one toast row at least. Anywhere else, nothing.
pub fn clear_top(at: Corner, effects: f32) -> f32 {
    if at == GAME { effects.max(TOAST_ROW) } else { 0.0 }
}

/// The height of the effect icons the game shows now: a row for good effects, two with a harmful one.
pub fn effect_height(host: &dyn ClientHost) -> f32 {
    let read: &dyn mod_api::Host = host;
    let Some(effects) = host.local_player().and_then(|p| read.living(p.entity())).and_then(|l| l.effects(read)) else {
        return 0.0;
    };
    effects.iter().filter(|e| e.show_icon).fold(0.0, |rows: f32, e| {
        let good = e.id.category(read) == Some(mod_api::EffectCategory::Beneficial);
        rows.max(if good { EFFECT_ROW } else { 2.0 * EFFECT_ROW })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arabic_mirrors_the_side_and_the_game_corner_stays() {
        assert_eq!(corner(Side::Start, true, false), Corner { right: false, top: true });
        assert_eq!(corner(Side::Start, true, true), GAME, "Arabic's top start is the game's corner");
        assert_eq!(corner(Side::End, false, true), Corner { right: false, top: false });
    }

    #[test]
    fn only_the_game_corner_is_cleared() {
        assert_eq!(clear_top(GAME, 0.0), TOAST_ROW, "a toast row even with no effects");
        assert_eq!(clear_top(GAME, 2.0 * EFFECT_ROW), 2.0 * EFFECT_ROW);
        assert_eq!(clear_top(Corner { right: false, top: true }, 50.0), 0.0);
        assert_eq!(clear_top(Corner { right: true, top: false }, 50.0), 0.0);
    }
}
