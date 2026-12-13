//! `subsystems::paths::loader` (TU `gl/spline/Dll.c`, overlay `glsplineDll`): the paths of the map.
//!
//! A path is a chain of node props. A *point node* gives a control point of the path; an *event
//! node* (a prop that carries a time on the path instead of a position) gives a node of the path,
//! sorted by its time. When a map starts, [`build_paths`] reads the map's node props into a table
//! with one entry per prop value, links the entries into chains, drops the event nodes that are
//! on no chain, builds one path (a [`SplinePath`] and its [`PathNode`]s) for every chain and
//! registers it with the root's registry, loads the level's path scripts, marks the paths whose
//! first event starts a B-spline program and makes the seven focus slots. [`free_path_data`]
//! frees all of it again. The scripts are parsed here once per load ([`load_path_programs`]); no
//! other code reads the asset's words.
//!
//! | Original | Rust |
//! |---|---|
//! | `_glsplineDll_entrypoint_0` | [`build_paths`] (with the helpers `read_chain_nodes`, `build_path`, `sort_events`, `path_node_from_prop`, `mark_b_spline_paths`) |
//! | `func_80800C70_glsplineDll` | [`script_asset_for_level`] |
//! | `_glsplineDll_entrypoint_1` | [`free_path_data`] |
//! | `_glsplineDll_entrypoint_2` | [`load_path_programs`] (with the helpers `count_programs`, `program_starts`, `decode_scripts`) |
//! | `func_80800000_glsplineDll` | not ported: it decodes a node prop into fields of the temporary node table that nothing reads |
//!
//! # Original globals
//!
//! - `D_80800FC8_glsplineDll` (the level's script asset, one row per level, the last row the
//!   default) is [`PathLoader::script_assets`], `D_80800FC0_glsplineDll` (the two words a
//!   B-spline program starts with) is [`PathLoader::b_spline_command`]. Both are ROM content that
//!   `bt_game`'s loader reads from the ROM at run time; they are fields of the root's
//!   [`Paths`](super::Paths).
//! - The registry (`D_8012BE70`) is the root's [`PathRegistry`]; the loader writes its intro flag,
//!   its paths, its script fields and its focus slots.
//!
//! # Equivalence decisions
//!
//! - **The handles and the heap** (the paths' and nodes' lists, the node table's block, the index
//!   object of a path) are Rust ownership (D-20): the registry owns its `RegisteredPath`s, the
//!   node table is a local `Vec`, the index object is [`SplinePath::node_ids`]. The original drops
//!   the old lists of a map without freeing them; the port drops the old `Vec`.
//! - **The intro flag** is the animation settings' byte; the original stores the `int` into a
//!   byte of the registry and of every path, and every reader tests it against 0, so the port
//!   keeps `byte != 0` as a `bool`.
//! - **The scripts asset** is parsed into [`PathScripts`] (the command at every word, the
//!   programs) in place of the table of offsets the original keeps; a follower's command index can
//!   stand on any word, so every word is decoded. The count of the first scan sizes nothing in
//!   the port.
//! - **The cache is asked twice** for a level with scripts (the load, then the B-spline marks, which
//!   read the programs' first words through the pointer the cache gives again): the asset's age
//!   is observable, so the port asks again and uses the words it has decoded.
//! - **`func_80800000_glsplineDll` is dropped** (D-21 style: its results fill fields of the
//!   temporary table that no code reads; its callee only computes).
//! - **The event removal's test** is the original's three nested comparisons, reduced: after the
//!   normalisation every `next` is 0 or more, so an event node is removed exactly when no node
//!   leads to it and it leads nowhere.
//!
//! # Glitch candidates (panics with a message of their own, DEVIATIONS rows, reachability unknown)
//!
//! - **G1** a walk of a chain reaches a node id that no prop has (the original reads the
//!   uninitialised fields of its node table): `paths: a chain reaches a node no prop has`.
//! - **G2** the point walk of a chain that ends in an event node goes on through node 0 and reads
//!   beside the table: `paths: a chain ends in an event node, its walk leaves the table`.
//! - **G3** the first event node of a path names a script beyond the recorded programs (the
//!   B-spline test reads beside the table of offsets): `paths: script N is beyond the recorded
//!   programs`.
//! - **G4** the scripts asset ends before its end marker: `paths: the scripts asset ends before
//!   its end marker`.
//! - **G10** the point walk of a chain that goes round through event nodes only never finds its
//!   points (the original does not end): `paths: the walk of a chain goes round through event
//!   nodes only`.
//! - **G6** the table of script assets has no default row (the scan leaves the table):
//!   `paths: the script asset table has no default row`.
//! - **G7** a path of more than 255 points (the original keeps the count in a byte):
//!   `paths: a path of more than 255 points`.
//! - **G8** the scan of the programs records more starts than the first scan counted (the
//!   original writes beside its table of offsets): `paths: more programs recorded than counted`.
//! - **G9** the cache gives no asset for the level's scripts (the original reads through a null
//!   pointer): `paths: the cache has no script asset`; a node prop beyond the node table:
//!   `paths: a node prop beyond the node table`; an event node without a prop:
//!   `paths: an event node has no prop`.

use super::PathState;
use super::node_events::{NodeAction, NodeAnimation, NodeControl, NodeLink};
use super::registry::{PathFocus, PathNode, PathRegistry, SplinePath, register_path};
use super::script::{PathScriptCommand, PathScripts, ScriptProgram, ScriptTiming};
use crate::actors::framework::props::node::{NodeProp, NodePropRef};
use crate::actors::framework::world::AssetRef;
use crate::world::manager::{LevelId, ManagerState};
use bt_assets::cache::AssetData;
use bt_core::math::spline_path::set_subtype;
use bt_core::math::vec3::{ShortVec3, Vec3, short_to_float};

/// One row of the table of script assets (`SplineMapRecord`): the script asset of a level. The
/// last row has level -1 and is the default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScriptAssetRow {
    /// The level the row is for (-1: every other level).
    pub level: i16,
    /// The scripts asset's id (0: the level has none).
    pub asset: i16,
}

/// The loader's state: two tables of ROM content, filled by `bt_game`'s loader at run time.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PathLoader {
    /// `D_80800FC8_glsplineDll`: the script asset of each level, the default row last.
    pub script_assets: Vec<ScriptAssetRow>,
    /// `D_80800FC0_glsplineDll`: the two words (the time word and the opcode word) of the command
    /// a B-spline program starts with.
    pub b_spline_command: [i32; 2],
}

/// What the loader asks of the world besides its state: the map's node props, the intro flag and
/// the asset cache (R-up; a narrow trait of the leaf, which the concrete world forwards).
pub trait PathLoaderServices {
    /// `func_800E6A00`: the animation settings' default mode flag (a byte as an `int`).
    fn default_mode_flag(&mut self) -> i32;
    /// `_gccubeDll_entrypoint_7`: the highest value (placement number) of any prop of the map.
    fn highest_prop_value(&mut self) -> u32;
    /// `_gccubesearch_entrypoint_18`: every node prop of the map with its value (the placement
    /// number), in the cubes' order. The loader uses the props with a value above 0.
    fn all_node_props(&mut self) -> Vec<(NodePropRef, i32)>;
    /// `_gccubesearch_entrypoint_17`: the node prop with a placement number.
    fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef>;
    /// The node prop's block (the original reads it through its pointer).
    fn node_prop(&mut self, prop: NodePropRef) -> NodeProp;
    /// The store of the path's index into the prop's byte +0x0B (the original writes it through
    /// the prop's pointer before it copies the prop).
    fn set_node_path_index(&mut self, prop: NodePropRef, index: u8);
    /// `func_800E9EE8`: removes the node prop with a placement number from the map.
    fn remove_node_by_placement(&mut self, placement: u32);
    /// `func_800D674C`: the cached asset of an id (its age is observable).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// The asset's bytes (the original reads them through the cache's pointer).
    fn asset_data(&mut self, asset: AssetRef) -> AssetData;
}

/// What the loader's functions need of a world: the paths' state, the level and the services.
pub trait PathLoaderWorld: PathState + ManagerState + PathLoaderServices {}

impl<W> PathLoaderWorld for W where W: PathState + ManagerState + PathLoaderServices {}

/// The focus slots the loader makes.
const FOCUS_SLOTS: usize = 7;
/// The time words a program starts with: the clock's and the path parameter's.
const TIMING_WORDS: [i32; 2] = [0x10005, 0x10006];
/// The word that ends the scripts' variables.
const VARIABLES_END: i32 = 4;
/// The most points a path can have (its count is a byte).
const MAX_POINTS: usize = 255;

/// An entry of the node table (`SplineDllNode`): what the loader keeps of a node prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct ChainNode {
    /// The id of the next node of the chain; 0 is the end (after the normalisation).
    next: i32,
    /// The prop's pass-on bit: an event node.
    is_event: bool,
    /// Some node leads to this one.
    has_previous: bool,
    /// The counting walk has been here.
    visited: bool,
    position: ShortVec3,
}

/// F6. The script asset of the current level: the first row of the table for the level or for
/// every level (-1).
///
/// # Panics
///
/// For a table without its default row (G6).
#[doc(alias = "func_80800C70_glsplineDll")]
pub fn script_asset_for_level(loader: &PathLoader, level: LevelId) -> i32 {
    let row = loader
        .script_assets
        .iter()
        .find(|row| i32::from(row.level) == i32::from(level.0) || row.level == -1)
        .expect("paths: the script asset table has no default row");
    i32::from(row.asset)
}

/// F7. Frees the paths, the focus slots and the scripts (the registry's fields are observable;
/// the heap blocks are Rust ownership).
#[doc(alias = "glsplineDll_entrypoint_1")]
#[doc(alias = "_glsplineDll_entrypoint_1")]
pub fn free_path_data<W: PathState>(world: &mut W) {
    let registry = &mut world.paths_mut().registry;
    registry.paths = Vec::new();
    registry.focus = Vec::new();
    registry.script_asset = 0;
    registry.scripts = PathScripts::default();
}

/// F1. Builds the map's paths from its node props, loads the level's scripts and makes the focus
/// slots.
///
/// # Panics
///
/// As the helpers: G1, G2, G3, G4, G6, G7, G8, G9 and G10 of the module's list.
#[doc(alias = "glsplineDll_entrypoint_0")]
#[doc(alias = "_glsplineDll_entrypoint_0")]
pub fn build_paths<W: PathLoaderWorld>(world: &mut W) {
    let intro_sync = world.default_mode_flag() as u8 != 0;
    let registry = &mut world.paths_mut().registry;
    registry.intro_sync_clock = intro_sync;
    registry.paths = Vec::new();
    let table_len = world.highest_prop_value() as usize + 1;
    if table_len > 1 {
        let mut nodes = read_chain_nodes(world, table_len);
        for head in 1..table_len {
            if is_head(&nodes[head]) {
                let (path, events) = build_path(world, &mut nodes, head, intro_sync);
                register_path(&mut world.paths_mut().registry, path, events);
            }
        }
    }
    let registry = &mut world.paths_mut().registry;
    registry.script_asset = 0;
    registry.scripts = PathScripts::default();
    registry.clock = 0.0;
    registry.previous_clock = 0.0;
    load_path_programs(world);
    mark_b_spline_paths(world);
    world.paths_mut().registry.focus = vec![PathFocus::default(); FOCUS_SLOTS];
}

/// A head of a chain: leads somewhere, nothing leads to it, a point node.
fn is_head(node: &Option<ChainNode>) -> bool {
    node.is_some_and(|node| node.next > 0 && !node.has_previous && !node.is_event)
}

/// F2. The node table: an entry for every id up to `table_len` - 1 (`None` for an id no prop
/// has), the next ids normalised, the entries a node leads to marked and the event nodes that are
/// on no chain removed from the map.
fn read_chain_nodes<W: PathLoaderWorld>(world: &mut W, table_len: usize) -> Vec<Option<ChainNode>> {
    let mut nodes: Vec<Option<ChainNode>> = vec![None; table_len];
    for (prop_ref, value) in world.all_node_props() {
        if value <= 0 {
            continue;
        }
        let prop = world.node_prop(prop_ref);
        let entry = nodes
            .get_mut(value as usize)
            .expect("paths: a node prop beyond the node table");
        *entry = Some(ChainNode {
            next: prop.links.next() as i32,
            is_event: prop.shape.passes_on(),
            position: prop.position,
            ..ChainNode::default()
        });
    }
    link_chain_nodes(&mut nodes);
    for (id, entry) in nodes.iter_mut().enumerate().skip(1) {
        if let Some(node) = entry
            && node.is_event
            && !node.has_previous
            && node.next <= 0
        {
            world.remove_node_by_placement(id as u32);
            node.next = -1;
            node.is_event = false;
        }
    }
    nodes
}

/// The normalisation of the table from entry 1 on: a next id at or beyond the table's end
/// becomes the end (0), then the entries a node leads to are marked.
fn link_chain_nodes(nodes: &mut [Option<ChainNode>]) {
    let table_len = nodes.len() as i32;
    for node in nodes.iter_mut().skip(1).flatten() {
        node.has_previous = false;
        if node.next >= table_len || node.next == -1 {
            node.next = 0;
        }
    }
    for id in 1..nodes.len() {
        let next = nodes[id].map_or(0, |node| node.next);
        if next > 0
            && let Some(target) = nodes[next as usize].as_mut()
        {
            target.has_previous = true;
        }
    }
}

/// The entry of a node id a walk reaches.
///
/// # Panics
///
/// For node 0 (G2: the walk went past the chain's end) and for an id no prop has (G1).
fn walked(nodes: &[Option<ChainNode>], id: i32) -> ChainNode {
    match usize::try_from(id).ok().and_then(|index| nodes.get(index)) {
        Some(Some(node)) => *node,
        Some(None) if id == 0 => {
            panic!("paths: a chain ends in an event node, its walk leaves the table")
        }
        Some(None) => panic!("paths: a chain reaches a node no prop has"),
        None => panic!("paths: a chain ends in an event node, its walk leaves the table"),
    }
}

/// F3. One chain from its head: the path (the points, the node ids) and its event nodes, sorted.
fn build_path<W: PathLoaderWorld>(
    world: &mut W,
    nodes: &mut [Option<ChainNode>],
    head: usize,
    intro_sync: bool,
) -> (SplinePath, Vec<PathNode>) {
    let (point_count, event_count) = count_chain(nodes, head);
    assert!(
        point_count <= MAX_POINTS,
        "paths: a path of more than 255 points"
    );
    let path_index = world.paths().registry.paths.len() as u8;
    let mut events = collect_events(world, nodes, head, event_count, path_index);
    sort_events(&mut events);
    let mut points = Vec::with_capacity(point_count);
    let mut node_ids = Vec::with_capacity(point_count);
    let mut id = head as i32;
    let mut events_in_a_row = 0;
    while points.len() < point_count {
        let node = walked(nodes, id);
        if node.is_event {
            events_in_a_row += 1;
            assert!(
                events_in_a_row <= nodes.len(),
                "paths: the walk of a chain goes round through event nodes only"
            );
        } else {
            events_in_a_row = 0;
            let mut point = Vec3::default();
            short_to_float(&mut point, &node.position);
            points.push(point);
            node_ids.push(id);
        }
        id = node.next;
    }
    let path = SplinePath {
        start_node: head as i16,
        subtype: 0,
        intro_sync,
        loop_parameter: 0.0,
        node_ids,
        points,
    };
    (path, events)
}

/// The counting walk of a chain: the point nodes and the event nodes it passes before its end or
/// before a node it has already been to. The marks are reset first. The last node counts as a
/// point (the walk stops before it), a closed chain's head counts twice.
fn count_chain(nodes: &mut [Option<ChainNode>], head: usize) -> (usize, usize) {
    for node in nodes.iter_mut().skip(1).flatten() {
        node.visited = false;
    }
    let (mut points, mut events) = (1, 0);
    let mut at = head;
    while let Some(node) = nodes[at].as_mut() {
        if node.next == 0 || node.visited {
            break;
        }
        node.visited = true;
        if node.is_event {
            events += 1;
        } else {
            points += 1;
        }
        at = node.next as usize;
    }
    (points, events)
}

/// The chain's event nodes in the chain's order: the walk from the head collects `count` of them
/// (it never tests for a node it has been to), each prop's byte +0x0B takes the path's index
/// before the prop is copied.
fn collect_events<W: PathLoaderWorld>(
    world: &mut W,
    nodes: &[Option<ChainNode>],
    head: usize,
    count: usize,
    path_index: u8,
) -> Vec<PathNode> {
    let mut events = Vec::with_capacity(count);
    let mut id = head as i32;
    while events.len() < count {
        let node = walked(nodes, id);
        if node.is_event {
            let prop_ref = world
                .node_by_placement(id as u32)
                .expect("paths: an event node has no prop");
            world.set_node_path_index(prop_ref, path_index);
            let prop = world.node_prop(prop_ref);
            events.push(path_node_from_prop(&prop, path_index));
        }
        id = node.next;
    }
    events
}

/// F4. Sorts the events by their times: passes that exchange neighbours while the first is later
/// than the second, until a pass exchanges none (equal times keep their order, a NaN never moves).
fn sort_events(events: &mut [PathNode]) {
    loop {
        let mut exchanged = false;
        for at in 0..events.len().saturating_sub(1) {
            if events[at].t > events[at + 1].t {
                events.swap(at, at + 1);
                exchanged = true;
            }
        }
        if !exchanged {
            break;
        }
    }
}

/// F5. An event node as the registry stores it: the prop's 0x14 bytes with the path's index in
/// byte +0x0B.
fn path_node_from_prop(prop: &NodeProp, path_index: u8) -> PathNode {
    let mut bytes = prop.to_bytes();
    bytes[0xB] = path_index;
    let word =
        |at: usize| u32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    PathNode {
        t: f32::from_bits(word(0)),
        control: NodeControl(word(4)),
        animation: NodeAnimation(word(8)),
        action: NodeAction(word(0xC)),
        link: NodeLink(word(0x10)),
    }
}

/// The B-spline marks: a path whose first node is a timed event with a script, and whose script
/// starts with the B-spline command, becomes a B-spline (subtype 1). Only with scripts loaded: the
/// original asks the cache for the scripts asset again (its age is observable) to read the
/// programs' first words, and the port has decoded them already ([`ScriptProgram::starts_b_spline`]).
fn mark_b_spline_paths<W: PathLoaderWorld>(world: &mut W) {
    let script_asset = world.paths().registry.script_asset;
    if script_asset == 0 {
        return;
    }
    let _ = world.cached_asset(script_asset as u16);
    let registry = &mut world.paths_mut().registry;
    for index in 0..registry.paths.len() {
        let Some(first) = registry.paths[index].nodes.first() else {
            continue;
        };
        let (script, timed) = (first.action.0 >> 24, first.control.timed());
        if timed && first.action.0 & 1 != 0 && script != 0 {
            let program = registry
                .scripts
                .programs
                .get(script as usize - 1)
                .unwrap_or_else(|| {
                    panic!("paths: script {script} is beyond the recorded programs")
                });
            if program.starts_b_spline {
                set_subtype(&mut registry.paths[index].path.subtype, 1);
            }
        }
    }
}

/// F8. Loads the current level's path scripts: parses the scripts asset into the registry's
/// [`PathScripts`] and sets the two tables of script variables.
///
/// # Panics
///
/// For G4, G6, G8 and the cache without the asset (G9).
#[doc(alias = "glsplineDll_entrypoint_2")]
#[doc(alias = "_glsplineDll_entrypoint_2")]
pub fn load_path_programs<W: PathLoaderWorld>(world: &mut W) {
    let level = world.manager().level;
    let asset_id = script_asset_for_level(&world.paths().loader, level);
    if asset_id == 0 {
        return;
    }
    world.paths_mut().registry.script_asset = asset_id;
    let asset = world
        .cached_asset(asset_id as u16)
        .expect("paths: the cache has no script asset");
    let data = world.asset_data(asset);
    let words: Vec<i32> = data
        .bytes()
        .chunks_exact(4)
        .map(|word| i32::from_be_bytes([word[0], word[1], word[2], word[3]]))
        .collect();
    let counted = count_programs(&words);
    let (starts, variables_at) = program_starts(&words);
    assert!(
        starts.len() <= counted,
        "paths: more programs recorded than counted"
    );
    let b_spline_command = world.paths().loader.b_spline_command;
    let registry = &mut world.paths_mut().registry;
    registry.scripts = decode_scripts(&words, &starts, b_spline_command);
    set_script_variables(registry, &words, variables_at);
}

/// The word at an index of the scripts asset.
///
/// # Panics
///
/// Behind the asset's end (G4).
fn script_word(words: &[i32], at: usize) -> i32 {
    *words
        .get(at)
        .unwrap_or_else(|| panic!("paths: the scripts asset ends before its end marker"))
}

/// F9. The first scan: the number of time words (a program starts with one) in the words up to the
/// end of the scripts. The scan walks a small machine over the words: a 0 word, then a 2 word,
/// then a 3 word end the scripts; the original sizes its table of offsets with the count.
fn count_programs(words: &[i32]) -> usize {
    let (mut state, mut count, mut at) = (0, 0, 0);
    while state != 3 {
        let word = script_word(words, at);
        if state == 2 {
            state = if word == 3 { 3 } else { 0 };
        }
        if state == 1 {
            state = if word == 2 { 2 } else { 0 };
        }
        if state == 0 {
            state = if word == 0 { 1 } else { 0 };
        }
        if TIMING_WORDS.contains(&word) {
            count += 1;
        }
        at += 1;
    }
    count
}

/// F10. The second scan: the word index of the first word and of every time word that follows the
/// pair 0, 2 (the end of a program), and the index of the first word behind the scripts' end.
fn program_starts(words: &[i32]) -> (Vec<usize>, usize) {
    let mut starts = Vec::new();
    let (mut state, mut at) = (4, 0);
    while state != 3 {
        let word = script_word(words, at);
        if state == 2 {
            state = if word == 3 {
                3
            } else if TIMING_WORDS.contains(&word) {
                4
            } else {
                0
            };
        }
        if state == 1 {
            state = if word == 2 { 2 } else { 0 };
        }
        if state == 0 {
            state = if word == 0 { 1 } else { 0 };
        }
        if state == 4 {
            state = 0;
            starts.push(at);
        }
        at += 1;
    }
    (starts, at)
}

/// F15. The scripts as the registry keeps them: the command that starts at every word, and the
/// programs with their time words and their B-spline marks.
fn decode_scripts(words: &[i32], starts: &[usize], b_spline_command: [i32; 2]) -> PathScripts {
    let commands = (0..words.len())
        .map(|index| PathScriptCommand::decode(words, index))
        .collect();
    let programs = starts
        .iter()
        .map(|&start| ScriptProgram {
            start,
            timing: ScriptTiming(words[start]),
            starts_b_spline: words.get(start + 1) == Some(&b_spline_command[0])
                && words.get(start + 2) == Some(&b_spline_command[1]),
        })
        .collect();
    PathScripts { commands, programs }
}

/// The scripts' variables: each word from the end of the scripts up to the end marker 4 gives the
/// variable of bits 22 to 16 the start value of its low byte, in both tables.
///
/// # Panics
///
/// Behind the asset's end (G4).
fn set_script_variables(registry: &mut PathRegistry, words: &[i32], first: usize) {
    let mut at = first;
    loop {
        let word = script_word(words, at);
        if word == VARIABLES_END {
            break;
        }
        let variable = (word >> 16) as usize & 0x7F;
        registry.barriers[variable] = word as u8;
        registry.barrier_starts[variable] = word as u8;
        at += 1;
    }
}

#[cfg(test)]
mod tests;
