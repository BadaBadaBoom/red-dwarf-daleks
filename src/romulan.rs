//! Rigged Romulan patrol models.
//!
//! The Blender build exports one OBJ per variant containing a named object for
//! each rigid body part. Vertices stay in the rest pose's model space; this
//! module maps the named parts onto joint pivots and builds a small rigid
//! hierarchy for walking, aiming, recoil and cape sway.

use macroquad::prelude::*;

use crate::obj;

/// Every rigid part the Blender exporter can emit.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Part {
    Pelvis = 0,
    Torso,
    Head,
    ArmLUpper,
    ArmLFore,
    ArmRUpper,
    ArmRFore,
    GunR,
    LegLUpper,
    LegLLower,
    LegRUpper,
    LegRLower,
    CapeUpper,
    CapeMid,
    CapeLower,
}

impl Part {
    pub const ALL: [Part; 15] = [
        Part::Pelvis,
        Part::Torso,
        Part::Head,
        Part::ArmLUpper,
        Part::ArmLFore,
        Part::ArmRUpper,
        Part::ArmRFore,
        Part::GunR,
        Part::LegLUpper,
        Part::LegLLower,
        Part::LegRUpper,
        Part::LegRLower,
        Part::CapeUpper,
        Part::CapeMid,
        Part::CapeLower,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Pelvis => "pelvis",
            Part::Torso => "torso",
            Part::Head => "head",
            Part::ArmLUpper => "arm_l_upper",
            Part::ArmLFore => "arm_l_fore",
            Part::ArmRUpper => "arm_r_upper",
            Part::ArmRFore => "arm_r_fore",
            Part::GunR => "gun_r",
            Part::LegLUpper => "leg_l_upper",
            Part::LegLLower => "leg_l_lower",
            Part::LegRUpper => "leg_r_upper",
            Part::LegRLower => "leg_r_lower",
            Part::CapeUpper => "cape_upper",
            Part::CapeMid => "cape_mid",
            Part::CapeLower => "cape_lower",
        }
    }

    pub fn from_name(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }

    /// Joint position in the rest pose, in game model space (feet at the
    /// origin, +Y up, +Z forward). Vertices are not rebased; rotations happen
    /// around these model-space pivots.
    pub fn pivot(self) -> Vec3 {
        match self {
            Part::Pelvis => vec3(0.000, 0.950, 0.000),
            Part::Torso => vec3(0.000, 1.020, 0.000),
            Part::Head => vec3(0.000, 1.520, 0.000),
            Part::ArmLUpper => vec3(-0.240, 1.425, 0.000),
            Part::ArmLFore => vec3(-0.300, 1.220, 0.010),
            Part::ArmRUpper => vec3(0.240, 1.425, 0.000),
            Part::ArmRFore => vec3(0.300, 1.230, 0.060),
            Part::GunR => vec3(0.300, 1.130, 0.200),
            Part::LegLUpper => vec3(-0.120, 0.930, 0.000),
            Part::LegLLower => vec3(-0.130, 0.550, 0.008),
            Part::LegRUpper => vec3(0.120, 0.930, 0.000),
            Part::LegRLower => vec3(0.130, 0.550, 0.008),
            Part::CapeUpper => vec3(0.000, 1.455, -0.120),
            Part::CapeMid => vec3(0.000, 1.077, -0.163),
            Part::CapeLower => vec3(0.000, 0.698, -0.206),
        }
    }
}

/// The disruptor emitter centre in model space, used to spawn bolts.
pub const GUN_MUZZLE: Vec3 = vec3(0.300, 1.137, 0.595);

/// A Blender-authored variant split into rigid parts.
pub struct Model {
    pub parts: Vec<(Part, Mesh)>,
}

#[allow(dead_code)]
impl Model {
    pub fn part(&self, part: Part) -> Option<&Mesh> {
        self.parts
            .iter()
            .find_map(|(id, mesh)| (*id == part).then_some(mesh))
    }

    pub fn triangles(&self) -> usize {
        self.parts
            .iter()
            .map(|(_, mesh)| mesh.indices.len() / 3)
            .sum()
    }

    pub fn vertices(&self) -> usize {
        self.parts.iter().map(|(_, mesh)| mesh.vertices.len()).sum()
    }

    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for (_, mesh) in &self.parts {
            for v in &mesh.vertices {
                min = min.min(v.position);
                max = max.max(v.position);
            }
        }
        (min, max)
    }
}

/// Load a variant's grouped OBJ, mapping every named object onto a [`Part`].
///
/// Panics on an unknown or duplicate part name: the game and the Blender
/// exporter share this contract, so a silent mismatch would be worse than a
/// loud failure at startup.
pub fn load_model(source: &str) -> Model {
    let mut parts: Vec<(Part, Mesh)> = Vec::new();
    for object in obj::load_obj_parts(source) {
        let part = Part::from_name(&object.name).unwrap_or_else(|| {
            panic!(
                "unknown Romulan part {:?}; expected one of {:?}",
                object.name,
                Part::ALL.map(Part::name)
            )
        });
        assert!(
            !parts.iter().any(|(existing, _)| *existing == part),
            "duplicate Romulan part {:?}",
            object.name
        );
        parts.push((part, object.mesh));
    }
    assert!(!parts.is_empty(), "Romulan model has no parts");
    Model { parts }
}

/// Per-frame animation inputs for a Romulan.
#[derive(Clone, Copy, Default)]
pub struct Anim {
    /// Distance-driven stride phase in radians.
    pub walk_phase: f32,
    /// 0 = standing, 1 = moving at full speed.
    pub move_amt: f32,
    /// 0 = lowered, 1 = disruptor raised to aim.
    pub aim: f32,
    /// 0 = settled, 1 = just fired.
    pub recoil: f32,
    /// 0 = calm, 1 = freshly hit.
    pub hit: f32,
    /// -1 = strafing left, +1 = strafing right.
    pub lean: f32,
    /// Head look offset from the body yaw, in radians.
    pub look_yaw: f32,
    /// Head look pitch, in radians (positive looks up).
    pub look_pitch: f32,
    /// Absolute game time, for idle breathing and cape drift.
    pub time: f32,
    /// Per-enemy phase offset.
    pub phase: f32,
}

/// Joint angles for one frame. All angles are radians.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub pelvis_yaw: f32,
    pub pelvis_roll: f32,
    pub torso_pitch: f32,
    pub torso_yaw: f32,
    pub torso_roll: f32,
    pub head_pitch: f32,
    pub head_yaw: f32,
    pub arm_l_pitch: f32,
    pub arm_l_elbow: f32,
    pub arm_r_pitch: f32,
    pub arm_r_elbow: f32,
    pub gun_pitch: f32,
    pub gun_roll: f32,
    pub leg_l_hip: f32,
    pub leg_l_knee: f32,
    pub leg_r_hip: f32,
    pub leg_r_knee: f32,
    pub cape_upper_pitch: f32,
    pub cape_mid_pitch: f32,
    pub cape_lower_pitch: f32,
    pub cape_upper_roll: f32,
    pub cape_mid_roll: f32,
    pub cape_lower_roll: f32,
}

/// Build a walk/idle/aim pose from the per-enemy animation inputs.
pub fn pose(a: &Anim) -> Pose {
    let m = a.move_amt.clamp(0.0, 1.0);
    let aim = a.aim.clamp(0.0, 1.0);
    let recoil = a.recoil.clamp(0.0, 1.0);
    let hit = a.hit.clamp(0.0, 1.0);
    let lean = a.lean.clamp(-1.0, 1.0);
    let step = a.walk_phase.sin();
    let breathe = (a.time * 1.7 + a.phase).sin();
    let idle = (a.time * 1.1 + a.phase * 1.7).sin();
    let flap = (a.walk_phase * 2.0 + 0.6).sin();

    let pelvis_yaw = step * 0.055 * m;
    let pelvis_roll = -lean * 0.045 - step * 0.025 * m;
    let torso_pitch = 0.012 + breathe * 0.010 + m * 0.045 + hit * -0.16 + aim * 0.02;
    let torso_yaw = -step * 0.075 * m + lean * 0.04;
    let torso_roll = -lean * 0.055;

    // The head counter-rotates against the torso; the player-facing look is
    // clamped so the neck never snaps around. Positive look_pitch means the
    // player is above, which needs a negative X rotation to tilt the face up.
    let head_yaw = (a.look_yaw.clamp(-0.70, 0.70) - torso_yaw * 0.55).clamp(-0.85, 0.85);
    let head_pitch =
        (-a.look_pitch.clamp(-0.45, 0.45) - torso_pitch * 0.55 + hit * 0.12).clamp(-0.55, 0.55);

    let arm_l_pitch = -step * 0.34 * m + idle * 0.008 + hit * 0.10;
    let arm_l_elbow = -0.10 - m * 0.14 * (0.5 + 0.5 * step) + hit * 0.10;
    let arm_r_pitch = step * 0.16 * m - aim * 0.38 - recoil * 0.06 + hit * 0.08;
    let arm_r_elbow = -0.04 - aim * 0.34 - recoil * 0.06 + hit * 0.08;
    // Counter-rotate the wrist so the disruptor stays roughly level as the arm
    // raises, and kick the muzzle up on the shot.
    let gun_pitch = -(arm_r_pitch + arm_r_elbow) * 0.94 - aim * 0.06 - recoil * 0.20;
    let gun_roll = -lean * 0.03;

    let leg_l_hip = step * 0.55 * m + hit * 0.04;
    let leg_r_hip = -step * 0.55 * m;
    let leg_l_knee = (-step).max(0.0) * 0.90 * m + 0.03;
    let leg_r_knee = step.max(0.0) * 0.90 * m + 0.03;

    // The cape trails farther and lags more at each lower segment.
    let cape_upper_pitch = 0.04 + m * 0.10 + flap * 0.015 * m + idle * 0.008 + hit * 0.06;
    let cape_mid_pitch = 0.03 + m * 0.12 + flap * 0.020 * m + idle * 0.010;
    let cape_lower_pitch = 0.02 + m * 0.14 + flap * 0.025 * m + idle * 0.012;
    let cape_upper_roll = -lean * 0.035 - pelvis_roll * 0.25;
    let cape_mid_roll = -lean * 0.050 - pelvis_roll * 0.35;
    let cape_lower_roll = -lean * 0.065 - pelvis_roll * 0.45;

    Pose {
        pelvis_yaw,
        pelvis_roll,
        torso_pitch,
        torso_yaw,
        torso_roll,
        head_pitch,
        head_yaw,
        arm_l_pitch,
        arm_l_elbow,
        arm_r_pitch,
        arm_r_elbow,
        gun_pitch,
        gun_roll,
        leg_l_hip,
        leg_l_knee,
        leg_r_hip,
        leg_r_knee,
        cape_upper_pitch,
        cape_mid_pitch,
        cape_lower_pitch,
        cape_upper_roll,
        cape_mid_roll,
        cape_lower_roll,
    }
}

/// Root transform for a model at `pos`, facing `yaw`, in game space.
pub fn base(pos: Vec3, yaw: f32, scale: f32, bob: f32) -> Mat4 {
    Mat4::from_translation(pos + vec3(0.0, bob, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}

/// World matrices for every [`Part`] for one frame.
pub struct Rig {
    mats: [Mat4; 15],
}

impl Rig {
    pub fn new(root: Mat4, pose: &Pose) -> Rig {
        let mut mats = [Mat4::IDENTITY; 15];
        let set = |mats: &mut [Mat4; 15], part: Part, parent: Mat4, angle: Vec3| {
            let rot = Mat4::from_rotation_x(angle.x)
                * Mat4::from_rotation_y(angle.y)
                * Mat4::from_rotation_z(angle.z);
            let pivot = part.pivot();
            mats[part.index()] =
                parent * Mat4::from_translation(pivot) * rot * Mat4::from_translation(-pivot);
        };

        let pelvis_angle = vec3(0.0, pose.pelvis_yaw, pose.pelvis_roll);
        set(&mut mats, Part::Pelvis, root, pelvis_angle);
        let pelvis = mats[Part::Pelvis.index()];

        let torso_angle = vec3(pose.torso_pitch, pose.torso_yaw, pose.torso_roll);
        set(&mut mats, Part::Torso, pelvis, torso_angle);
        let torso = mats[Part::Torso.index()];

        let head_angle = vec3(pose.head_pitch, pose.head_yaw, 0.0);
        set(&mut mats, Part::Head, torso, head_angle);

        set(
            &mut mats,
            Part::ArmLUpper,
            torso,
            vec3(pose.arm_l_pitch, 0.0, 0.0),
        );
        let arm_l = mats[Part::ArmLUpper.index()];
        set(
            &mut mats,
            Part::ArmLFore,
            arm_l,
            vec3(pose.arm_l_elbow, 0.0, 0.0),
        );

        set(
            &mut mats,
            Part::ArmRUpper,
            torso,
            vec3(pose.arm_r_pitch, 0.0, 0.0),
        );
        let arm_r = mats[Part::ArmRUpper.index()];
        set(
            &mut mats,
            Part::ArmRFore,
            arm_r,
            vec3(pose.arm_r_elbow, 0.0, 0.0),
        );
        let arm_r_fore = mats[Part::ArmRFore.index()];
        set(
            &mut mats,
            Part::GunR,
            arm_r_fore,
            vec3(pose.gun_pitch, 0.0, pose.gun_roll),
        );

        set(
            &mut mats,
            Part::LegLUpper,
            pelvis,
            vec3(pose.leg_l_hip, 0.0, 0.0),
        );
        let leg_l = mats[Part::LegLUpper.index()];
        set(
            &mut mats,
            Part::LegLLower,
            leg_l,
            vec3(pose.leg_l_knee, 0.0, 0.0),
        );

        set(
            &mut mats,
            Part::LegRUpper,
            pelvis,
            vec3(pose.leg_r_hip, 0.0, 0.0),
        );
        let leg_r = mats[Part::LegRUpper.index()];
        set(
            &mut mats,
            Part::LegRLower,
            leg_r,
            vec3(pose.leg_r_knee, 0.0, 0.0),
        );

        set(
            &mut mats,
            Part::CapeUpper,
            torso,
            vec3(pose.cape_upper_pitch, 0.0, pose.cape_upper_roll),
        );
        let cape_upper = mats[Part::CapeUpper.index()];
        set(
            &mut mats,
            Part::CapeMid,
            cape_upper,
            vec3(pose.cape_mid_pitch, 0.0, pose.cape_mid_roll),
        );
        let cape_mid = mats[Part::CapeMid.index()];
        set(
            &mut mats,
            Part::CapeLower,
            cape_mid,
            vec3(pose.cape_lower_pitch, 0.0, pose.cape_lower_roll),
        );

        Rig { mats }
    }

    pub fn part(&self, part: Part) -> Mat4 {
        self.mats[part.index()]
    }

    /// World-space position of the disruptor emitter.
    pub fn muzzle(&self) -> Vec3 {
        self.part(Part::GunR).transform_point3(GUN_MUZZLE)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_pose_leaves_every_part_in_model_space() {
        let rig = Rig::new(Mat4::IDENTITY, &Pose::default());
        for part in Part::ALL {
            let p = part.pivot();
            let mapped = rig.part(part).transform_point3(p);
            assert!(
                (mapped - p).length() < 1e-5,
                "{} rest pivot moved to {mapped:?}",
                part.name()
            );
        }
        assert!((rig.muzzle() - GUN_MUZZLE).length() < 1e-5);
    }

    #[test]
    fn walk_pose_swings_limbs_and_moves_the_muzzle() {
        let rest = pose(&Anim::default());
        let walk = pose(&Anim {
            walk_phase: 1.2,
            move_amt: 1.0,
            aim: 1.0,
            recoil: 1.0,
            ..Default::default()
        });
        assert!(walk.leg_l_hip.abs() > 0.2);
        assert!(walk.arm_l_pitch.abs() > 0.1);
        assert!(walk.arm_r_pitch < rest.arm_r_pitch);
        assert!(walk.cape_lower_pitch > rest.cape_lower_pitch);

        let rest_rig = Rig::new(Mat4::IDENTITY, &rest);
        let aim_rig = Rig::new(Mat4::IDENTITY, &walk);
        assert!(
            (aim_rig.muzzle() - rest_rig.muzzle()).length() > 0.1,
            "aiming did not raise the disruptor"
        );
    }

    #[test]
    fn part_names_round_trip() {
        for part in Part::ALL {
            assert_eq!(Part::from_name(part.name()), Some(part));
        }
        assert_eq!(Part::from_name("not_a_part"), None);
    }

    #[test]
    fn base_transform_maps_the_feet_origin() {
        let root = base(vec3(2.0, 0.0, -3.0), 1.2, 1.15, 0.02);
        let p = root.transform_point3(Vec3::ZERO);
        assert!((p - vec3(2.0, 0.02, -3.0)).length() < 1e-5);
    }

    fn assert_part_pivots(label: &str, model: &Model) {
        let (min, max) = model.bounds();
        assert!(min.y.abs() < 0.01, "{label} origin is not at the feet");
        assert!(max.y > 1.78 && max.y < 1.92, "{label} height {:.3}", max.y);
        assert!(
            max.x > 0.14 && min.x < -0.14,
            "{label} model lost its side silhouette"
        );
        for (part, mesh) in &model.parts {
            assert!(
                mesh.vertices.len() <= u16::MAX as usize,
                "{label} {} exceeds u16",
                part.name()
            );
            assert!(!mesh.indices.is_empty(), "{label} {} is empty", part.name());
            let mut pmin = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let mut pmax = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &mesh.vertices {
                pmin = pmin.min(v.position);
                pmax = pmax.max(v.position);
            }
            let pivot = part.pivot();
            let slack = 0.035;
            assert!(
                pivot.x >= pmin.x - slack
                    && pivot.x <= pmax.x + slack
                    && pivot.y >= pmin.y - slack
                    && pivot.y <= pmax.y + slack
                    && pivot.z >= pmin.z - slack
                    && pivot.z <= pmax.z + slack,
                "{label} {} pivot {pivot:?} outside bbox {pmin:?}..{pmax:?}",
                part.name()
            );
        }
    }

    #[test]
    fn embedded_romulan_parts_match_the_export_contract() {
        const BODY: [Part; 12] = [
            Part::Pelvis,
            Part::Torso,
            Part::Head,
            Part::ArmLUpper,
            Part::ArmLFore,
            Part::ArmRUpper,
            Part::ArmRFore,
            Part::GunR,
            Part::LegLUpper,
            Part::LegLLower,
            Part::LegRUpper,
            Part::LegRLower,
        ];
        let cases = [
            (
                "SCOUT HD",
                include_str!("../assets/romulan_scout_hd.obj"),
                12,
                40_000..=65_000,
                false,
            ),
            (
                "SCOUT LOD",
                include_str!("../assets/romulan_scout_lod.obj"),
                12,
                6_000..=11_000,
                false,
            ),
            (
                "COMMANDER HD",
                include_str!("../assets/romulan_commander_hd.obj"),
                15,
                45_000..=70_000,
                true,
            ),
            (
                "COMMANDER LOD",
                include_str!("../assets/romulan_commander_lod.obj"),
                13,
                7_000..=13_000,
                true,
            ),
        ];
        for (label, source, expected_parts, tris, commander) in cases {
            let model = load_model(source);
            assert_eq!(model.parts.len(), expected_parts, "{label} part count");
            for part in BODY {
                assert!(
                    model.part(part).is_some(),
                    "{label} missing {}",
                    part.name()
                );
            }
            assert_eq!(
                model.part(Part::CapeUpper).is_some(),
                commander,
                "{label} cape"
            );
            if label == "COMMANDER HD" {
                assert!(model.part(Part::CapeMid).is_some());
                assert!(model.part(Part::CapeLower).is_some());
            }
            assert!(
                tris.contains(&model.triangles()),
                "{label} has {} triangles, expected {tris:?}",
                model.triangles()
            );
            for (part, mesh) in &model.parts {
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| (*i as usize) < mesh.vertices.len()),
                    "{label} {} has an out-of-range index",
                    part.name()
                );
            }
            println!(
                "{label}: {} parts, {} verts, {} tris",
                model.parts.len(),
                model.vertices(),
                model.triangles()
            );
            assert_part_pivots(label, &model);
        }
    }
}
