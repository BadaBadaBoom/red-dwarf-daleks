//! Rigged humanoid faction models.
//!
//! The Klingon warrior and Gorn warrior are Blender-authored as named rigid
//! parts, so they can share the walk, aim, recoil and tail logic here. The
//! Romulan patrol keeps its own module because of the cape chain.

use macroquad::prelude::*;

use crate::obj;

/// Every rigid part the humanoid exporters can emit.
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
    LegLUpper,
    LegLLower,
    LegRUpper,
    LegRLower,
    Weapon,
    Tail1,
    Tail2,
}

impl Part {
    pub const ALL: [Part; 14] = [
        Part::Pelvis,
        Part::Torso,
        Part::Head,
        Part::ArmLUpper,
        Part::ArmLFore,
        Part::ArmRUpper,
        Part::ArmRFore,
        Part::LegLUpper,
        Part::LegLLower,
        Part::LegRUpper,
        Part::LegRLower,
        Part::Weapon,
        Part::Tail1,
        Part::Tail2,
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
            Part::LegLUpper => "leg_l_upper",
            Part::LegLLower => "leg_l_lower",
            Part::LegRUpper => "leg_r_upper",
            Part::LegRLower => "leg_r_lower",
            Part::Weapon => "weapon",
            Part::Tail1 => "tail_1",
            Part::Tail2 => "tail_2",
        }
    }

    pub fn from_name(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }

    pub fn pivot(self, spec: &Spec) -> Vec3 {
        match self {
            Part::Pelvis => spec.pelvis,
            Part::Torso => spec.torso,
            Part::Head => spec.head,
            Part::ArmLUpper => spec.arm_l_upper,
            Part::ArmLFore => spec.arm_l_fore,
            Part::ArmRUpper => spec.arm_r_upper,
            Part::ArmRFore => spec.arm_r_fore,
            Part::LegLUpper => spec.leg_l_upper,
            Part::LegLLower => spec.leg_l_lower,
            Part::LegRUpper => spec.leg_r_upper,
            Part::LegRLower => spec.leg_r_lower,
            Part::Weapon => spec.weapon,
            Part::Tail1 => spec.tail_1,
            Part::Tail2 => spec.tail_2,
        }
    }
}

/// Per-model joint positions and the disruptor/claw emitter point.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub pelvis: Vec3,
    pub torso: Vec3,
    pub head: Vec3,
    pub arm_l_upper: Vec3,
    pub arm_l_fore: Vec3,
    pub arm_r_upper: Vec3,
    pub arm_r_fore: Vec3,
    pub leg_l_upper: Vec3,
    pub leg_l_lower: Vec3,
    pub leg_r_upper: Vec3,
    pub leg_r_lower: Vec3,
    pub weapon: Vec3,
    pub tail_1: Vec3,
    pub tail_2: Vec3,
    /// Emitter point in model space, transformed by the right forearm.
    pub muzzle: Vec3,
}

pub const KLINGON: Spec = Spec {
    pelvis: vec3(0.0, 0.900, 0.0),
    torso: vec3(0.0, 1.020, 0.0),
    head: vec3(0.0, 1.530, 0.0),
    arm_l_upper: vec3(-0.220, 1.420, 0.0),
    arm_l_fore: vec3(-0.280, 1.200, 0.020),
    arm_r_upper: vec3(0.220, 1.420, 0.0),
    arm_r_fore: vec3(0.280, 1.200, 0.020),
    leg_l_upper: vec3(-0.110, 0.880, 0.0),
    leg_l_lower: vec3(-0.120, 0.510, 0.010),
    leg_r_upper: vec3(0.110, 0.880, 0.0),
    leg_r_lower: vec3(0.120, 0.510, 0.010),
    weapon: vec3(0.0, 1.300, -0.280),
    tail_1: Vec3::ZERO,
    tail_2: Vec3::ZERO,
    muzzle: vec3(0.335, 1.170, 0.710),
};

pub const GORN: Spec = Spec {
    pelvis: vec3(0.0, 1.030, 0.0),
    torso: vec3(0.0, 1.200, 0.0),
    head: vec3(0.0, 1.820, 0.0),
    arm_l_upper: vec3(-0.470, 1.530, 0.0),
    arm_l_fore: vec3(-0.570, 1.250, 0.040),
    arm_r_upper: vec3(0.470, 1.530, 0.0),
    arm_r_fore: vec3(0.570, 1.250, 0.040),
    leg_l_upper: vec3(-0.185, 1.020, 0.0),
    leg_l_lower: vec3(-0.185, 0.580, 0.005),
    leg_r_upper: vec3(0.185, 1.020, 0.0),
    leg_r_lower: vec3(0.185, 0.580, 0.005),
    weapon: Vec3::ZERO,
    tail_1: vec3(0.0, 1.020, -0.220),
    tail_2: vec3(0.0, 0.520, -0.620),
    muzzle: vec3(0.520, 0.940, 0.260),
};

/// A Blender-authored Klingon or Gorn split into rigid parts.
pub struct Model {
    pub parts: Vec<(Part, Mesh)>,
    #[allow(dead_code)]
    pub spec: Spec,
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

/// Load a grouped humanoid OBJ, mapping every named object onto a [`Part`].
pub fn load_model(source: &str, spec: Spec) -> Model {
    let mut parts: Vec<(Part, Mesh)> = Vec::new();
    for object in obj::load_obj_parts(source) {
        let part = Part::from_name(&object.name).unwrap_or_else(|| {
            panic!(
                "unknown humanoid part {:?}; expected one of {:?}",
                object.name,
                Part::ALL.map(Part::name)
            )
        });
        assert!(
            !parts.iter().any(|(existing, _)| *existing == part),
            "duplicate humanoid part {:?}",
            object.name
        );
        parts.push((part, object.mesh));
    }
    assert!(!parts.is_empty(), "humanoid model has no parts");
    Model { parts, spec }
}

/// Per-frame animation inputs shared by Klingon and Gorn.
#[derive(Clone, Copy, Default)]
pub struct Anim {
    pub walk_phase: f32,
    pub move_amt: f32,
    pub aim: f32,
    pub recoil: f32,
    pub hit: f32,
    pub lean: f32,
    pub look_yaw: f32,
    pub look_pitch: f32,
    pub time: f32,
    pub phase: f32,
}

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
    pub leg_l_hip: f32,
    pub leg_l_knee: f32,
    pub leg_r_hip: f32,
    pub leg_r_knee: f32,
    pub tail_1_pitch: f32,
    pub tail_1_yaw: f32,
    pub tail_2_pitch: f32,
    pub tail_2_yaw: f32,
}

pub fn pose(a: &Anim) -> Pose {
    let m = a.move_amt.clamp(0.0, 1.0);
    let aim = a.aim.clamp(0.0, 1.0);
    let recoil = a.recoil.clamp(0.0, 1.0);
    let hit = a.hit.clamp(0.0, 1.0);
    let lean = a.lean.clamp(-1.0, 1.0);
    let step = a.walk_phase.sin();
    let breathe = (a.time * 1.6 + a.phase).sin();
    let look_yaw = a.look_yaw.clamp(-1.2, 1.2);
    let look_pitch = a.look_pitch.clamp(-0.55, 0.55);

    let torso_pitch = 0.015 + m * 0.035 + breathe * 0.006 + hit * -0.13 + aim * 0.015;
    let torso_yaw = -step * 0.060 * m + lean * 0.040;
    let torso_roll = -lean * 0.050;
    let head_yaw = (look_yaw - torso_yaw * 0.55).clamp(-0.80, 0.80);
    let head_pitch = (-look_pitch - torso_pitch * 0.55 + hit * 0.10).clamp(-0.55, 0.55);

    let arm_l_pitch = -step * 0.38 * m + hit * 0.12;
    let arm_l_elbow = -0.08 - m * 0.15 * (0.5 + 0.5 * step) + hit * 0.10;
    let arm_r_pitch = step * 0.20 * m - aim * 0.35 - recoil * 0.35 + hit * 0.10;
    let arm_r_elbow = -0.05 - aim * 0.22 - recoil * 0.18 + hit * 0.06;

    let leg_l_hip = step * 0.55 * m + hit * 0.05;
    let leg_r_hip = -step * 0.55 * m;
    let leg_l_knee = (-step).max(0.0) * 0.90 * m + 0.03;
    let leg_r_knee = step.max(0.0) * 0.90 * m + 0.03;

    let tail_1_pitch = 0.03 + m * 0.06 + breathe * 0.006 + hit * 0.10;
    let tail_1_yaw = (step * 0.12 * m + lean * 0.10).clamp(-0.35, 0.35);
    let tail_2_pitch = 0.02 + m * 0.05 + breathe * 0.008;
    let tail_2_yaw = (step * 0.18 * m + lean * 0.16).clamp(-0.45, 0.45);

    Pose {
        pelvis_yaw: step * 0.045 * m,
        pelvis_roll: -lean * 0.040 - step * 0.020 * m,
        torso_pitch,
        torso_yaw,
        torso_roll,
        head_pitch,
        head_yaw,
        arm_l_pitch,
        arm_l_elbow,
        arm_r_pitch,
        arm_r_elbow,
        leg_l_hip,
        leg_r_hip,
        leg_l_knee,
        leg_r_knee,
        tail_1_pitch,
        tail_1_yaw,
        tail_2_pitch,
        tail_2_yaw,
    }
}

/// Root transform for a humanoid at `pos`, facing `yaw`.
pub fn base(pos: Vec3, yaw: f32, scale: f32, bob: f32) -> Mat4 {
    Mat4::from_translation(pos + vec3(0.0, bob, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}

pub struct Rig {
    mats: [Mat4; 14],
    spec: Spec,
}

impl Rig {
    pub fn new(root: Mat4, pose: &Pose, spec: Spec) -> Rig {
        let mut mats = [Mat4::IDENTITY; 14];
        let set = |mats: &mut [Mat4; 14], part: Part, parent: Mat4, angle: Vec3| {
            let pivot = part.pivot(&spec);
            let rot = Mat4::from_rotation_x(angle.x)
                * Mat4::from_rotation_y(angle.y)
                * Mat4::from_rotation_z(angle.z);
            mats[part.index()] =
                parent * Mat4::from_translation(pivot) * rot * Mat4::from_translation(-pivot);
        };

        set(
            &mut mats,
            Part::Pelvis,
            root,
            vec3(0.0, pose.pelvis_yaw, pose.pelvis_roll),
        );
        let pelvis = mats[Part::Pelvis.index()];

        set(
            &mut mats,
            Part::Torso,
            pelvis,
            vec3(pose.torso_pitch, pose.torso_yaw, pose.torso_roll),
        );
        let torso = mats[Part::Torso.index()];

        set(
            &mut mats,
            Part::Head,
            torso,
            vec3(pose.head_pitch, pose.head_yaw, 0.0),
        );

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

        // The bat'leth is strapped to the torso; the tail is a short chain.
        set(
            &mut mats,
            Part::Weapon,
            torso,
            vec3(0.0, 0.0, pose.torso_roll * 0.25),
        );
        set(
            &mut mats,
            Part::Tail1,
            pelvis,
            vec3(pose.tail_1_pitch, pose.tail_1_yaw, 0.0),
        );
        let tail_1 = mats[Part::Tail1.index()];
        set(
            &mut mats,
            Part::Tail2,
            tail_1,
            vec3(pose.tail_2_pitch, pose.tail_2_yaw, 0.0),
        );

        Rig { mats, spec }
    }

    pub fn part(&self, part: Part) -> Mat4 {
        self.mats[part.index()]
    }

    pub fn muzzle(&self) -> Vec3 {
        self.part(Part::ArmRFore).transform_point3(self.spec.muzzle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_pose_leaves_every_part_in_model_space() {
        for spec in [KLINGON, GORN] {
            let rig = Rig::new(Mat4::IDENTITY, &Pose::default(), spec);
            for part in Part::ALL {
                let p = part.pivot(&spec);
                let mapped = rig.part(part).transform_point3(p);
                assert!(
                    (mapped - p).length() < 1e-5,
                    "{} rest pivot moved to {mapped:?}",
                    part.name()
                );
            }
            assert!((rig.muzzle() - spec.muzzle).length() < 1e-5);
        }
    }

    #[test]
    fn walk_aim_and_tail_move_the_rig() {
        let anim = Anim {
            walk_phase: 1.2,
            move_amt: 1.0,
            aim: 1.0,
            recoil: 1.0,
            look_yaw: 0.8,
            look_pitch: 0.3,
            ..Default::default()
        };
        let p = pose(&anim);
        assert!(p.leg_l_hip.abs() > 0.2);
        assert!(p.arm_l_pitch.abs() > 0.1);
        assert!(p.arm_r_pitch < 0.0);
        assert!(p.tail_1_yaw.abs() > 0.01);
        let rest = Rig::new(Mat4::IDENTITY, &Pose::default(), KLINGON);
        let moving = Rig::new(Mat4::IDENTITY, &p, KLINGON);
        assert!((moving.muzzle() - rest.muzzle()).length() > 0.05);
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

    fn assert_muzzle_in_forearm(model: &Model, spec: Spec, label: &str) {
        let fore = model.part(Part::ArmRFore).expect("right forearm");
        let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        for v in &fore.vertices {
            min = min.min(v.position);
            max = max.max(v.position);
        }
        let m = spec.muzzle;
        assert!(
            m.x >= min.x - 0.02
                && m.x <= max.x + 0.02
                && m.y >= min.y - 0.02
                && m.y <= max.y + 0.02
                && m.z >= min.z - 0.02
                && m.z <= max.z + 0.02,
            "{label} muzzle {m:?} outside forearm bbox {min:?}..{max:?}"
        );
    }

    #[test]
    fn embedded_klingon_matches_the_export_contract() {
        let cases = [
            (
                "KLINGON HD",
                include_str!("../assets/klingon_hd.obj"),
                30_000..=40_000,
            ),
            (
                "KLINGON LOD",
                include_str!("../assets/klingon_lod.obj"),
                4_000..=6_000,
            ),
        ];
        for (label, source, tris) in cases {
            let model = load_model(source, KLINGON);
            assert_eq!(model.parts.len(), 12, "{label} part count");
            for part in Part::ALL {
                if part == Part::Tail1 || part == Part::Tail2 {
                    assert!(model.part(part).is_none(), "{label} has a tail");
                } else {
                    assert!(
                        model.part(part).is_some(),
                        "{label} missing {}",
                        part.name()
                    );
                }
            }
            assert!(
                tris.contains(&model.triangles()),
                "{label} has {} triangles, expected {tris:?}",
                model.triangles()
            );
            for (part, mesh) in &model.parts {
                assert!(
                    mesh.vertices.len() <= u16::MAX as usize,
                    "{label} {} exceeds u16",
                    part.name()
                );
                let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
                let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
                for v in &mesh.vertices {
                    min = min.min(v.position);
                    max = max.max(v.position);
                }
                let pivot = part.pivot(&KLINGON);
                let slack = 0.05;
                assert!(
                    pivot.x >= min.x - slack
                        && pivot.x <= max.x + slack
                        && pivot.y >= min.y - slack
                        && pivot.y <= max.y + slack
                        && pivot.z >= min.z - slack
                        && pivot.z <= max.z + slack,
                    "{label} {} pivot {pivot:?} outside bbox {min:?}..{max:?}",
                    part.name()
                );
            }
            let (min, max) = model.bounds();
            assert!(min.y.abs() < 0.01, "{label} feet are not at y=0");
            assert!(max.y > 1.75 && max.y < 1.85, "{label} height {:.3}", max.y);
            assert_muzzle_in_forearm(&model, KLINGON, label);
            println!(
                "{label}: {} parts, {} verts, {} tris",
                model.parts.len(),
                model.vertices(),
                model.triangles()
            );
        }
    }

    #[test]
    fn embedded_gorn_matches_the_export_contract() {
        let cases = [
            (
                "GORN HD",
                include_str!("../assets/gorn_hd.obj"),
                20_000..=40_000,
            ),
            (
                "GORN LOD",
                include_str!("../assets/gorn_lod.obj"),
                2_000..=5_000,
            ),
        ];
        for (label, source, tris) in cases {
            let model = load_model(source, GORN);
            assert_eq!(model.parts.len(), 13, "{label} part count");
            for part in [
                Part::Pelvis,
                Part::Torso,
                Part::Head,
                Part::ArmLUpper,
                Part::ArmLFore,
                Part::ArmRUpper,
                Part::ArmRFore,
                Part::LegLUpper,
                Part::LegLLower,
                Part::LegRUpper,
                Part::LegRLower,
                Part::Tail1,
                Part::Tail2,
            ] {
                assert!(
                    model.part(part).is_some(),
                    "{label} missing {}",
                    part.name()
                );
            }
            assert!(model.part(Part::Weapon).is_none(), "{label} has a weapon");
            assert!(
                tris.contains(&model.triangles()),
                "{label} has {} triangles, expected {tris:?}",
                model.triangles()
            );
            for (part, mesh) in &model.parts {
                assert!(
                    mesh.vertices.len() <= u16::MAX as usize,
                    "{label} {} exceeds u16",
                    part.name()
                );
                let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
                let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
                for v in &mesh.vertices {
                    min = min.min(v.position);
                    max = max.max(v.position);
                }
                let pivot = part.pivot(&GORN);
                let slack = 0.05;
                assert!(
                    pivot.x >= min.x - slack
                        && pivot.x <= max.x + slack
                        && pivot.y >= min.y - slack
                        && pivot.y <= max.y + slack
                        && pivot.z >= min.z - slack
                        && pivot.z <= max.z + slack,
                    "{label} {} pivot {pivot:?} outside bbox {min:?}..{max:?}",
                    part.name()
                );
            }
            let (min, max) = model.bounds();
            assert!(min.y.abs() < 0.01, "{label} feet are not at y=0");
            assert!(max.y > 2.02 && max.y < 2.20, "{label} height {:.3}", max.y);
            assert_muzzle_in_forearm(&model, GORN, label);
            println!(
                "{label}: {} parts, {} verts, {} tris",
                model.parts.len(),
                model.vertices(),
                model.triangles()
            );
        }
    }
}
