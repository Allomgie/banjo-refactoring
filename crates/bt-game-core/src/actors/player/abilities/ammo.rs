//! The ammunition (`overlays/su/inv.c`).
//!
//! Declared by wave 4c's step K0-D as an empty file; wave 4c's rest of `g6/abilities` ports
//! [`spend_item`] (`suinv_entrypoint_0`), which the movement states call to pay for a move with
//! an item. The original writes the new state through a pointer in two of its four paths and
//! leaves the caller's value in the others: the port keeps the `&mut i32` of the interface (O6).

/// What spending an item asks of the collectibles and the interface: one call of the original
/// each.
pub trait SpendWorld {
    /// `func_800D1C38`. Whether the player has none of an item.
    fn item_is_empty(&mut self, item: i32) -> bool;
    /// `func_800D1A04`. How many of an item the player has.
    fn item_count(&mut self, item: i32) -> i32;
    /// `func_800D1824`. Shows an item's counter.
    fn show_item(&mut self, item: i32);
    /// `func_800FC63C(track, volume)`. Plays a jingle.
    fn play_jingle(&mut self, track: i32, volume: i32);
    /// `func_800D175C`. Adds to an item's count.
    fn add_item(&mut self, item: i32, amount: i32);
}

/// The jingle of a refused spend: the track and its volume.
const REFUSED_JINGLE: (i32, i32) = (0xF, 0x55F0);
/// The state value that says "leave the state as it is".
const KEEP: i32 = -1;

/// Takes `amount` of an item. With none of the item or less than the amount, shows the counter
/// and sounds the refusal, and stores `failure` in `state`; else takes the amount (nothing for
/// 0) and stores `success`. A state of -1 is not stored (`suinv_entrypoint_0`).
#[doc(alias = "suinv_entrypoint_0")]
pub fn spend_item<W: SpendWorld>(
    world: &mut W,
    state: &mut i32,
    failure: i32,
    success: i32,
    item: i32,
    amount: i32,
) {
    if world.item_is_empty(item) || world.item_count(item).wrapping_sub(amount) < 0 {
        world.show_item(item);
        world.play_jingle(REFUSED_JINGLE.0, REFUSED_JINGLE.1);
        if failure != KEEP {
            *state = failure;
        }
    } else {
        if amount != 0 {
            world.add_item(item, amount.wrapping_neg());
        }
        if success != KEEP {
            *state = success;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Items {
        empty: bool,
        count: i32,
        log: Vec<String>,
    }

    impl SpendWorld for Items {
        fn item_is_empty(&mut self, _item: i32) -> bool {
            self.empty
        }
        fn item_count(&mut self, _item: i32) -> i32 {
            self.count
        }
        fn show_item(&mut self, item: i32) {
            self.log.push(format!("show {item}"));
        }
        fn play_jingle(&mut self, track: i32, volume: i32) {
            self.log.push(format!("jingle {track} {volume:#x}"));
        }
        fn add_item(&mut self, item: i32, amount: i32) {
            self.log.push(format!("add {item} {amount}"));
        }
    }

    fn spend(items: &mut Items, failure: i32, success: i32, amount: i32) -> i32 {
        let mut state = 77;
        spend_item(items, &mut state, failure, success, 5, amount);
        state
    }

    #[test]
    fn enough_takes_the_amount_and_stores_the_success_state() {
        let mut items = Items {
            count: 3,
            ..Items::default()
        };
        assert_eq!(spend(&mut items, 1, 2, 3), 2);
        assert_eq!(items.log, ["add 5 -3"]);
    }

    #[test]
    fn one_short_refuses_with_the_counter_and_the_jingle() {
        let mut items = Items {
            count: 2,
            ..Items::default()
        };
        assert_eq!(spend(&mut items, 1, 2, 3), 1);
        assert_eq!(items.log, ["show 5", "jingle 15 0x55f0"]);
    }

    #[test]
    fn an_amount_of_zero_takes_nothing() {
        let mut items = Items::default();
        assert_eq!(spend(&mut items, 1, 2, 0), 2);
        assert!(items.log.is_empty());
    }

    #[test]
    fn an_empty_item_refuses_whatever_the_count() {
        let mut items = Items {
            empty: true,
            count: 9,
            ..Items::default()
        };
        assert_eq!(spend(&mut items, 1, 2, 0), 1);
    }

    #[test]
    fn a_state_of_minus_one_keeps_the_callers_value() {
        let mut items = Items::default();
        assert_eq!(spend(&mut items, -1, -1, 0), 77);
        items.empty = true;
        assert_eq!(spend(&mut items, -1, 4, 0), 77);
    }
}
