//! A cheap random draw for game feel (a taming chance, where an apple falls, a fish's experience),
//! never for anything that must be fair or secret: one xorshift64 stream shared by every mod.
use std::sync::atomic::{AtomicU64, Ordering};

static SEED: AtomicU64 = AtomicU64::new(0x9e37_79b9_7f4a_7c15);

fn step(mut x: u64) -> u64 {
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    x
}

/// The next draw (two threads drawing at once still get different draws).
pub fn draw() -> u64 {
    let mut was = SEED.load(Ordering::Relaxed);
    loop {
        let next = step(was);
        match SEED.compare_exchange_weak(was, next, Ordering::Relaxed, Ordering::Relaxed) {
            Ok(_) => return next,
            Err(now) => was = now,
        }
    }
}

/// True one time in `n` (never for 0).
pub fn one_in(n: u64) -> bool {
    n != 0 && draw().is_multiple_of(n)
}

/// A draw from `0..n` (0 for 0).
pub fn below(n: u64) -> u64 {
    if n == 0 { 0 } else { draw() % n }
}

#[cfg(test)]
mod tests {
    #[test]
    fn draws_spread_and_stay_in_range() {
        let seen: std::collections::BTreeSet<u64> = (0..600).map(|_| super::below(6)).collect();
        assert_eq!(seen, (0..6).collect());
        assert_eq!(super::below(0), 0);
        assert!(!super::one_in(0));
        assert!(super::one_in(1));
    }
}
