//! The screen transition overlay: what one transition object does.
//!
//! Ported from `overlays/gc/transitionDll.c` (decomp `dd255b2`). The objects
//! themselves, their pool and the questions the rest of the game asks of the
//! main transition are in [`super::transition_objects`]; this module holds
//! the behaviour of one object: the start of a transition of some kind, the
//! per-frame update that advances it to the next kind, the descriptor lookups
//! and the state queries.
//!
//! # What a transition is
//!
//! A transition object ([`Transition`], 0x34 bytes in the original) is in one
//! of a few kinds ([`kind`]): idle, a model held on the screen, a model that
//! zooms in or out (with an animation controller that drives its pose), a
//! full-screen fade to or from black, and a white flash. A kind is started
//! from a descriptor ([`TransitionDescriptor`], 0x14 bytes of the overlay's
//! data): the kind, the kind to go on with when the time is up, the duration,
//! the model, the animation and the scale of the zoom. The per-map table
//! ([`MapTransitions`]) names the descriptor that is the map's entry
//! transition and the one that is its exit transition.
//!
//! # Ported functions
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_gctransitionDll` | [`find_descriptor`] |
//! | `func_8080004C_gctransitionDll` | [`find_map_transitions`] |
//! | `func_808000D8_gctransitionDll` | [`Transition::start`] |
//! | `gctransitionDll_entrypoint_1` | [`Transition::start_entry_transition`] |
//! | `gctransitionDll_entrypoint_2` | [`Transition::is_idle`] |
//! | `gctransitionDll_entrypoint_3` | [`Transition::is_active`] |
//! | `gctransitionDll_entrypoint_4` | [`Transition::covers_screen`] |
//! | `gctransitionDll_entrypoint_5` | [`Transition::start_idle`] |
//! | `gctransitionDll_entrypoint_6` | [`Transition::start_exit_transition`] |
//! | `gctransitionDll_entrypoint_7` | [`Transition::start_listed_transition`] |
//! | `gctransitionDll_entrypoint_8` | [`Transition::init`] |
//! | `gctransitionDll_entrypoint_9` | [`Transition::update`] |
//!
//! # Equivalence decisions
//!
//! - **The tables are arguments.** The descriptors, the list that
//!   `func_808000D8` indexes (the original's `D_80800EA4_gctransitionDll`) and
//!   the per-map table are initialised data of the overlay, that is ROM
//!   content (R-1.10): the functions take them as slices
//!   ([`TransitionData`]) and the repository holds none of their values.
//!   The descriptor table ends with an entry whose id is 0, the per-map table
//!   with an entry whose map is 0; the lookups need that entry in their slice.
//! - **A descriptor that is not found.** `entrypoint_1` and `entrypoint_6`
//!   read the kind of the descriptor they looked up without testing it. A
//!   table that lacks the descriptor makes the original read from address 1
//!   and stop; the port panics. The overlay's own tables name only
//!   descriptors that exist (category A, checked by the specification, whose
//!   per-map table names descriptors of its table).
//! - **The start frees the object.** Starting the idle kind on an object that
//!   is not new releases it from the pool (`func_800C9214`). The overlay
//!   function cannot do that for the pool that owns it, so [`Transition::start`]
//!   and its wrappers return [`Fate::Release`] and the caller (the pool, or
//!   the test) releases the object. In the original the release happens
//!   inside the call, before the update's last statement increments the
//!   object's counter of an object it has just released (a write into a freed
//!   block that no code reads); the port finishes the update first and the
//!   pool releases afterwards, which is the same for every observer.
//! - **Handles.** The animation controllers belong to the animation module
//!   (`bt_render::animation`, not ported yet). A controller is an opaque
//!   32-bit handle here, 0 for none, and everything that is done with one
//!   goes through [`TransitionEnvironment`].
//! - **The environment.** The original calls into the animation controller,
//!   the music tracks, the world, the video interface and the clocks; those
//!   are unported or belong to `bt_platform`, so they are the methods of
//!   [`TransitionEnvironment`], called where and in the order the original
//!   calls them. The music functions of `bt_audio::music::tracks` are among
//!   them: running them for real needs a whole track manager that no case of
//!   this module sets up.
//! - **The 0x1D byte.** `Transition::init` stores the low byte of
//!   `func_800E6A00` (`bt_assets::anim::AnimationSettings::default_mode_flag`),
//!   which runs for real.
//!
//! # Not ported here
//!
//! The draw (`gctransitionDll_entrypoint_0`) and the pane scale it uses
//! (`func_80800098_gctransitionDll`): see the module doc of [`super`] for
//! what is deferred and why.

use bt_assets::anim::AnimationSettings;

/// The kinds of a transition (the byte at +0x1C of the object).
///
/// The names say what the draw shows. Other values occur in no table of the
/// build; the functions treat them like an unknown kind (the update advances
/// them, the draw shows nothing).
pub mod kind {
    /// Nothing is shown.
    pub const IDLE: u8 = 1;
    /// A model is held on the screen (the first of two such kinds).
    pub const MODEL_HOLD: u8 = 2;
    /// A full-screen fade from the fade colour (opaque to clear).
    pub const FADE_FROM_BLACK: u8 = 3;
    /// A full-screen fade to the fade colour (clear to opaque).
    pub const FADE_TO_BLACK: u8 = 4;
    /// A model that zooms in, driven by an animation controller.
    pub const ZOOM_IN: u8 = 5;
    /// A model that zooms out, driven by an animation controller.
    pub const ZOOM_OUT: u8 = 6;
    /// A model is held on the screen (the second of two such kinds).
    pub const MODEL_HOLD_AFTER_ZOOM: u8 = 7;
    /// A white flash that holds for half the time and then fades.
    pub const FLASH: u8 = 8;
    /// A fade to white.
    pub const FADE_TO_WHITE: u8 = 9;
}

/// The model the held kinds show: for [`kind::MODEL_HOLD`].
pub const MODEL_HOLD_ASSET: i32 = 0xB45;
/// The model the held kinds show: for [`kind::MODEL_HOLD_AFTER_ZOOM`].
pub const MODEL_HOLD_AFTER_ZOOM_ASSET: i32 = 0xB46;

/// The track the zoom in fades its music on.
const ZOOM_IN_TRACK: u32 = 0x1D;
/// The track the zoom out fades its music on.
const ZOOM_OUT_TRACK: u32 = 0x1E;
/// The descriptor id of the zoom out that plays a sound of the audio list
/// instead of a music track.
const SOUND_ZOOM_DESCRIPTOR: u8 = 0xA;
/// The index in the audio list of the sound that zoom plays.
const SOUND_ZOOM_SOUND: i32 = 1;
/// The step of the music fade, in the unit of `fade_track`.
const MUSIC_FADE_STEP: i32 = 0x3E8;
/// The delay of the zoom in's music fade (0x3ECCCCCD as a float).
const ZOOM_IN_FADE_DELAY: f32 = f32::from_bits(0x3ECC_CCCD);
/// The delay of the zoom out's music fade (0x3E4CCCCD as a float).
const ZOOM_OUT_FADE_DELAY: f32 = f32::from_bits(0x3E4C_CCCD);
/// Where in its animation a controller starts for the kinds that do not
/// hide the world (0x3E800000 as a float).
const CONTROLLER_START_TIMER: f32 = 0.25;
/// The playback type every transition's controller gets.
const CONTROLLER_PLAYBACK_TYPE: i32 = 1;
/// How far a zoom turns the model between two of its kinds, in degrees.
const ZOOM_TURN: f32 = 90.0;
/// The turn at which the rotation is wrapped.
const FULL_TURN: f32 = 360.0;

/// A descriptor of a transition: 0x14 bytes of the overlay's data, which
/// [`Transition::start`] copies into the object.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct TransitionDescriptor {
    /// The id the descriptor is looked up by; 0 ends the table and, in an
    /// object, says there is no descriptor.
    pub id: u8,
    /// The kind it starts ([`kind`]).
    pub kind: u8,
    /// The kind it goes on with when its time is up.
    pub next_kind: u8,
    /// The byte after the kinds, which the copy carries along.
    pub padding: u8,
    /// How long it lasts, in seconds.
    pub duration: f32,
    /// The model it shows (0 for none).
    pub model_asset: i32,
    /// The animation of its controller (0 for no controller).
    pub animation: i32,
    /// The size of the zoom's model (for the zoom kinds).
    pub scale: f32,
}

/// One entry of the per-map table: 4 bytes of the overlay's data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct MapTransitions {
    /// The map; 0 ends the table.
    pub map: u16,
    /// The id of the descriptor that is the map's entry transition.
    pub entry_id: u8,
    /// The id of the descriptor that is the map's exit transition.
    pub exit_id: u8,
}

/// The tables of the overlay, which are ROM content (R-1.10).
#[derive(Debug, Clone, Copy)]
pub struct TransitionData<'a> {
    /// The descriptors, ended by an entry with the id 0
    /// (`D_80800CB0_gctransitionDll`).
    pub descriptors: &'a [TransitionDescriptor],
    /// The descriptors that [`Transition::start_listed_transition`] indexes
    /// (`D_80800EA4_gctransitionDll`).
    pub listed: &'a [TransitionDescriptor],
    /// The per-map table, ended by an entry with the map 0
    /// (`D_8080105C_gctransitionDll`).
    pub maps: &'a [MapTransitions],
}

/// What the caller of a start or an update has to do with the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use]
pub enum Fate {
    /// The object stays in the pool.
    Keep,
    /// The object asked to be released from the pool (`func_800C9214`).
    Release,
}

/// What the overlay asks of the rest of the game. The methods stand for
/// functions of other modules; they name the originals and, where those are
/// ported, the Rust item.
pub trait TransitionEnvironment {
    /// The id of the current map: the original's `func_800EA05C`.
    fn current_map(&mut self) -> i32;

    /// The time step in seconds: the original's `func_800D8FF8`
    /// (`bt_core::time`).
    fn frame_delta(&mut self) -> f32;

    /// The time step of the intro's own clock: the original's
    /// `_glintrosyncDll_entrypoint_5`.
    fn intro_sync_delta(&mut self) -> f32;

    /// Makes an animation controller: the original's `func_8008AD80`.
    /// Returns its handle, 0 if there is none.
    fn new_animation_controller(&mut self, kind: i32) -> u32;

    /// Frees a controller: the original's `func_8008ADBC`.
    fn free_animation_controller(&mut self, controller: u32);

    /// The original's `anctrl_reset`.
    fn reset_animation_controller(&mut self, controller: u32);

    /// Selects the animation: the original's `anctrl_setIndex`.
    fn set_controller_animation(&mut self, controller: u32, animation: i32);

    /// Sets the duration of the animation in seconds: the original's
    /// `anctrl_setDuration`.
    fn set_controller_duration(&mut self, controller: u32, duration: f32);

    /// Sets the playback type: the original's `anctrl_setPlaybackType`.
    fn set_controller_playback_type(&mut self, controller: u32, playback_type: i32);

    /// The original's `func_8008B188` (a flag of the controller whose
    /// meaning the callers do not show).
    fn set_controller_flag(&mut self, controller: u32, flag: i32);

    /// Sets the position in the animation as a fraction of it: the
    /// original's `func_8008B10C`.
    fn set_controller_timer(&mut self, controller: u32, timer: f32);

    /// The original's `anctrl_start`.
    fn start_controller(&mut self, controller: u32);

    /// Steps the controller by a frame: the original's `func_8008ADE4`.
    fn update_controller(&mut self, controller: u32);

    /// Whether the animation has stopped: the original's `anctrl_isStopped`.
    fn controller_is_stopped(&mut self, controller: u32) -> bool;

    /// Locks or unlocks the player's control: the original's
    /// `func_80090684`.
    fn set_player_control_locked(&mut self, locked: bool);

    /// Switches the world's update on or off: the original's
    /// `func_800EA334`.
    fn set_world_update_enabled(&mut self, enabled: bool);

    /// Switches the world's drawing on or off: the original's
    /// `func_800EA34C`.
    fn set_world_draw_enabled(&mut self, enabled: bool);

    /// Runs one tick of the world: the original's `func_800EA170`.
    fn run_world_tick(&mut self);

    /// Blanks or unblanks the video output: the original's `osViBlack`.
    fn set_screen_blank(&mut self, blank: bool);

    /// Starts a music track if its slot is free: the original's
    /// `func_800FC6B0` (`bt_audio::music::tracks::TrackManager::start_track_if_free`).
    fn start_track_if_free(&mut self, track: u32);

    /// Fades a track: the original's `func_800FCB54`
    /// (`TrackManager::fade_track`).
    fn fade_track(&mut self, track: i32, volume: i32, step: i32, delay: f32);

    /// Stops a track when its volume is at zero: the original's
    /// `func_800FCA90` (`TrackManager::stop_track_at_zero`).
    fn stop_track_at_zero(&mut self, track: u32);

    /// Resets the track's pairs: the original's `func_800FC8EC`
    /// (`TrackManager::reset_pairs`).
    fn reset_track_pairs(&mut self, track: i32);

    /// Plays a sound of the audio list: the original's
    /// `_gcaudiolist_entrypoint_0`.
    fn play_listed_sound(&mut self, index: i32);

    /// The original's `heap_free` of an object's block, called when the pool
    /// releases it, with the object as the block last held it (the original
    /// does not change a freed block). Nothing is to be done in a game; the
    /// tests record which blocks are freed, in what order and with what
    /// contents.
    fn free_block(&mut self, block: usize, last_contents: &Transition);
}

/// The object of a transition (0x34 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Transition {
    /// The id the pool finds it by (+0x00); id 4 is the main transition.
    pub id: i32,
    /// How many times it has been drawn since the last start (+0x04).
    pub frames: i32,
    /// The descriptor of the running kind (+0x08, 0x14 bytes). Its `id` is 0
    /// when the kind was started without a descriptor.
    pub descriptor: TransitionDescriptor,
    /// The running kind (+0x1C), see [`kind`].
    pub kind: u8,
    /// Whether the time step comes from the intro's clock (+0x1D).
    pub use_intro_clock: u8,
    /// The model the draw shows (+0x20).
    pub model_asset: i32,
    /// The turn of the zoom's model in degrees (+0x24).
    pub rotation: f32,
    /// The time since the start in seconds (+0x28).
    pub time: f32,
    /// The handle of the animation controller (+0x2C), 0 for none.
    pub controller: u32,
    /// How many updates have run since the start (+0x30).
    pub phase: u32,
}

/// Finds the descriptor with the given id.
///
/// The table ends with an entry whose id is 0; an id that no entry has,
/// including 0, finds nothing.
#[doc(alias = "func_80800000_gctransitionDll")]
pub fn find_descriptor(
    descriptors: &[TransitionDescriptor],
    id: i32,
) -> Option<&TransitionDescriptor> {
    for entry in descriptors {
        if entry.id == 0 {
            return None;
        }
        if id == i32::from(entry.id) {
            return Some(entry);
        }
    }
    None
}

/// Finds the entry of the per-map table for a map. A map that the table does
/// not name gets the entry that ends the table, whose transitions are the
/// default.
///
/// # Panics
///
/// If the table has no entry that ends it.
#[doc(alias = "func_8080004C_gctransitionDll")]
pub fn find_map_transitions(maps: &[MapTransitions], map: u32) -> &MapTransitions {
    for entry in maps {
        if entry.map == 0 {
            return entry;
        }
        if u32::from(entry.map) == map {
            return entry;
        }
    }
    panic!("the per-map table of the transitions has no entry that ends it");
}

impl Transition {
    /// A new object as the pool makes it: zeroed.
    pub fn zeroed() -> Transition {
        Transition::default()
    }

    /// Initialises a new object with its id and starts the idle kind.
    ///
    /// The original's `heap_alloc` and `bzero` come before it, in the pool.
    #[doc(alias = "gctransitionDll_entrypoint_8")]
    pub fn init(
        &mut self,
        id: i32,
        settings: &AnimationSettings,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        self.descriptor.id = 0;
        self.model_asset = 0;
        self.id = id;
        self.kind = 0;
        self.rotation = 0.0;
        self.use_intro_clock = settings.default_mode_flag() as u8;
        self.start(kind::IDLE.into(), None, env)
    }

    /// Starts a transition of the given kind, from a descriptor or without
    /// one.
    ///
    /// Frees the controller of the transition that was running, takes the
    /// descriptor over, makes and starts a controller if the descriptor has
    /// an animation, fades the music of the zoom kinds, and sets the kind.
    /// Starting the idle kind on an object that is not new asks for its
    /// release and changes nothing more.
    #[doc(alias = "func_808000D8_gctransitionDll")]
    pub fn start(
        &mut self,
        kind: i32,
        entry: Option<&TransitionDescriptor>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        if self.controller != 0 {
            env.free_animation_controller(self.controller);
            self.controller = 0;
        }
        self.frames = 0;
        self.time = 0.0;
        match entry {
            Some(entry) => self.descriptor = *entry,
            None => self.descriptor.id = 0,
        }
        if kind == i32::from(self::kind::MODEL_HOLD) {
            self.model_asset = MODEL_HOLD_ASSET;
        } else if kind == i32::from(self::kind::MODEL_HOLD_AFTER_ZOOM) {
            self.model_asset = MODEL_HOLD_AFTER_ZOOM_ASSET;
        } else if let Some(entry) = entry
            && entry.model_asset != 0
        {
            self.model_asset = entry.model_asset;
        }
        if let Some(entry) = entry
            && entry.animation != 0
        {
            self.controller = env.new_animation_controller(0);
            env.reset_animation_controller(self.controller);
            env.set_controller_animation(self.controller, entry.animation);
            env.set_controller_duration(self.controller, entry.duration);
            env.set_controller_playback_type(self.controller, CONTROLLER_PLAYBACK_TYPE);
            if kind == i32::from(self::kind::ZOOM_OUT) {
                env.set_controller_flag(self.controller, 0);
                env.set_player_control_locked(true);
                env.set_world_update_enabled(false);
            } else {
                env.set_screen_blank(true);
                env.set_controller_timer(self.controller, CONTROLLER_START_TIMER);
            }
            env.start_controller(self.controller);
        }
        if kind == i32::from(self::kind::ZOOM_IN) {
            Self::fade_music(env, ZOOM_IN_TRACK, ZOOM_IN_FADE_DELAY);
        } else if kind == i32::from(self::kind::ZOOM_OUT) {
            if self.descriptor.id == SOUND_ZOOM_DESCRIPTOR {
                env.play_listed_sound(SOUND_ZOOM_SOUND);
            } else {
                Self::fade_music(env, ZOOM_OUT_TRACK, ZOOM_OUT_FADE_DELAY);
            }
        } else if kind == i32::from(self::kind::IDLE) && self.kind != 0 {
            return Fate::Release;
        }
        self.phase = 0;
        self.kind = kind as u8;
        Fate::Keep
    }

    /// The music of a zoom: the track starts if it is free, fades to
    /// nothing, stops when it is silent and gets its pairs reset.
    fn fade_music(env: &mut impl TransitionEnvironment, track: u32, delay: f32) {
        env.start_track_if_free(track);
        env.fade_track(track as i32, 0, MUSIC_FADE_STEP, delay);
        env.stop_track_at_zero(track);
        env.reset_track_pairs(track as i32);
    }

    /// Starts the entry transition of the current map.
    ///
    /// # Panics
    ///
    /// If the per-map table names a descriptor that the table lacks.
    #[doc(alias = "gctransitionDll_entrypoint_1")]
    pub fn start_entry_transition(
        &mut self,
        data: &TransitionData<'_>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let map = env.current_map() as u32;
        let id = data.maps_entry(map).entry_id;
        let entry = find_descriptor(data.descriptors, i32::from(id))
            .expect("the per-map table names a descriptor that exists");
        self.start(i32::from(entry.kind), Some(entry), env)
    }

    /// Whether the transition is idle.
    #[doc(alias = "gctransitionDll_entrypoint_2")]
    pub fn is_idle(&self) -> bool {
        self.kind == kind::IDLE
    }

    /// Whether the transition is running something other than idle.
    #[doc(alias = "gctransitionDll_entrypoint_3")]
    pub fn is_active(&self) -> bool {
        self.kind != kind::IDLE
    }

    /// Whether the transition hides the world: a fade to black, the zooms
    /// and the fade to white always, the held models for their first frames.
    #[doc(alias = "gctransitionDll_entrypoint_4")]
    pub fn covers_screen(&self) -> bool {
        self.kind == kind::FADE_TO_BLACK
            || (self.kind == kind::MODEL_HOLD && self.frames < 2)
            || self.kind == kind::ZOOM_OUT
            || self.kind == kind::FADE_TO_WHITE
            || (self.kind == kind::MODEL_HOLD_AFTER_ZOOM && self.frames < 2)
    }

    /// Starts the idle kind.
    #[doc(alias = "gctransitionDll_entrypoint_5")]
    pub fn start_idle(&mut self, env: &mut impl TransitionEnvironment) -> Fate {
        self.start(kind::IDLE.into(), None, env)
    }

    /// Starts the exit transition of the current map.
    ///
    /// # Panics
    ///
    /// If the per-map table names a descriptor that the table lacks.
    #[doc(alias = "gctransitionDll_entrypoint_6")]
    pub fn start_exit_transition(
        &mut self,
        data: &TransitionData<'_>,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let map = env.current_map() as u32;
        let id = data.maps_entry(map).exit_id;
        let entry = find_descriptor(data.descriptors, i32::from(id))
            .expect("the per-map table names a descriptor that exists");
        self.start(i32::from(entry.kind), Some(entry), env)
    }

    /// Starts the transition that is `index` in the list of descriptors.
    ///
    /// # Panics
    ///
    /// If the list has no such descriptor.
    #[doc(alias = "gctransitionDll_entrypoint_7")]
    pub fn start_listed_transition(
        &mut self,
        data: &TransitionData<'_>,
        index: i32,
        env: &mut impl TransitionEnvironment,
    ) -> Fate {
        let entry = usize::try_from(index)
            .ok()
            .and_then(|index| data.listed.get(index))
            .expect("the index names a descriptor of the list");
        self.start(i32::from(entry.kind), Some(entry), env)
    }

    /// Advances the transition by a frame.
    ///
    /// A transition with a descriptor adds the time step to its time (a
    /// controller drives it instead during its first phases, see below) and,
    /// when the time is up or the controller has stopped, goes on to the
    /// descriptor's next kind. The zooms turn their model by a quarter turn
    /// at that point. With a controller, the phases of the first updates
    /// switch the world's update and drawing off and the video output on.
    #[doc(alias = "gctransitionDll_entrypoint_9")]
    pub fn update(&mut self, env: &mut impl TransitionEnvironment) -> Fate {
        let mut fate = Fate::Keep;
        let delta = if self.use_intro_clock != 0 {
            env.intro_sync_delta()
        } else {
            env.frame_delta()
        };
        if self.descriptor.id != 0 {
            if self.controller != 0 {
                env.update_controller(self.controller);
                if self.kind == kind::ZOOM_IN {
                    match self.phase {
                        0 | 3 => {}
                        1 => {
                            env.set_player_control_locked(true);
                            env.set_world_update_enabled(false);
                        }
                        2 => env.set_world_draw_enabled(false),
                        4 => env.set_screen_blank(false),
                        _ => self.time += delta,
                    }
                } else {
                    match self.phase {
                        0 | 1 => {}
                        2 => env.set_world_draw_enabled(false),
                        _ => self.time += delta,
                    }
                }
            } else {
                self.time += delta;
            }
            if self.descriptor.duration < self.time
                || (self.controller != 0 && env.controller_is_stopped(self.controller))
            {
                self.time = self.descriptor.duration;
                if self.kind == kind::ZOOM_IN || self.kind == kind::ZOOM_OUT {
                    self.rotation -= ZOOM_TURN;
                    if self.rotation < -FULL_TURN {
                        self.rotation += FULL_TURN;
                    }
                    if self.rotation > FULL_TURN {
                        self.rotation -= FULL_TURN;
                    }
                }
                fate = self.start(i32::from(self.descriptor.next_kind), None, env);
                if self.controller != 0 {
                    env.run_world_tick();
                }
            }
            self.phase = self.phase.wrapping_add(1);
        }
        fate
    }
}

impl TransitionData<'_> {
    /// The per-map entry for `map`.
    fn maps_entry(&self, map: u32) -> &MapTransitions {
        find_map_transitions(self.maps, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder {
        calls: Vec<String>,
        map: i32,
        controller: u32,
        stopped: bool,
    }

    impl TransitionEnvironment for Recorder {
        fn current_map(&mut self) -> i32 {
            self.map
        }
        fn frame_delta(&mut self) -> f32 {
            0.5
        }
        fn intro_sync_delta(&mut self) -> f32 {
            0.25
        }
        fn new_animation_controller(&mut self, kind: i32) -> u32 {
            self.calls.push(format!("new {kind}"));
            self.controller
        }
        fn free_animation_controller(&mut self, controller: u32) {
            self.calls.push(format!("free {controller}"));
        }
        fn reset_animation_controller(&mut self, _: u32) {
            self.calls.push("reset".into());
        }
        fn set_controller_animation(&mut self, _: u32, animation: i32) {
            self.calls.push(format!("animation {animation}"));
        }
        fn set_controller_duration(&mut self, _: u32, duration: f32) {
            self.calls.push(format!("duration {duration}"));
        }
        fn set_controller_playback_type(&mut self, _: u32, playback_type: i32) {
            self.calls.push(format!("playback {playback_type}"));
        }
        fn set_controller_flag(&mut self, _: u32, flag: i32) {
            self.calls.push(format!("flag {flag}"));
        }
        fn set_controller_timer(&mut self, _: u32, timer: f32) {
            self.calls.push(format!("timer {timer}"));
        }
        fn start_controller(&mut self, _: u32) {
            self.calls.push("start".into());
        }
        fn update_controller(&mut self, _: u32) {
            self.calls.push("update".into());
        }
        fn controller_is_stopped(&mut self, _: u32) -> bool {
            self.stopped
        }
        fn set_player_control_locked(&mut self, locked: bool) {
            self.calls.push(format!("lock {locked}"));
        }
        fn set_world_update_enabled(&mut self, enabled: bool) {
            self.calls.push(format!("world update {enabled}"));
        }
        fn set_world_draw_enabled(&mut self, enabled: bool) {
            self.calls.push(format!("world draw {enabled}"));
        }
        fn run_world_tick(&mut self) {
            self.calls.push("tick".into());
        }
        fn set_screen_blank(&mut self, blank: bool) {
            self.calls.push(format!("blank {blank}"));
        }
        fn start_track_if_free(&mut self, track: u32) {
            self.calls.push(format!("track {track}"));
        }
        fn fade_track(&mut self, track: i32, volume: i32, step: i32, _: f32) {
            self.calls.push(format!("fade {track} {volume} {step}"));
        }
        fn stop_track_at_zero(&mut self, track: u32) {
            self.calls.push(format!("stop {track}"));
        }
        fn reset_track_pairs(&mut self, track: i32) {
            self.calls.push(format!("pairs {track}"));
        }
        fn play_listed_sound(&mut self, index: i32) {
            self.calls.push(format!("sound {index}"));
        }
        fn free_block(&mut self, block: usize, _: &Transition) {
            self.calls.push(format!("block {block}"));
        }
    }

    fn descriptor(id: u8, kind: u8, next_kind: u8, duration: f32) -> TransitionDescriptor {
        TransitionDescriptor {
            id,
            kind,
            next_kind,
            duration,
            ..TransitionDescriptor::default()
        }
    }

    #[test]
    fn descriptors_are_found_until_the_end_entry() {
        let table = [
            descriptor(3, 5, 1, 1.0),
            descriptor(7, 6, 1, 1.0),
            descriptor(0, 0, 0, 0.0),
            descriptor(9, 9, 9, 9.0),
        ];
        assert_eq!(find_descriptor(&table, 7).map(|d| d.kind), Some(6));
        assert_eq!(find_descriptor(&table, 9), None);
        assert_eq!(find_descriptor(&table, 0), None);
        assert_eq!(find_descriptor(&table, 0x103), None);
    }

    #[test]
    fn unknown_maps_get_the_ending_entry() {
        let maps = [
            MapTransitions {
                map: 4,
                entry_id: 1,
                exit_id: 2,
            },
            MapTransitions {
                map: 0,
                entry_id: 5,
                exit_id: 6,
            },
        ];
        assert_eq!(find_map_transitions(&maps, 4).entry_id, 1);
        assert_eq!(find_map_transitions(&maps, 9).exit_id, 6);
    }

    #[test]
    fn a_new_object_starts_idle_and_is_not_released() {
        let mut env = Recorder::default();
        let mut object = Transition::zeroed();
        assert_eq!(
            object.init(4, &AnimationSettings::new(1), &mut env),
            Fate::Keep
        );
        assert_eq!(object.id, 4);
        assert_eq!(object.kind, kind::IDLE);
        assert_eq!(object.use_intro_clock, 1);
        assert!(env.calls.is_empty());
        assert_eq!(object.start_idle(&mut env), Fate::Release);
        assert_eq!(object.kind, kind::IDLE);
    }

    #[test]
    fn a_zoom_in_with_an_animation_runs_its_phases() {
        let mut env = Recorder {
            controller: 77,
            ..Recorder::default()
        };
        let mut object = Transition::zeroed();
        let _ = object.init(4, &AnimationSettings::default(), &mut env);
        let mut zoom = descriptor(3, kind::ZOOM_IN, kind::IDLE, 1.0);
        zoom.animation = 5;
        let _ = object.start(i32::from(zoom.kind), Some(&zoom), &mut env);
        assert_eq!(object.controller, 77);
        assert_eq!(
            env.calls,
            [
                "new 0",
                "reset",
                "animation 5",
                "duration 1",
                "playback 1",
                "blank true",
                "timer 0.25",
                "start",
                "track 29",
                "fade 29 0 1000",
                "stop 29",
                "pairs 29",
            ]
        );
        env.calls.clear();
        for _ in 0..5 {
            assert_eq!(object.update(&mut env), Fate::Keep);
        }
        assert_eq!(object.phase, 5);
        assert_eq!(object.time, 0.0);
        assert_eq!(object.update(&mut env), Fate::Keep);
        assert_eq!(object.time, 0.5);
        assert!(env.calls.contains(&"blank false".to_string()));
    }
}
