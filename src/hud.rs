//! Where a mod's piece of the HUD sits. A mod names a reading side (start or end) and an edge;
//! a right-to-left language mirrors the side. The game's own corner, top right, holds its effect
//! icons and toasts in every language: a mod's own toast goes there too (`GAME`), and no other
//! top piece does (`place` gives it the free corner, top left, in both languages). Pieces in one
//! corner stack: the minimap `take`s the free corner, Team's cards start `below` it.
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

/// The corner the game leaves free at the top: top left in every language. The minimap owns it,
/// and other pieces stack under it (`take`, `below`).
pub const FREE: Corner = Corner { right: false, top: true };

/// The screen corner of a reading side and an edge.
pub fn corner(side: Side, top: bool, rtl: bool) -> Corner {
    Corner { right: (side == Side::End) != rtl, top }
}

/// Where a mod's piece goes: its reading side's corner, but never the game's: a top piece that
/// would land there (Arabic's top start) takes the free corner instead, so the game's effects and
/// toasts never cover it or push it about, and the layout is the same in both languages.
pub fn place(side: Side, top: bool, rtl: bool) -> Corner {
    let at = corner(side, top, rtl);
    if at == GAME { FREE } else { at }
}

/// What the corners hold now: the bottom edge of the pieces drawn in each top corner, and when.
static TAKEN: std::sync::Mutex<[(f32, Option<std::time::Instant>); 2]> = std::sync::Mutex::new([(0.0, None); 2]);
/// A piece not drawn for this long has left its corner (hidden, or its mod is off).
const STALE: std::time::Duration = std::time::Duration::from_millis(250);

/// A piece in top corner `at` ends at `bottom` this frame (GUI pixels from the top). Every frame it
/// is drawn, so a piece that stops drawing frees its room by itself.
pub fn take(at: Corner, bottom: f32) {
    if !at.top {
        return;
    }
    let mut taken = TAKEN.lock().unwrap_or_else(|e| e.into_inner());
    let slot = &mut taken[usize::from(at.right)];
    let now = std::time::Instant::now();
    let fresh = slot.1.is_some_and(|t| now.duration_since(t) < STALE);
    slot.0 = if fresh { slot.0.max(bottom) } else { bottom };
    slot.1 = Some(now);
}

/// Where the next piece in top corner `at` starts: under what another mod drew there (the
/// minimap, for Team's cards), else 0.
pub fn below(at: Corner) -> f32 {
    if !at.top {
        return 0.0;
    }
    let taken = TAKEN.lock().unwrap_or_else(|e| e.into_inner());
    let (bottom, when) = taken[usize::from(at.right)];
    if when.is_some_and(|t| t.elapsed() < STALE) { bottom } else { 0.0 }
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

#[cfg(test)]
mod place_tests {
    use super::*;

    #[test]
    fn no_piece_lands_in_the_game_corner() {
        assert_eq!(place(Side::Start, true, false), FREE);
        assert_eq!(place(Side::Start, true, true), FREE, "Arabic's top start would be the game's corner");
        assert_eq!(place(Side::End, true, false), FREE);
        assert_eq!(place(Side::End, true, true), FREE);
        assert_eq!(place(Side::End, false, false), Corner { right: true, top: false });
    }

    #[test]
    fn pieces_stack_under_what_was_drawn() {
        let right_bottom = Corner { right: true, top: false };
        take(right_bottom, 99.0);
        assert_eq!(below(right_bottom), 0.0, "only the top corners stack");
        take(GAME, 40.0);
        assert_eq!(below(GAME), 40.0);
        take(GAME, 30.0);
        assert_eq!(below(GAME), 40.0, "the lowest piece of this frame counts");
    }
}
