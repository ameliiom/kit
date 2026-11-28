//! One look for a marked place in the world: the game's own locator-bar dot in the marker's
//! colour, the distance centred under it, an icon or a name centred over it. Team's pings and
//! Map's waypoints both draw it, each through its own drawing calls, from this one layout.

/// The game's locator-bar dot (`gui/sprites/hud/locator_bar_dot/default_0`), tinted.
pub const SPRITE: &str = "hud/locator_bar_dot/default_0";
/// The dot's side at size 1, in GUI pixels.
pub const SIZE: f32 = 9.0;
/// A line of text, and the gap between the dot and its text.
pub const LINE: f32 = 9.0;
pub const GAP: f32 = 2.0;
/// An item icon over the dot.
pub const ICON: f32 = 16.0;

/// Where a marker's parts go on screen.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Layout {
    /// The dot, `[x, y, w, h]`.
    pub dot: [f32; 4],
    /// The top of the line under the dot (the distance).
    pub below: f32,
    /// The bottom of what sits over the dot (an icon or a name): draw it ending here.
    pub above: f32,
}

/// The parts of a marker centred on `[x, y]` with a dot `size` across.
pub fn layout([x, y]: [f32; 2], size: f32) -> Layout {
    let half = size / 2.0;
    Layout { dot: [x - half, y - half, size, size], below: y + half + GAP, above: y - half - GAP }
}

/// The left of a text `width` wide centred on `x`, kept whole on a screen `screen` wide.
pub fn centred(x: f32, width: f32, screen: f32) -> f32 {
    (x - width / 2.0).clamp(2.0, (screen - width - 2.0).max(2.0)).round()
}

/// At a screen edge (the place is behind or off screen) the line goes toward the middle: over
/// the dot in the lower half, under it in the upper.
pub fn edge_line(at: Layout, screen_h: f32) -> f32 {
    let y = at.dot[1] + at.dot[3] / 2.0;
    if y > screen_h / 2.0 { at.above - LINE + 1.0 } else { at.below }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_dot_is_centred_and_the_text_clears_it() {
        let at = layout([100.0, 50.0], SIZE);
        assert_eq!(at.dot, [95.5, 45.5, 9.0, 9.0]);
        assert_eq!(at.below, 56.5);
        assert_eq!(at.above, 43.5);
    }

    #[test]
    fn text_stays_on_screen() {
        assert_eq!(centred(1.0, 20.0, 300.0), 2.0);
        assert_eq!(centred(299.0, 20.0, 300.0), 278.0);
        assert_eq!(centred(150.0, 20.0, 300.0), 140.0);
    }

    #[test]
    fn an_edge_line_points_to_the_middle() {
        let low = layout([10.0, 200.0], SIZE);
        assert!(edge_line(low, 240.0) < low.dot[1]);
        let high = layout([10.0, 10.0], SIZE);
        assert_eq!(edge_line(high, 240.0), high.below);
    }
}
