//! Items into a player's main inventory as a pickup fills it: onto stacks of the same kind
//! first, then empty slots, hotbar first, each slot asked for no more than its room (a slot asked
//! for more than a stack takes nothing; `PlayerHand` reaches only the hand's slot).
use mod_api::{HostTransaction, ItemPlace, ItemResource, ItemStack, LevelRef, PlayerRef, ServerHost, Transaction};
#[allow(unused_imports)]
use mod_api::prelude::*;

/// The slots to fill in order, each with its room, given the slots that hold something
/// (`held`: slot, and its room when it holds this kind) and a stack's size.
pub fn order(held: &[(u32, Option<u64>)], max: u64) -> Vec<(u32, u64)> {
    let same = held.iter().filter_map(|&(s, room)| Some((s, room?)));
    let empty = (0..36u32).filter(|s| !held.iter().any(|h| h.0 == *s)).map(|s| (s, max));
    same.chain(empty).filter(|&(_, room)| room > 0).collect()
}

/// Puts up to `n` of `kind` into the main inventory in `tx`. How many went in.
pub fn fill(host: &mut dyn ServerHost, tx: &Transaction, p: PlayerRef, kind: &ItemResource, n: u64) -> u64 {
    let max = u64::from(host.max_stack_size(kind.item()).unwrap_or(64));
    let slots = p.inventory_slots(&*host).unwrap_or_default();
    let held: Vec<(u32, Option<u64>)> = slots
        .iter()
        .filter(|(s, st)| *s < 36 && st.count() > 0)
        .map(|(s, st)| (*s, kind.matches(st).then(|| max.saturating_sub(u64::from(st.count())))))
        .collect();
    let mut left = n;
    for (slot, room) in order(&held, max) {
        if left == 0 {
            break;
        }
        let place = ItemPlace::PlayerSlot { player: p.uuid(), slot: slot as i32 };
        left -= u64::from(place.insert(host, tx, kind, left.min(room) as u32)).min(left);
    }
    n - left
}

/// Gives `stacks` to the player, each in its own transaction; what doesn't fit drops at `at`, as
/// it would have. `mod_id` names the mod in the log.
pub fn give(host: &mut dyn ServerHost, mod_id: &str, p: PlayerRef, level: LevelRef, at: [i32; 3], stacks: Vec<ItemStack>) {
    for stack in stacks.into_iter().filter(|s| s.count() > 0) {
        let kind = ItemResource::of(&stack);
        let want = u64::from(stack.count());
        let given = host.transaction(|host, tx| Ok::<u64, ()>(fill(host, tx, p, &kind, want))).unwrap_or(0);
        if given < want
            && let Some(rest) = kind.to_stack((want - given) as u32)
            && let Err(e) = level.pop_resource(host, at, rest)
        {
            eprintln!("[{mod_id}] dropping what didn't fit at {at:?}: {e:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks_of_the_kind_first_then_empty_slots_hotbar_first() {
        // Slot 3 holds 60 of the kind (room 4), slot 5 is full of it, slot 0 holds another kind.
        let held = [(0, None), (3, Some(4)), (5, Some(0))];
        let order = order(&held, 64);
        assert_eq!(&order[..3], &[(3, 4), (1, 64), (2, 64)]);
        assert!(!order.iter().any(|(s, _)| [0, 5].contains(s)));
        assert_eq!(order.len(), 1 + 36 - 3);
    }
}
