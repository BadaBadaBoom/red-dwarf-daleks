//! Rigged Red Dwarf guard models.
//!
//! The Simulant and Inquisitor are exported as named rigid parts so their
//! legs, arms, head and gun can be animated independently. The Wax Droid
//! remains a single mesh because it carries a blade rather than a gun.

use macroquad::prelude::*;

use crate::obj;

/// Every rigid part the guard exporter emits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Part {
    Pelvis = 0,
    Torso,
    Head,
    ArmL,
    ArmR,
    Gun,
    LegL,
    LegR,
}

impl Part {
    pub const ALL: [Part; 8] = [
        Part::Pelvis,
        Part::Torso,
        Part::Head,
        Part::ArmL,
        Part::ArmR,
        Part::Gun,
        Part::LegL,
        Part::LegR,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Part::Pelvis => "pelvis",
            Part::Torso => "torso",
            Part::Head => "head",
            Part::ArmL => "arm_l",
            Part::ArmR => "arm_r",
            Part::Gun => "gun",
            Part::LegL => "leg_l",
            Part::LegR => "leg_r",
        }
    }

    pub fn from_name(name: &str) -> Option<Part> {
        Part::ALL.into_iter().find(|part| part.name() == name)
    }
}

/// Per-model joint positions and muzzle point in model space.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    pub torso: Vec3,
    pub head: Vec3,
    pub arm_l: Vec3,
    pub arm_r: Vec3,
    pub gun: Vec3,
    pub leg_l: Vec3,
    pub leg_r: Vec3,
    /// Emitter point in model space, transformed by the gun part.
    pub muzzle: Vec3,
    pub gun_kick: f32,
    pub gun_back: f32,
}

pub const SIMULANT: Spec = Spec {
    torso: vec3(0.0, 1.08, 0.0),
    head: vec3(0.0, 1.62, -0.005),
    arm_l: vec3(-0.37, 1.475, 0.01),
    arm_r: vec3(0.37, 1.475, 0.01),
    gun: vec3(0.065, 1.141, 0.30),
    leg_l: vec3(-0.152, 1.00, 0.0),
    leg_r: vec3(0.152, 1.00, 0.0),
    muzzle: vec3(0.055, 1.212, 0.843),
    gun_kick: 0.38,
    gun_back: 0.075,
};

pub const INQUISITOR: Spec = Spec {
    torso: vec3(0.0, 1.39, 0.0),
    head: vec3(0.0, 1.80, -0.01),
    arm_l: vec3(-0.47, 1.855, 0.0),
    arm_r: vec3(0.47, 1.855, 0.0),
    gun: vec3(0.535, 1.30, 0.145),
    leg_l: vec3(-0.14, 1.39, 0.0),
    leg_r: vec3(0.14, 1.39, 0.0),
    muzzle: vec3(0.535, 2.43, 0.26),
    gun_kick: 0.18,
    gun_back: 0.030,
};

/// A Blender-authored guard split into rigid parts.
pub struct Model {
    pub parts: Vec<(Part, Mesh)>,
}

impl Model {
    #[allow(dead_code)]
    pub fn triangles(&self) -> usize {
        self.parts
            .iter()
            .map(|(_, mesh)| mesh.indices.len() / 3)
            .sum()
    }

    #[allow(dead_code)]
    pub fn bounds(&self) -> (Vec3, Vec3) {
        let mut min = Vec3::splat(f32::INFINITY);
        let mut max = Vec3::splat(f32::NEG_INFINITY);
        for (_, mesh) in &self.parts {
            for v in &mesh.vertices {
                min = min.min(v.position);
                max = max.max(v.position);
            }
        }
        (min, max)
    }
}

pub fn load_model(source: &str) -> Model {
    let mut parts: Vec<(Part, Mesh)> = Vec::new();
    for object in obj::load_obj_parts(source) {
        let part = Part::from_name(&object.name).unwrap_or_else(|| {
            panic!(
                "unknown Red Dwarf guard part {:?}; expected one of {:?}",
                object.name,
                Part::ALL.map(Part::name)
            )
        });
        assert!(
            !parts.iter().any(|(existing, _)| *existing == part),
            "duplicate Red Dwarf guard part {:?}",
            object.name
        );
        parts.push((part, object.mesh));
    }
    assert_eq!(
        parts.len(),
        Part::ALL.len(),
        "Red Dwarf guard must export every rigid part"
    );
    Model { parts }
}

#[derive(Clone, Copy, Default)]
pub struct Anim {
    pub walk_phase: f32,
    pub move_amt: f32,
    pub aim: f32,
    pub recoil: f32,
    pub lean: f32,
    pub look_yaw: f32,
    pub look_pitch: f32,
}

pub fn base(pos: Vec3, yaw: f32, scale: f32, bob: f32) -> Mat4 {
    Mat4::from_translation(pos + Vec3::Y * bob)
        * Mat4::from_rotation_y(yaw)
        * Mat4::from_scale(Vec3::splat(scale))
}

fn about(pivot: Vec3, rotation: Mat4) -> Mat4 {
    Mat4::from_translation(pivot) * rotation * Mat4::from_translation(-pivot)
}

/// Per-frame rigid pose for a Simulant or Inquisitor.
pub struct Rig {
    base: Mat4,
    spec: Spec,
    anim: Anim,
}

impl Rig {
    pub fn new(base: Mat4, spec: Spec, anim: Anim) -> Self {
        Self { base, spec, anim }
    }

    fn torso(&self) -> Mat4 {
        let sway = (self.anim.walk_phase * 2.0).sin() * 0.025 * self.anim.move_amt;
        about(
            self.spec.torso,
            Mat4::from_rotation_z(-self.anim.lean * 0.06)
                * Mat4::from_rotation_x(sway)
                * Mat4::from_rotation_y((self.anim.walk_phase).sin() * 0.03 * self.anim.move_amt),
        )
    }

    fn head(&self) -> Mat4 {
        self.torso()
            * about(
                self.spec.head,
                Mat4::from_rotation_y(self.anim.look_yaw.clamp(-0.8, 0.8) * 0.55)
                    * Mat4::from_rotation_x(-self.anim.look_pitch.clamp(-0.6, 0.6) * 0.35),
            )
    }

    fn swing(&self) -> f32 {
        (self.anim.walk_phase).sin() * 0.55 * self.anim.move_amt
    }

    fn arm_l(&self) -> Mat4 {
        self.torso()
            * about(
                self.spec.arm_l,
                Mat4::from_rotation_x(self.swing() * 0.55 - self.anim.aim * 0.55),
            )
    }

    fn arm_r(&self) -> Mat4 {
        self.torso()
            * about(
                self.spec.arm_r,
                Mat4::from_rotation_x(
                    -self.swing() * 0.55 - self.anim.aim * 0.62 + self.anim.recoil * 0.20,
                ),
            )
    }

    fn gun(&self) -> Mat4 {
        let kick = self.anim.recoil;
        self.arm_r()
            * about(
                self.spec.gun,
                Mat4::from_rotation_x(-kick * self.spec.gun_kick),
            )
            * Mat4::from_translation(vec3(0.0, 0.0, -kick * self.spec.gun_back))
    }

    fn leg_l(&self) -> Mat4 {
        self.torso() * about(self.spec.leg_l, Mat4::from_rotation_x(self.swing()))
    }

    fn leg_r(&self) -> Mat4 {
        self.torso() * about(self.spec.leg_r, Mat4::from_rotation_x(-self.swing()))
    }

    pub fn part(&self, part: Part) -> Mat4 {
        let local = match part {
            Part::Pelvis => Mat4::IDENTITY,
            Part::Torso => self.torso(),
            Part::Head => self.head(),
            Part::ArmL => self.arm_l(),
            Part::ArmR => self.arm_r(),
            Part::Gun => self.gun(),
            Part::LegL => self.leg_l(),
            Part::LegR => self.leg_r(),
        };
        self.base * local
    }

    pub fn muzzle(&self) -> Vec3 {
        (self.base * self.gun()).transform_point3(self.spec.muzzle)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn guard_assets_export_the_rig_contract() {
        let cases = [
            (
                "simulant hd",
                include_str!("../assets/rd_simulant_hd.obj"),
                2.12,
            ),
            (
                "simulant lod",
                include_str!("../assets/rd_simulant_lod.obj"),
                2.12,
            ),
            (
                "inquisitor hd",
                include_str!("../assets/rd_inquisitor_hd.obj"),
                2.70,
            ),
            (
                "inquisitor lod",
                include_str!("../assets/rd_inquisitor_lod.obj"),
                2.70,
            ),
        ];
        for (name, source, height) in cases {
            let model = load_model(source);
            assert_eq!(model.parts.len(), Part::ALL.len(), "{name}");
            let (min, max) = model.bounds();
            assert!(min.y.abs() < 0.01, "{name} feet origin: {min:?}");
            assert!(
                (max.y - height).abs() < 0.03,
                "{name} height {} expected {height}",
                max.y
            );
            for part in Part::ALL {
                assert!(
                    model.parts.iter().any(|(id, _)| *id == part),
                    "{name} missing {:?}",
                    part
                );
            }
        }
    }

    #[test]
    fn walking_and_firing_move_the_rig_and_gun() {
        let still = Rig::new(
            Mat4::IDENTITY,
            SIMULANT,
            Anim {
                walk_phase: 0.0,
                move_amt: 0.0,
                aim: 0.0,
                recoil: 0.0,
                ..Default::default()
            },
        );
        let walking = Rig::new(
            Mat4::IDENTITY,
            SIMULANT,
            Anim {
                walk_phase: 1.7,
                move_amt: 1.0,
                aim: 0.0,
                recoil: 0.0,
                ..Default::default()
            },
        );
        let firing = Rig::new(
            Mat4::IDENTITY,
            SIMULANT,
            Anim {
                walk_phase: 0.0,
                move_amt: 0.0,
                aim: 1.0,
                recoil: 1.0,
                ..Default::default()
            },
        );
        let leg_delta = (walking.part(Part::LegL).transform_point3(Vec3::ZERO)
            - still.part(Part::LegL).transform_point3(Vec3::ZERO))
        .length();
        assert!(leg_delta > 0.05, "legs do not walk: {leg_delta}");
        let still_muzzle = still.muzzle();
        let firing_muzzle = firing.muzzle();
        assert!(
            (firing_muzzle - still_muzzle).length() > 0.03,
            "gun does not recoil: {still_muzzle:?} -> {firing_muzzle:?}"
        );
    }
}
