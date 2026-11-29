//! Blocks outlined as the game outlines the block you aim at: thin, dark, see-through, a hair
//! outside the block.
use mod_api::{WorldDepth, WorldLine};

/// The game's own line style, darker and wider than its aim outline (black at 70%, 3 px) so a
/// group reads as a group.
pub const COLOUR: u32 = 0xB000_0000;
pub const WIDTH: f32 = 3.0;

/// The twelve edges of the block at `p`.
pub fn edges([x, y, z]: [i32; 3]) -> impl Iterator<Item = WorldLine> {
    let (lo, hi) = (-0.002, 1.002);
    let c = move |i: f64, j: f64, k: f64| [f64::from(x) + i, f64::from(y) + j, f64::from(z) + k];
    let corners = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)];
    (0..4).flat_map(move |n| {
        let (a, b) = (corners[n], corners[(n + 1) % 4]);
        [
            WorldLine::new(c(a.0, lo, a.1), c(b.0, lo, b.1), COLOUR, WIDTH, WorldDepth::Tested),
            WorldLine::new(c(a.0, hi, a.1), c(b.0, hi, b.1), COLOUR, WIDTH, WorldDepth::Tested),
            WorldLine::new(c(a.0, lo, a.1), c(a.0, hi, a.1), COLOUR, WIDTH, WorldDepth::Tested),
        ]
    })
}

/// Every block's edges, for one `lines` call.
pub fn lines(blocks: impl IntoIterator<Item = [i32; 3]>) -> Vec<WorldLine> {
    blocks.into_iter().flat_map(edges).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_has_twelve_different_edges_just_outside_it() {
        let lines: Vec<WorldLine> = edges([2, 3, 4]).collect();
        assert_eq!(lines.len(), 12);
        for l in &lines {
            for end in [l.from, l.to] {
                for (v, base) in end.iter().zip([2.0, 3.0, 4.0]) {
                    assert!(*v > base - 0.01 && *v < base + 1.01);
                }
            }
            let length: f64 = (0..3).map(|i| (l.to[i] - l.from[i]).powi(2)).sum::<f64>().sqrt();
            assert!((length - 1.004).abs() < 1e-9, "an edge is one block long");
        }
        let r = |v: f64| (v * 1000.0).round() as i64;
        let mut ends: Vec<_> = lines
            .iter()
            .map(|l| {
                let (a, b) = ([r(l.from[0]), r(l.from[1]), r(l.from[2])], [r(l.to[0]), r(l.to[1]), r(l.to[2])]);
                if a <= b { (a, b) } else { (b, a) }
            })
            .collect();
        ends.sort();
        ends.dedup();
        assert_eq!(ends.len(), 12, "twelve different edges");
        assert_eq!(super::lines([[0, 0, 0], [1, 0, 0]]).len(), 24);
    }
}
