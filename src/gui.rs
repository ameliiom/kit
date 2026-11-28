//! The game's own GUI pieces, as draw ops every mod paints the same way: a sprite as vanilla's
//! `blitSprite` draws it, the tooltip panel (`TooltipRenderUtil`), and the HUD's icon rows
//! (hearts, armour, food) as `Gui` draws them. One look for one meaning: a mob's or a friend's
//! health is always the HUD's heart sprites.
use mod_api::client::hud_layout::Blend;
use mod_api::GuiDraw;

/// One HUD icon's step and size, as the vanilla HUD spaces them (9 px sprites, 8 px apart).
pub const ICON: f32 = 8.0;
/// The game's tooltip sprites span the content plus `BLEED` on every side; their visible edge
/// is `VISIBLE` outside the content.
pub const BLEED: f32 = 12.0;
pub const VISIBLE: f32 = 4.0;
/// Opaque white: a sprite in its own colours.
pub const PLAIN: u32 = 0xFFFF_FFFF;

/// An icon family: full, half and empty (or container) sprites.
pub type Icons = [&'static str; 3];
pub const HEARTS: Icons = ["hud/heart/full", "hud/heart/half", "hud/heart/container"];
pub const HEARTS_HURT: Icons = ["hud/heart/full", "hud/heart/half", "hud/heart/container_blinking"];
pub const WITHERED: Icons = ["hud/heart/withered_full", "hud/heart/withered_half", "hud/heart/container"];
pub const ARMOR: Icons = ["hud/armor_full", "hud/armor_half", "hud/armor_empty"];
pub const FOOD: Icons = ["hud/food_full", "hud/food_half", "hud/food_empty"];

/// A GUI sprite (`hud/heart/full`) over `[x, y, w, h]`, times `tint`.
pub fn sprite(name: &str, [x, y, w, h]: [f32; 4], tint: u32) -> GuiDraw {
    GuiDraw::Sprite {
        sprite: name.to_owned().into(),
        x: x.round() as i32,
        y: y.round() as i32,
        w: w.round() as i32,
        h: h.round() as i32,
        region: None,
        color: tint,
        blend: Blend::Textured,
    }
}

/// The game's tooltip panel around a content rectangle; `tint` colours its background (white
/// keeps it).
pub fn panel([x, y, w, h]: [f32; 4], tint: u32) -> [GuiDraw; 2] {
    let rect = [x - BLEED, y - BLEED, w + 2.0 * BLEED, h + 2.0 * BLEED];
    [sprite("tooltip/background", rect, tint), sprite("tooltip/frame", rect, PLAIN)]
}

/// Which sprites icon `i` of a row shows for `value` halves: the empty one, then the full or
/// half one over it (none when its part of `value` is gone).
pub fn icon(value: i32, i: usize) -> Option<usize> {
    match value - 2 * i as i32 {
        left if left >= 2 => Some(0),
        1 => Some(1),
        _ => None,
    }
}

/// `count` icons for `value` halves (a heart is 2 health), icon `i` at `x(i)`, top `y`.
pub fn icon_row(icons: Icons, value: i32, count: usize, x: impl Fn(usize) -> f32, y: f32) -> Vec<GuiDraw> {
    let mut ops = Vec::with_capacity(count * 2);
    for i in 0..count {
        let at = [x(i), y, ICON + 1.0, ICON + 1.0];
        ops.push(sprite(icons[2], at, PLAIN));
        if let Some(part) = icon(value, i) {
            ops.push(sprite(icons[part], at, PLAIN));
        }
    }
    ops
}

/// A health bar's shape: hearts in all (2 health a heart, as the HUD counts them) and rows of ten,
/// or None when there are more than `max_rows` rows (a boss shows a number instead).
pub fn heart_rows(max_health: f32, max_rows: usize) -> Option<(usize, usize)> {
    let hearts = (max_health.max(0.0) / 2.0).ceil() as usize;
    let rows = hearts.div_ceil(10).max(1);
    (rows <= max_rows).then_some((hearts, rows))
}

/// Health as halves of a heart, a sliver rounded up so a living mob never shows empty.
pub fn halves(health: f32) -> i32 {
    health.max(0.0).ceil() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icons_fill_full_then_half() {
        assert_eq!((0..4).map(|i| icon(5, i)).collect::<Vec<_>>(), vec![Some(0), Some(0), Some(1), None]);
        assert_eq!(icon(0, 0), None);
    }

    #[test]
    fn a_row_draws_an_empty_under_each_filled_icon() {
        // 3 halves over 2 icons: empty + full, empty + half.
        assert_eq!(icon_row(HEARTS, 3, 2, |i| i as f32 * ICON, 0.0).len(), 4);
        assert_eq!(icon_row(HEARTS, 0, 10, |i| i as f32 * ICON, 0.0).len(), 10);
    }

    #[test]
    fn big_mobs_get_more_rows_then_a_number() {
        assert_eq!(heart_rows(20.0, 2), Some((10, 1)));
        assert_eq!(heart_rows(8.0, 2), Some((4, 1)));
        assert_eq!(heart_rows(40.0, 2), Some((20, 2)));
        assert_eq!(heart_rows(100.0, 2), None);
        assert_eq!(heart_rows(0.0, 2), Some((0, 1)));
        assert_eq!(halves(18.1), 19);
    }
}
