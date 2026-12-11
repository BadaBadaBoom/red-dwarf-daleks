//! Rigged Dalek models.
//!
//! The Blender build splits each Dalek variant into five rigid parts: the body,
//! dome, eyestalk and the two arms. The gameplay code rotates those parts
//! around their sockets for dome tracking, eyestalk aim, arm recoil and hit
//! flinches.

use macroquad::prelude::*;

use crate::obj;

/// Every rigid part the Dalek exporter emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Part {
    Body = 0,
    Dome,
    Eyestalk,
    ArmGun,
    ArmPlunger,
}

impl Part {
    pub const ALL: [Part; 5] = [
        Part::Body,
        Part::Dome,
        Part::Eyestalk,
        Part::ArmGun,
        Part::ArmPlunger,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            Part::Body => "body",
            Part::Dome => "dome",
            Part::Eyestalk => "eyestalk",
            Part::ArmGun => "arm_gun",
            Part::ArmPlunger => "arm_plunger",
        }
    }

    pub fn from_name(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }

    /// Joint position in model space, in game axes (+Y up, +Z forward).
    pub fn pivot(self, spec: &Spec) -> Vec3 {
        match self {
            Part::Body => Vec3::ZERO,
            Part::Dome => vec3(0.0, 1.300, 0.0),
            Part::Eyestalk => vec3(0.0, 1.400, 0.070),
            Part::ArmGun => vec3(-0.245 * spec.girth, 1.020, 0.110),
            Part::ArmPlunger => vec3(0.245 * spec.girth, 1.020, 0.110),
        }
    }
}

/// Per-variant geometry constants that differ from the base Drone.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    /// Radial multiplier used by the current procedural Dalek style table.
    pub girth: f32,
    /// Disruptor emitter position in model space, at the gun-arm tip.
    pub muzzle: Vec3,
}

/// Specs in `EnemyKind` order: Drone, Silver, Special, Supreme, Recon, Heavy,
/// Sentinel, Marksman.
pub const SPECS: [Spec; 8] = [
    Spec {
        girth: 1.00,
        muzzle: vec3(-0.300, 1.080, 0.490),
    },
    Spec {
        girth: 1.00,
        muzzle: vec3(-0.300, 1.080, 0.490),
    },
    Spec {
        girth: 1.00,
        muzzle: vec3(-0.300, 1.080, 0.490),
    },
    Spec {
        girth: 1.00,
        muzzle: vec3(-0.300, 1.080, 0.490),
    },
    Spec {
        girth: 0.88,
        muzzle: vec3(-0.264, 1.080, 0.490),
    },
    Spec {
        girth: 1.08,
        muzzle: vec3(-0.299, 1.085, 0.490),
    },
    Spec {
        girth: 1.10,
        muzzle: vec3(-0.330, 1.080, 0.490),
    },
    Spec {
        girth: 0.88,
        muzzle: vec3(-0.264, 1.100, 0.551),
    },
];

/// A Blender-authored Dalek variant split into rigid parts.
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

/// Load a grouped Dalek OBJ, mapping every named object onto a [`Part`].
pub fn load_model(source: &str, spec: Spec) -> Model {
    let mut parts: Vec<(Part, Mesh)> = Vec::new();
    for object in obj::load_obj_parts(source) {
        let part = Part::from_name(&object.name).unwrap_or_else(|| {
            panic!(
                "unknown Dalek part {:?}; expected one of {:?}",
                object.name,
                Part::ALL.map(Part::name)
            )
        });
        assert!(
            !parts.iter().any(|(existing, _)| *existing == part),
            "duplicate Dalek part {:?}",
            object.name
        );
        parts.push((part, object.mesh));
    }
    assert!(!parts.is_empty(), "Dalek model has no parts");
    Model { parts, spec }
}

/// Per-frame animation inputs for a Dalek.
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

/// Joint angles for one frame. All angles are radians.
#[derive(Clone, Copy, Default)]
pub struct Pose {
    pub body_roll: f32,
    pub body_pitch: f32,
    pub dome_yaw: f32,
    pub eyestalk_yaw: f32,
    pub eyestalk_pitch: f32,
    pub gun_pitch: f32,
    pub gun_yaw: f32,
    pub plunger_pitch: f32,
    pub plunger_yaw: f32,
}

pub fn pose(a: &Anim) -> Pose {
    let m = a.move_amt.clamp(0.0, 1.0);
    let aim = a.aim.clamp(0.0, 1.0);
    let recoil = a.recoil.clamp(0.0, 1.0);
    let hit = a.hit.clamp(0.0, 1.0);
    let lean = a.lean.clamp(-1.0, 1.0);
    let step = a.walk_phase.sin();
    let breathe = (a.time * 1.4 + a.phase).sin();
    let look_yaw = a.look_yaw.clamp(-1.2, 1.2);
    let look_pitch = a.look_pitch.clamp(-0.55, 0.55);

    // The dome does most of the turning; the eyestalk takes up the remainder
    // and pitches independently at the target.
    let dome_yaw = (look_yaw * 0.72 + recoil * 0.018).clamp(-0.95, 0.95);
    let eyestalk_yaw = (look_yaw - dome_yaw).clamp(-0.55, 0.55);
    let eyestalk_pitch = (-look_pitch + hit * 0.10 - breathe * 0.006).clamp(-0.45, 0.45);

    let body_roll = lean * 0.05 + step * 0.012 * m;
    let body_pitch = -hit * 0.10 + m * 0.02 + breathe * 0.004;
    // The gun arm kicks up and back on a shot and settles while aiming.
    let gun_pitch = -aim * 0.12 - recoil * 0.35;
    let gun_yaw = (look_yaw * 0.18).clamp(-0.28, 0.28);
    let plunger_pitch = step * 0.10 * m + hit * 0.16 + breathe * 0.008;
    let plunger_yaw = (look_yaw * 0.10).clamp(-0.20, 0.20);

    Pose {
        body_roll,
        body_pitch,
        dome_yaw,
        eyestalk_yaw,
        eyestalk_pitch,
        gun_pitch,
        gun_yaw,
        plunger_pitch,
        plunger_yaw,
    }
}

/// Root transform for a Dalek at `pos`, facing `yaw`, with hover height.
pub fn base(pos: Vec3, yaw: f32, scale: f32, hover: f32) -> Mat4 {
    Mat4::from_translation(pos + vec3(0.0, hover, 0.0))
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}

/// World matrices for every [`Part`] for one frame.
pub struct Rig {
    mats: [Mat4; 5],
    spec: Spec,
}

impl Rig {
    pub fn new(root: Mat4, pose: &Pose, spec: Spec) -> Rig {
        let mut mats = [Mat4::IDENTITY; 5];
        let set = |mats: &mut [Mat4; 5], part: Part, parent: Mat4, angle: Vec3| {
            let pivot = part.pivot(&spec);
            let rot = Mat4::from_rotation_x(angle.x)
                * Mat4::from_rotation_y(angle.y)
                * Mat4::from_rotation_z(angle.z);
            mats[part.index()] =
                parent * Mat4::from_translation(pivot) * rot * Mat4::from_translation(-pivot);
        };

        // Lean/flinch around a low body pivot so the base stays near the floor.
        let body_pivot = vec3(0.0, 0.50, 0.0);
        let body_rot =
            Mat4::from_rotation_x(pose.body_pitch) * Mat4::from_rotation_z(pose.body_roll);
        mats[Part::Body.index()] = root
            * Mat4::from_translation(body_pivot)
            * body_rot
            * Mat4::from_translation(-body_pivot);
        let body = mats[Part::Body.index()];

        set(&mut mats, Part::Dome, body, vec3(0.0, pose.dome_yaw, 0.0));
        let dome = mats[Part::Dome.index()];
        set(
            &mut mats,
            Part::Eyestalk,
            dome,
            vec3(pose.eyestalk_pitch, pose.eyestalk_yaw, 0.0),
        );
        set(
            &mut mats,
            Part::ArmGun,
            body,
            vec3(pose.gun_pitch, pose.gun_yaw, 0.0),
        );
        set(
            &mut mats,
            Part::ArmPlunger,
            body,
            vec3(pose.plunger_pitch, pose.plunger_yaw, 0.0),
        );

        Rig { mats, spec }
    }

    pub fn part(&self, part: Part) -> Mat4 {
        self.mats[part.index()]
    }

    /// World-space position of the gun-arm emitter.
    pub fn muzzle(&self) -> Vec3 {
        self.part(Part::ArmGun).transform_point3(self.spec.muzzle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rest_pose_leaves_every_part_in_model_space() {
        let spec = SPECS[0];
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

    #[test]
    fn look_and_recoil_move_the_dome_eyestalk_and_gun() {
        let spec = SPECS[0];
        let pose = pose(&Anim {
            aim: 1.0,
            recoil: 1.0,
            look_yaw: 0.9,
            look_pitch: 0.35,
            ..Default::default()
        });
        assert!(pose.dome_yaw.abs() > 0.3);
        assert!(pose.eyestalk_yaw.abs() > 0.05);
        assert!(pose.eyestalk_pitch < 0.0);
        assert!(pose.gun_pitch < 0.0);

        let rest = Rig::new(Mat4::IDENTITY, &Pose::default(), spec);
        let aimed = Rig::new(Mat4::IDENTITY, &pose, spec);
        assert!(
            (aimed.muzzle() - rest.muzzle()).length() > 0.1,
            "recoil did not move the muzzle"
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
    fn base_transform_maps_the_base_origin() {
        let root = base(vec3(2.0, 0.0, -3.0), 1.2, 1.15, 0.02);
        let p = root.transform_point3(Vec3::ZERO);
        assert!((p - vec3(2.0, 0.02, -3.0)).length() < 1e-5);
    }

    #[test]
    fn embedded_daleks_match_the_export_contract() {
        let cases = [
            (
                "DRONE",
                include_str!("../assets/dalek_drone_hd.obj"),
                0,
                19_000..=26_000,
            ),
            (
                "SILVER",
                include_str!("../assets/dalek_silver_hd.obj"),
                1,
                19_000..=26_000,
            ),
            (
                "SPECIAL",
                include_str!("../assets/dalek_special_hd.obj"),
                2,
                19_000..=26_000,
            ),
            (
                "SUPREME",
                include_str!("../assets/dalek_supreme_hd.obj"),
                3,
                19_000..=26_000,
            ),
            (
                "RECON",
                include_str!("../assets/dalek_recon_hd.obj"),
                4,
                18_000..=23_000,
            ),
            (
                "HEAVY",
                include_str!("../assets/dalek_heavy_hd.obj"),
                5,
                28_000..=33_000,
            ),
            (
                "SENTINEL",
                include_str!("../assets/dalek_sentinel_hd.obj"),
                6,
                29_000..=34_000,
            ),
            (
                "MARKSMAN",
                include_str!("../assets/dalek_marksman_hd.obj"),
                7,
                18_000..=23_000,
            ),
        ];
        for (label, source, spec_idx, tris) in cases {
            let spec = SPECS[spec_idx];
            let model = load_model(source, spec);
            assert_eq!(model.parts.len(), 5, "{label} part count");
            for part in Part::ALL {
                assert!(
                    model.part(part).is_some(),
                    "{label} missing {}",
                    part.name()
                );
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
                assert!(
                    mesh.indices
                        .iter()
                        .all(|i| (*i as usize) < mesh.vertices.len()),
                    "{label} {} has an out-of-range index",
                    part.name()
                );
                let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
                let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
                for v in &mesh.vertices {
                    min = min.min(v.position);
                    max = max.max(v.position);
                }
                let pivot = part.pivot(&spec);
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
            assert!(min.y.abs() < 0.01, "{label} base is not at y=0");
            assert!(max.y > 1.50 && max.y < 1.82, "{label} height {:.3}", max.y);
            assert!(max.x > 0.4 && min.x < -0.4, "{label} lost its width");
            let gun = model.part(Part::ArmGun).expect("gun part");
            assert!(
                spec.muzzle.x < 0.0,
                "{label} muzzle must be on the Dalek's right-hand gun side"
            );
            let mut gmin = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let mut gmax = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &gun.vertices {
                gmin = gmin.min(v.position);
                gmax = gmax.max(v.position);
            }
            let m = spec.muzzle;
            assert!(
                m.x >= gmin.x - 0.02
                    && m.x <= gmax.x + 0.02
                    && m.y >= gmin.y - 0.02
                    && m.y <= gmax.y + 0.02
                    && m.z >= gmin.z - 0.02
                    && m.z <= gmax.z + 0.02,
                "{label} muzzle {m:?} outside gun bbox {gmin:?}..{gmax:?}"
            );
            println!(
                "{label}: {} parts, {} verts, {} tris",
                model.parts.len(),
                model.vertices(),
                model.triangles()
            );
        }
    }
}
