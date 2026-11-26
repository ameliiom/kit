//! Who is near: distances, and players within a radius of a spot.

/// The straight-line distance between two points, in blocks.
pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

/// Whether `b` is within `radius` blocks of `a`.
pub fn within(a: [f64; 3], b: [f64; 3], radius: f64) -> bool {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>() <= radius * radius
}

/// The ids of `players` (id, position) within `radius` of `at`, in their order.
pub fn near<K>(players: impl IntoIterator<Item = (K, [f64; 3])>, at: [f64; 3], radius: f64) -> Vec<K> {
    players.into_iter().filter(|(_, pos)| within(at, *pos, radius)).map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn within_the_radius_edge_included() {
        assert_eq!(distance([0.0, 0.0, 0.0], [3.0, 4.0, 0.0]), 5.0);
        assert_eq!(distance([1.0, 2.0, 3.0], [1.0, 2.0, 3.0]), 0.0);
        assert!(within([0.0; 3], [32.0, 0.0, 0.0], 32.0));
        assert!(!within([0.0; 3], [32.0, 0.1, 0.0], 32.0));
        let players = [("a", [1.0, 0.0, 0.0]), ("b", [40.0, 0.0, 0.0]), ("c", [0.0, -20.0, 20.0])];
        assert_eq!(near(players, [0.0; 3], 32.0), ["a", "c"]);
        assert!(near(players, [0.0; 3], 0.0).is_empty());
    }
}
