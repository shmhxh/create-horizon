//! Create: Kinetic — the one `impl Hooks` at the crate root.
//!
//! The rules live in [`runtime`], a module of pure functions tested by `cargo test` without
//! the game. This file is the thin adapter: it registers the three carried blocks, keeps the
//! set of kinetic positions, and once a server tick recomputes each network's speed and
//! writes the new angle into the block's `angle` property.
//!
//! ## The source
//!
//! A hand crank is the slice's one rotation source. A player turns it by holding right-click
//! on it: the tick then drives the network the crank touches at
//! [`runtime::CRANK_SPEED`], and releasing stops it. Create's other sources (water wheels,
//! motors, windmills) are not carried.
//!
//! ## Why the mod tracks its own positions
//!
//! The mod API has no "every loaded block" walk: a mod keeps its own book. A shaft or
//! cogwheel tells the mod where it is when the world changes a block there, and on a tick the
//! mod recomputes each member's speed from that book. A tick then costs in proportion to the
//! number of kinetic blocks, not to the size of the world.

pub mod runtime;

use std::collections::BTreeMap;
use std::sync::Mutex;

use mod_api::{
    BlockPart, BlockPos, BlockState, BlockUpdateFlags, Flow, Hooks, HostBlockStates, LevelHost,
    Registrar, RegistrationContext, ServerHost, ServerTickEvent, ServerTickPhase,
    StateForPlacementEvent,
};

use crate::runtime::{advance_angle, propagate, Axis, Member, Speed};

/// The shaft block's id.
const SHAFT: &str = "create_kinetic:shaft";
/// The cogwheel block's id.
const COGWHEEL: &str = "create_kinetic:cogwheel";
/// The large cogwheel block's id.
const LARGE_COGWHEEL: &str = "create_kinetic:large_cogwheel";
/// The hand crank block's id: the slice's rotation source.
const CRANK: &str = "create_kinetic:hand_crank";

/// The blockstate property holding a kinetic block's axis.
const AXIS: &str = "axis";
/// The blockstate property holding a kinetic block's stored angle, `0..16`.
const ANGLE: &str = "angle";

/// How many server ticks a crank stays turned after the last click: a player holding
/// right-click clicks faster than this, and letting go expires the hold.
const HOLD_TICKS: i64 = 40;

/// A block's kind, from its id: the vocabulary this slice carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Shaft,
    Cog { large: bool },
    /// The hand crank: a source, not part of a network's shape.
    Crank,
}

/// What the mod keeps between ticks: its book of kinetic blocks.
#[derive(Default)]
struct State {
    /// Every placed kinetic block by packed position: its kind, its place and its axis.
    blocks: BTreeMap<i64, Kinetic>,
    /// The crank a player last turned, and the server tick that click was on. A player holds
    /// right-click, and each click refreshes this; a hold that stops refreshing expires, so
    /// letting go needs no release event the API does not carry here.
    turning: Option<(i64, i64)>,
    /// The server tick counter, advanced a tick, so a stale crank hold can expire.
    now: i64,
}

/// A kinetic block in the mod's book.
///
/// A crank has no `axis` property (it is a source, not a rotated member), so its `axis` is
/// the placeholder the walk ignores: `connect` never joins a crank as a driven member.
#[derive(Clone, Copy, Debug)]
struct Kinetic {
    kind: Kind,
    pos: [i32; 3],
    axis: Axis,
}

/// The one book a session has, shared by the mod's hooks and its parts: the API lets a
/// `Hooks` impl and a `BlockPart` be separate objects, and a right-click on a crank (a part)
/// must be seen by the tick (a hook), so the book cannot live on either alone.
///
/// `BTreeMap::new()` is a `const fn`, so the book is a plain `Mutex<State>` with a `const`
/// default and needs no lazy initialization.
static BOOK: Mutex<State> = Mutex::new(State {
    blocks: BTreeMap::new(),
    turning: None,
    now: 0,
});

/// The session's book.
fn book() -> std::sync::MutexGuard<'static, State> {
    BOOK.lock().unwrap_or_else(|poison| poison.into_inner())
}

#[derive(Default)]
struct Mod;

/// The kind a block id names, or `None` for a block that is not kinetic.
fn kind_of(id: &str) -> Option<Kind> {
    match id {
        SHAFT => Some(Kind::Shaft),
        COGWHEEL => Some(Kind::Cog { large: false }),
        LARGE_COGWHEEL => Some(Kind::Cog { large: true }),
        CRANK => Some(Kind::Crank),
        _ => None,
    }
}

/// One property's value out of a state's serialized form, or `None` when it has none.
fn property_of<'a>(serialized: &'a str, name: &str) -> Option<&'a str> {
    let (_, properties) = serialized.split_once('[')?;
    let properties = properties.strip_suffix(']')?;
    properties.split(',').find_map(|pair| {
        let (key, value) = pair.split_once('=')?;
        (key.trim() == name).then_some(value.trim())
    })
}

/// The packed position of a block.
fn packed(pos: [i32; 3]) -> i64 {
    BlockPos::new(pos[0], pos[1], pos[2]).pack()
}

/// The six unit neighbours.
const NEIGHBOURS: [[i32; 3]; 6] = [
    [1, 0, 0],
    [-1, 0, 0],
    [0, 1, 0],
    [0, -1, 0],
    [0, 0, 1],
    [0, 0, -1],
];

/// Add the kinetic block at `pos`, and the kinetic blocks touching it, to the book.
///
/// `block_changed` alone is not enough to learn where the blocks are: it fires when a block
/// changes, and a block that was already in the world — a saved world, a schematic, a command —
/// never changes at load time. A player's first right-click on a crank is the one moment the mod
/// is certain to be told about that spot, so it records the neighbourhood then.
///
/// The walk is one step deep on purpose: a network is discovered outwards from a crank the player
/// actually uses, and anything further away is picked up the next time they turn one.
fn record_neighbourhood(host: &mut dyn ServerHost, around: [i32; 3]) {
    let Some(level) = host.level("minecraft:overworld") else {
        return;
    };
    let mut found = Vec::new();
    for offset in [[0, 0, 0]].into_iter().chain(NEIGHBOURS) {
        let pos = [
            around[0] + offset[0],
            around[1] + offset[1],
            around[2] + offset[2],
        ];
        // The block's registry name, and whether it is one of ours.
        let Some(kind) = level
            .block(host, pos)
            .and_then(|key| kind_of_from_key(host, key))
        else {
            continue;
        };
        // A crank is a source and has no `axis`; everything else carries one.
        let axis = if kind == Kind::Crank {
            Axis::Y
        } else {
            let Some(axis) = level
                .block_property(host, pos, AXIS)
                .and_then(|value| Axis::from_str(&value))
            else {
                continue;
            };
            axis
        };
        found.push((
            packed(pos),
            Kinetic {
                kind,
                pos,
                axis,
            },
        ));
    }
    if found.is_empty() {
        return;
    }
    let mut book = book();
    for (key, kinetic) in found {
        book.blocks.insert(key, kinetic);
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Attach the part to the three carried blocks. All are declared in this package's
    /// `data/create_kinetic/horizon/block/`, so their keys exist when mods register.
    fn register(&self, r: &mut dyn Registrar, _context: &RegistrationContext) {
        let shaft = r.block_key(SHAFT);
        let cogwheel = r.block_key(COGWHEEL);
        let large = r.block_key(LARGE_COGWHEEL);
        let crank = r.block_key(CRANK);
        r.attach_block_part(shaft, "KineticPart", std::sync::Arc::new(KineticPart));
        r.attach_block_part(cogwheel, "KineticPart", std::sync::Arc::new(KineticPart));
        r.attach_block_part(large, "KineticPart", std::sync::Arc::new(KineticPart));
        r.attach_block_part(crank, "CrankPart", std::sync::Arc::new(CrankPart));
    }

    /// Once a server tick, advance every network member's stored angle and write the new one
    /// back. This is the only place the mod touches the world at rest.
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        let Some(level) = host.level("minecraft:overworld") else {
            return;
        };
        // The book's positions, copied out so the slice below does not hold the lock while it
        // reads the level.
        let (members, turning) = {
            let mut state = book();
            state.now += 1;
            // A hold that has not been refreshed for longer than the hold window has let go.
            if let Some((_, clicked)) = state.turning {
                if state.now - clicked > HOLD_TICKS {
                    state.turning = None;
                }
            }
            (
                state.blocks.values().copied().collect::<Vec<Kinetic>>(),
                state.turning.map(|(packed_pos, _)| packed_pos),
            )
        };
        if members.is_empty() {
            return;
        }
        // Each member's speed from the network the turning crank drives; then its angle
        // advances by that. A crank nobody holds leaves every network stopped.
        let crank = turning.and_then(|packed_pos| {
            members
                .iter()
                .find(|member| packed(member.pos) == packed_pos)
                .map(|member| (member.pos, runtime::crank_speed(true)))
        });
        let speeds = speeds_of(&members, crank);
        for kinetic in members {
            let Some(speed) = speeds.get(&packed(kinetic.pos)).copied() else {
                continue;
            };
            if speed == 0 {
                continue;
            }
            // The stored angle is an enum (`a0`..`a15`), the only kind of multi-valued
            // property this game's block schema keeps: a 16-step rotation. Read the name,
            // take its number off the `a` prefix, and write the new name back the same way.
            let angle: i32 = level
                .block_property(host, kinetic.pos, ANGLE)
                .and_then(|value| value.strip_prefix('a').and_then(|n| n.parse().ok()))
                .unwrap_or(0);
            let next = advance_angle(angle, speed);
            if next == angle {
                continue;
            }
            let Some(current) = level.block_state(host, kinetic.pos) else {
                continue;
            };
            let states = host.block_states();
            let Ok(new) = current.with(&states, ANGLE, &format!("a{next}")) else {
                continue;
            };
            let _ = level.set_block(host, kinetic.pos, new, BlockUpdateFlags::CLIENTS);
        }
    }

    /// A block in the world changed: keep the book in step with the kinetic blocks there.
    fn block_changed(&self, level: &dyn LevelHost, event: &mut mod_api::BlockChangedEvent) {
        let key = packed([event.pos.x, event.pos.y, event.pos.z]);
        let Some(new) = level.block_state([event.pos.x, event.pos.y, event.pos.z]) else {
            book().blocks.remove(&key);
            return;
        };
        let Some(id) = level.state_block(new) else {
            book().blocks.remove(&key);
            return;
        };
        let Some(kind) = kind_of(id) else {
            book().blocks.remove(&key);
            return;
        };
        // A crank has no axis property: it is a source, so it keeps the placeholder axis.
        let axis = if kind == Kind::Crank {
            Axis::Y
        } else {
            let Some(axis) = level
                .state_string(new)
                .and_then(|serialized| property_of(&serialized, AXIS).map(str::to_owned))
                .and_then(|value| Axis::from_str(&value))
            else {
                book().blocks.remove(&key);
                return;
            };
            axis
        };
        book().blocks.insert(
            key,
            Kinetic {
                kind,
                pos: [event.pos.x, event.pos.y, event.pos.z],
                axis,
            },
        );
    }
}

/// The speed each kinetic block turns at, from the crank that drives its network.
///
/// A network is every kinetic block reachable from one crank through the connections in
/// [`runtime::connect`]. Because every member is walked from the crank, a cogwheel two
/// meshes away carries two reversals, and a member no crank reaches is stopped. `crank` is
/// the place of the turning crank and its speed, or `None` when nothing is being turned:
/// then every network is stopped and a `Vec` of zeroes comes back.
fn speeds_of(members: &[Kinetic], crank: Option<([i32; 3], Speed)>) -> BTreeMap<i64, Speed> {
    let runtime_members: Vec<Member> = members.iter().map(Member::from).collect();
    let source = crank.and_then(|(crank_pos, speed)| {
        members
            .iter()
            .position(|member| member.pos == crank_pos && member.kind == Kind::Crank)
            .map(|index| (index, speed))
    });
    let speeds = propagate(&runtime_members, source);
    members
        .iter()
        .zip(speeds)
        .map(|(member, speed)| (packed(member.pos), speed))
        .collect()
}

impl From<&Kinetic> for Member {
    fn from(kinetic: &Kinetic) -> Self {
        Self {
            pos: kinetic.pos,
            cog: matches!(kinetic.kind, Kind::Cog { .. }),
            large: matches!(kinetic.kind, Kind::Cog { large: true }),
            crank: kinetic.kind == Kind::Crank,
            axis: kinetic.axis,
        }
    }
}

/// The part attached to each carried block: it fixes the block's placement axis.
struct KineticPart;

#[mod_api::horizon_part]
impl BlockPart for KineticPart {
    /// Place the block on the axis of the face it was clicked on: a shaft lies along that
    /// axis, and a cogwheel turns around it.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let _ = Flow::Continue;
        let id = level.state_block(event.state)?;
        // A crank faces the way it was clicked and has no axis to set.
        if kind_of(id)? == Kind::Crank {
            return None;
        }
        // A shaft or cogwheel lies along the axis of the face it was clicked on: the axis
        // the clicked face's normal runs down.
        let normal = event.context.face.normal();
        let axis = if normal[0] != 0 {
            Axis::X
        } else if normal[1] != 0 {
            Axis::Y
        } else {
            Axis::Z
        };
        Some(Some(level.state_with_property(
            event.state,
            AXIS,
            axis.as_str(),
        )?))
    }
}

/// The part attached to the hand crank: a right-click turns it, and a player letting go stops
/// it.
struct CrankPart;

#[mod_api::horizon_part]
impl BlockPart for CrankPart {
    /// Start turning the crank when a player right-clicks it.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut mod_api::UseWithoutItemEvent,
    ) -> Option<mod_api::InteractionResult> {
        let level = host.level("minecraft:overworld")?;
        let pos = event.click.pos;
        let state = level.block_state(host, pos)?;
        let id = level.block(host, pos)?;
        if !matches!(kind_of_from_key(host, id), Some(Kind::Crank)) {
            return None;
        }
        let _ = state;
        // Learn this spot and its neighbours before starting the turn: a block that was already
        // in the world never fired `block_changed`, so the book would otherwise be empty and the
        // tick would return early.
        record_neighbourhood(host, pos);
        let mut book = book();
        book.now += 1;
        book.turning = Some((packed(pos), book.now));
        Some(mod_api::InteractionResult::Success)
    }
}

/// The kind a block key names, going through the host's registry: the placement path knows a
/// block's id as a string, the tick's path as a key.
fn kind_of_from_key(host: &dyn mod_api::Host, key: mod_api::BlockKey) -> Option<Kind> {
    use mod_api::BlockMetadata;
    let states = host.block_states();
    let name = states.name(key).ok()?;
    kind_of(name)
}
