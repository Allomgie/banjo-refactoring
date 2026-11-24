//! What a player hands over to the next map.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/handover.md` fills it in
//! its own step (nothing is ported here yet).

/// T34. The player's hand-over (`D_80127040` to `D_80127083`; game state, all zero at boot).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerHandover {
    /// `D_80127040`, `D_80127044`: the wading boots' and the turbo trainers' time left.
    pub boots_time: f32,
    pub trainers_time: f32,
    /// `D_80127048`: the time left of the unlimited eggs.
    pub egg_time: f32,
    /// `D_8012704C`: the transformation the next player starts as \[O1: the byte as stored\].
    pub transformation: u8,
    /// `D_80127068`: the statue state's value (`bs/statue`).
    pub statue_value: f32,
    /// `D_8012706C`: the clockwork Kazooie's value (`ba/bykaz`).
    pub clockwork_value: f32,
    /// `D_80127070`: the talon torpedo's time (`ba/kaztorpedo`; Q-4c6-14).
    pub torpedo_time: f32,
    pub arrival: Arrival, // D_80127074
    /// `D_80127075`: the first person was on when the player left (the free stores it) \[O1\].
    pub first_person_mark: u8,
    /// `D_80127076`: the shoes' mode at the free (`_bashoes_entrypoint_1`) \[O1: group 6's mode\].
    pub shoes_mode: u8,
    /// `D_80127077`: Mumbo's spell runs (`bs/mum/cast`) \[O1\].
    pub mumbo_casting: u8,
    /// `D_80127078`: the egg kind (group 6's `EggKind` as a byte).
    pub egg: u8,
    /// `D_8012707C`: the actor the player rides (`bs/ride`; the setter's argument is unsigned).
    pub ride_actor: i16,
    /// `D_80127080`: the backpack was occupied (`ba/packctrl`) \[O1\].
    pub backpack_occupied: i32,
}

/// How the player arrives in the next map (`D_80127074`) [O2: a newtype; the setters store
/// the literals 1 to 7 and the readers compare 2 and 5].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arrival(pub u8);
impl Arrival {
    /// The game's reset.
    pub const NONE: Self = Self(0);
    /// The free of a controlled player (`func_8009E880`), and the spawn's clockwork switch.
    pub const PLAIN: Self = Self(1);
    /// In shoes, or in a state with the trait 0x40: the spawn turns the player round.
    pub const TURNED: Self = Self(2);
    /// The free in the movement classes 0x12, 0x13, 0x14 and the bee in class 9 (handover.md §4).
    pub const CLASS_18: Self = Self(3);
    pub const BEE_CLASS_9: Self = Self(4);
    /// Read by `ba/data` (form_data); no setter of the game stores it.
    pub const DATA_5: Self = Self(5);
    pub const CLASS_19: Self = Self(6);
    pub const CLASS_20: Self = Self(7);
}
