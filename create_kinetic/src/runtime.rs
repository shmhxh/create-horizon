//! Create's kinetic rules, as pure functions: no game type, no host, no level.
//!
//! Everything here is `cargo test`-able without Horizon running. `lib.rs` is the thin
//! adapter that reads block states off a level, calls into this module, and writes the
//! result back. Keeping the rules here is what lets the port's numbers be checked against
//! Create's own before anything touches a world.
//!
//! ## What Create's kinetic network is
//!
//! Create's power is *rotation*: a network is a connected set of shafts, cogwheels and
//! other rotated blocks, and every member turns at one signed speed, in Create's `Speed`
//! units (two per RPM: a Speed of 32 is 16 RPM). A source (a hand crank, a water wheel, a
//! motor) sets the network's speed; everything connected to it turns with it. A cogwheel
//! meshing with another cogwheel reverses the direction, and a large/small pair changes the
//! magnitude by the ratio of their radii (2:1 for the standard pair).
//!
//! This slice carries the two blocks a network is made of: **shafts** along one axis and
//! **cogwheels**. It does not carry stress (Create's over-stress and breakage), belts,
//! gearboxes, gearshifts, clutches, encased blocks, contraptions or Flywheel rendering.
//!
//! ## The rule this slice implements
//!
//! Each shaft or cogwheel stores the speed it turns at. A *source* — the hand crank —
//! drives the shaft it is attached to. From a driven block the speed propagates along
//! connected shafts (same axis, end to end) and through meshing cogwheels (side by side,
//! perpendicular axes). A propagated speed is a number the block carries; a block with no
//! source is stopped.

/// Create's speed unit: two of these are one rotation per minute. A `Speed` of 32 is
/// 16 RPM, the hand crank's full turn.
pub type Speed = i32;

/// The speed a hand crank turns a network at full turn: Create's hand crank makes 32
/// `Speed`, 16 RPM.
pub const CRANK_SPEED: Speed = 32;

/// A block's rotation axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// The axis as the blockstate property value it is stored as.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::X => "x",
            Self::Y => "y",
            Self::Z => "z",
        }
    }

    /// The axis a blockstate's `"axis"` value names, or `None` for a value that is not one.
    pub const fn from_str(value: &str) -> Option<Self> {
        match value.as_bytes() {
            b"x" => Some(Self::X),
            b"y" => Some(Self::Y),
            b"z" => Some(Self::Z),
            _ => None,
        }
    }

    /// The unit step along this axis.
    pub const fn step(self) -> [i32; 3] {
        match self {
            Self::X => [1, 0, 0],
            Self::Y => [0, 1, 0],
            Self::Z => [0, 0, 1],
        }
    }

    /// The two directions along this axis, so a shaft is walked both ways.
    pub const fn both_ways(self) -> [[i32; 3]; 2] {
        let step = self.step();
        [[-step[0], -step[1], -step[2]], step]
    }
}

/// A cogwheel's radius in Create's units: a small cogwheel is radius 1, a large one 2.
pub const fn radius(large: bool) -> i32 {
    if large { 2 } else { 1 }
}

/// The speed a cogwheel `driving` imposes on a meshing cogwheel `driven`.
///
/// Create's rule: the speed reverses sign at every mesh, and the magnitude scales by the
/// ratio of the radii. Driving from a smaller wheel to a larger one slows it down; from a
/// larger to a smaller one speeds it up.
pub fn mesh(driving: Speed, driving_large: bool, driven_large: bool) -> Speed {
    // A mesh always reverses the direction.
    let reversed = -driving;
    let (driving_radius, driven_radius) = (radius(driving_large), radius(driven_large));
    reversed.saturating_mul(driving_radius) / driven_radius
}

/// The speed a shaft imposes on the next shaft along the same axis: unchanged.
pub fn along_shaft(driving: Speed) -> Speed {
    driving
}

/// Whether two shaft axes are the same line (`true`) or do not connect (`false`).
pub fn shafts_connect(driving_axis: Axis, driven_axis: Axis) -> bool {
    driving_axis == driven_axis
}

/// The speed a network runs at, given the signed speed each of its sources would impose.
///
/// Create's rule for two sources driving one network is that the network turns at the
/// strongest source; a source that disagrees is over-stressed. This slice keeps the
/// simpler half: the magnitude the strongest source provides, keeping the sign of the
/// one first seen on a tie of magnitude, so the answer is deterministic.
pub fn network_speed(sources: &[Speed]) -> Speed {
    let mut strongest: Speed = 0;
    for &source in sources {
        if source.abs() > strongest.abs() {
            strongest = source;
        }
    }
    strongest
}

/// A member of a kinetic network: a shaft or a cogwheel, its axis, and where it is.
///
/// Local positions only: a network never crosses a block boundary, so a `[i32; 3]` is the
/// whole identity of a member here. The game side packs the same triple into a `BlockPos`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Member {
    /// The member's place.
    pub pos: [i32; 3],
    /// `true` for a cogwheel, `false` for a shaft.
    pub cog: bool,
    /// A cogwheel's size: ignored for a shaft.
    pub large: bool,
    /// `true` for the hand crank: a source, not a rotated member.
    pub crank: bool,
    /// The axis the member turns around.
    pub axis: Axis,
}

/// Whether two members connect, and the speed one imposes on the other.
///
/// This is the whole topology of the slice: `Some(speed)` when `driver` drives `driven`
/// directly, `None` when they do not touch. Two shafts connect end to end on one axis and
/// pass the speed unchanged; two cogwheels connect on perpendicular axes and pass the speed
/// through [`mesh`]. A shaft and a cogwheel do not connect in this slice (Create joins them
/// through a cogwheel's shaft socket, which is a later slice).
pub fn connect(driver: Speed, driver_member: Member, driven_member: Member) -> Option<Speed> {
    if !touching(driver_member.pos, driven_member.pos) {
        return None;
    }
    // A crank drives whatever kinetic block it touches: it is a source, so the connection
    // does not depend on the far block's axis. A crank is never driven in turn (the walk
    // starts at it), so only the driver side is checked.
    if driver_member.crank {
        return Some(driver);
    }
    match (driver_member.cog, driven_member.cog) {
        (false, false) => shafts_connect(driver_member.axis, driven_member.axis)
            .then(|| along_shaft(driver)),
        (true, true) => perpendicular(driver_member.axis, driven_member.axis)
            .then(|| mesh(driver, driver_member.large, driven_member.large)),
        _ => None,
    }
}

/// Whether two positions touch: one step apart on exactly one axis.
pub fn touching(a: [i32; 3], b: [i32; 3]) -> bool {
    let d = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    d.iter().map(|step| step.abs()).sum::<i32>() == 1
}

/// The speed every member of a network turns at.
///
/// `members` are placed; `source` is the signed speed the crank imposes on the member at
/// that index, or `None` for a network with no source. A network is walked from the source:
/// each member it can reach directly takes the speed the connection passes, and propagation
/// continues from there, so a cogwheel two meshes away turns with two reversals. A member no
/// source reaches is stopped. A member already carrying a speed is not walked again, so a
/// cycle ends instead of looping forever.
pub fn propagate(members: &[Member], source: Option<(usize, Speed)>) -> Vec<Speed> {
    let mut speeds = vec![0; members.len()];
    let Some((source_index, source_speed)) = source else {
        return speeds;
    };
    if source_index >= members.len() {
        return speeds;
    }
    speeds[source_index] = source_speed;
    // A breadth-first walk from the source. `frontier` holds the indexes whose speed is set
    // and whose neighbours have not been visited yet.
    let mut frontier = vec![source_index];
    while let Some(driver_index) = frontier.pop() {
        for (driven_index, driven) in members.iter().enumerate() {
            if speeds[driven_index] != 0 {
                continue;
            }
            let Some(speed) = connect(speeds[driver_index], members[driver_index], *driven) else {
                continue;
            };
            if speed == 0 {
                continue;
            }
            speeds[driven_index] = speed;
            frontier.push(driven_index);
        }
    }
    speeds
}

/// How many discrete angles a rotation is stored in, as Create stores it.
pub const ANGLE_STEPS: i32 = 16;
/// A `Speed` of `n` advances the stored angle by `n / 4` a tick:
/// 32 Speed (16 RPM) is half a turn a tick, 8 of the 16 steps.
pub const SPEED_PER_TICK_DIVISOR: i32 = 4;

/// Advance one stored angle by one tick at `speed`: Create's `KineticBlockEntity.tick`.
///
/// The angle is modulo [`ANGLE_STEPS`], so a value outside `0..16` wraps into it. A
/// negative speed runs the angle backwards. Returns the new angle.
pub fn advance_angle(angle: i32, speed: Speed) -> i32 {
    let step = speed / SPEED_PER_TICK_DIVISOR;
    (angle + step).rem_euclid(ANGLE_STEPS)
}

/// The speed a hand crank produces while a player turns it.
pub fn crank_speed(turning: bool) -> Speed {
    if turning { CRANK_SPEED } else { 0 }
}

/// The axis a shaft is placed on when it is clicked on a face: a shaft lies along the axis
/// of the face it was placed against. `None` when the name is no face.
pub fn placing_axis(facing: &str) -> Option<Axis> {
    match facing.as_bytes() {
        b"north" | b"south" => Some(Axis::Z),
        b"east" | b"west" => Some(Axis::X),
        b"up" | b"down" => Some(Axis::Y),
        _ => None,
    }
}

/// Whether two axes are perpendicular, which is the condition for a mesh.
pub fn perpendicular(a: Axis, b: Axis) -> bool {
    a != b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crank_at_full_turn_is_create_hand_crank_speed() {
        assert_eq!(crank_speed(true), 32);
        assert_eq!(crank_speed(false), 0);
        // 32 Speed is 16 RPM: a half-turn a tick at 20 ticks a second.
        assert_eq!(CRANK_SPEED / 2, 16);
    }

    #[test]
    fn a_shaft_carries_its_speed_unchanged_along_its_axis() {
        assert_eq!(along_shaft(32), 32);
        assert_eq!(along_shaft(-16), -16);
        assert!(shafts_connect(Axis::X, Axis::X));
        assert!(!shafts_connect(Axis::X, Axis::Y));
    }

    #[test]
    fn a_shaft_only_connects_along_its_own_axis() {
        for axis in [Axis::X, Axis::Y, Axis::Z] {
            assert!(shafts_connect(axis, axis));
            for other in [Axis::X, Axis::Y, Axis::Z] {
                if other != axis {
                    assert!(!shafts_connect(axis, other));
                }
            }
        }
    }

    #[test]
    fn a_mesh_always_reverses_direction() {
        assert_eq!(mesh(32, false, false), -32);
        assert_eq!(mesh(-32, false, false), 32);
    }

    #[test]
    fn a_large_wheel_halves_the_speed_into_a_small_one_and_doubles_it_the_other_way() {
        // Driving large -> small doubles, reversed.
        assert_eq!(mesh(16, true, false), -32);
        // Driving small -> large halves, reversed.
        assert_eq!(mesh(32, false, true), -16);
        // Equal large wheels: unchanged magnitude, reversed.
        assert_eq!(mesh(32, true, true), -32);
    }

    #[test]
    fn mesh_math_is_exact_integer_speeds() {
        for speed in -64..=64 {
            for driving_large in [false, true] {
                for driven_large in [false, true] {
                    let got = mesh(speed, driving_large, driven_large);
                    let want = -speed
                        * if driving_large { 2 } else { 1 }
                        / if driven_large { 2 } else { 1 };
                    assert_eq!(got, want, "mesh({speed}, {driving_large}, {driven_large})");
                }
            }
        }
    }

    #[test]
    fn the_strongest_source_drives_a_network() {
        assert_eq!(network_speed(&[]), 0);
        assert_eq!(network_speed(&[16]), 16);
        assert_eq!(network_speed(&[16, 32]), 32);
        assert_eq!(network_speed(&[32, 16]), 32);
        assert_eq!(network_speed(&[-32, 32]), -32);
        assert_eq!(network_speed(&[32, -32]), 32);
    }

    #[test]
    fn a_turning_network_advances_the_stored_angle() {
        // 32 Speed is 16 RPM: a half turn a tick, 8 of the 16 stored steps.
        assert_eq!(advance_angle(0, 32), 8);
        assert_eq!(advance_angle(8, 32), 0);
        assert_eq!(advance_angle(0, 8), 2);
        assert_eq!(advance_angle(4, 8), 6);
        // It wraps.
        assert_eq!(advance_angle(15, 8), 1);
        // A stopped network keeps its angle.
        assert_eq!(advance_angle(7, 0), 7);
        // A negative speed runs it back.
        assert_eq!(advance_angle(0, -8), 14);
    }

    #[test]
    fn angles_always_land_in_range() {
        for angle in -40..40 {
            for speed in [-64, -32, -2, 0, 2, 32, 64] {
                let got = advance_angle(angle, speed);
                assert!(
                    (0..ANGLE_STEPS).contains(&got),
                    "advance_angle({angle}, {speed}) = {got}"
                );
            }
        }
    }

    #[test]
    fn a_shaft_is_placed_along_the_face_it_is_clicked_on() {
        assert_eq!(placing_axis("north"), Some(Axis::Z));
        assert_eq!(placing_axis("south"), Some(Axis::Z));
        assert_eq!(placing_axis("east"), Some(Axis::X));
        assert_eq!(placing_axis("west"), Some(Axis::X));
        assert_eq!(placing_axis("up"), Some(Axis::Y));
        assert_eq!(placing_axis("down"), Some(Axis::Y));
        assert_eq!(placing_axis("sideways"), None);
    }

    #[test]
    fn a_cogwheel_meshes_only_on_a_perpendicular_axis() {
        assert!(perpendicular(Axis::X, Axis::Y));
        assert!(!perpendicular(Axis::X, Axis::X));
        assert_eq!(Axis::from_str("x"), Some(Axis::X));
        assert_eq!(Axis::from_str("w"), None);
    }

    fn shaft(pos: [i32; 3], axis: Axis) -> Member {
        Member { pos, cog: false, large: false, crank: false, axis }
    }

    fn cog(pos: [i32; 3], axis: Axis, large: bool) -> Member {
        Member { pos, cog: true, large, crank: false, axis }
    }

    fn crank(pos: [i32; 3]) -> Member {
        Member { pos, cog: false, large: false, crank: true, axis: Axis::Y }
    }

    #[test]
    fn a_crank_drives_the_shaft_it_touches_and_that_shaft_drives_the_next() {
        // Three shafts in a row on X: the crank at index 0 drives all three at its speed.
        let members = [
            shaft([0, 0, 0], Axis::X),
            shaft([1, 0, 0], Axis::X),
            shaft([2, 0, 0], Axis::X),
        ];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds, vec![CRANK_SPEED; 3]);
    }

    #[test]
    fn a_network_with_no_source_is_stopped() {
        let members = [shaft([0, 0, 0], Axis::X), shaft([1, 0, 0], Axis::X)];
        assert_eq!(propagate(&members, None), vec![0, 0]);
    }

    #[test]
    fn a_shaft_does_not_drive_a_shaft_across_axes() {
        // Same place line, different axes: no connection, so the far one stays stopped.
        let members = [shaft([0, 0, 0], Axis::X), shaft([1, 0, 0], Axis::Z)];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds, vec![CRANK_SPEED, 0]);
    }

    #[test]
    fn a_mesh_reverses_and_the_next_mesh_reverses_back() {
        // One cogwheel at the origin drives two others on perpendicular axes: each mesh
        // flips the sign, so both driven wheels turn the other way from the driver.
        let members = [
            cog([0, 0, 0], Axis::Y, false),
            cog([1, 0, 0], Axis::Z, false),
            cog([0, 1, 0], Axis::X, false),
        ];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds[1], -CRANK_SPEED);
        assert_eq!(speeds[2], -CRANK_SPEED);
    }

    #[test]
    fn a_large_wheel_driving_a_small_one_doubles_the_speed() {
        let members = [
            cog([0, 0, 0], Axis::Y, true),
            cog([1, 0, 0], Axis::Z, false),
        ];
        let speeds = propagate(&members, Some((0, 16)));
        assert_eq!(speeds[1], -32);
    }

    #[test]
    fn a_crank_drives_the_first_block_it_touches() {
        let members = [crank([0, 0, 0]), shaft([1, 0, 0], Axis::Y)];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds, vec![CRANK_SPEED, CRANK_SPEED]);
    }

    #[test]
    fn a_crank_drives_a_cogwheel_too() {
        let members = [crank([0, 0, 0]), cog([1, 0, 0], Axis::Z, false)];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds[1], CRANK_SPEED);
    }

    #[test]
    fn a_cycle_terminates() {
        // Two shafts that touch each other: a walk that revisited members would loop.
        let members = [shaft([0, 0, 0], Axis::X), shaft([1, 0, 0], Axis::X)];
        let speeds = propagate(&members, Some((0, CRANK_SPEED)));
        assert_eq!(speeds, vec![CRANK_SPEED, CRANK_SPEED]);
    }
}
