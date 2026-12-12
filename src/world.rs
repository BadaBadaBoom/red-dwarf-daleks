use macroquad::prelude::*;

use crate::gfx::{Billboard, MeshBuilder, c8, col8, pal};
use crate::rng::Rng;
use crate::textures::Textures;

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub fn from_center_size(center: Vec3, size: Vec3) -> Self {
        let h = size * 0.5;
        Self {
            min: center - h,
            max: center + h,
        }
    }

    pub fn expanded(&self, e: f32) -> Self {
        Self {
            min: self.min - Vec3::splat(e),
            max: self.max + Vec3::splat(e),
        }
    }

    pub fn intersects_xz(&self, other: &Aabb) -> bool {
        self.min.x <= other.max.x
            && self.max.x >= other.min.x
            && self.min.z <= other.max.z
            && self.max.z >= other.min.z
    }

    pub fn circle_overlap_xz(&self, p: Vec3, r: f32) -> bool {
        let cx = p.x.clamp(self.min.x, self.max.x);
        let cz = p.z.clamp(self.min.z, self.max.z);
        let dx = p.x - cx;
        let dz = p.z - cz;
        dx * dx + dz * dz < r * r
    }
}

pub struct Glow {
    pub pos: Vec3,
    pub size: f32,
    pub color: Color,
    pub phase: f32,
    pub pulse: f32,
}

#[derive(Clone, Copy)]
pub struct CrateInstance {
    pub model: u8,
    pub pos: Vec3,
    pub size: Vec3,
}

/// One named room in a multi-section channel arena.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct SectionInfo {
    pub name: &'static str,
    pub center: Vec3,
    /// Half extents on the XZ plane, measured from `center`.
    pub half: Vec2,
}

/// Gameplay anchors for a multi-room channel arena. The renderer and enemy
/// director can use these without knowing the specific level layout.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ChannelLayout {
    pub sections: Vec<SectionInfo>,
    pub fuses: [Vec3; 3],
    pub console: Vec3,
    pub exit: Vec3,
}

/// Visual art direction for the seven-room Channel 01 deck. The room graph,
/// collision and gameplay anchors are identical for every style; only
/// materials, glow colour and non-blocking accent geometry change.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DeckStyle {
    #[default]
    Original,
    Doom,
    Portal,
}

impl DeckStyle {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "" | "original" | "diesel" | "red-dwarf" | "reddwarf" => Some(Self::Original),
            "doom" | "tech" | "tech-base" | "techbase" => Some(Self::Doom),
            "portal" | "test" | "test-chamber" | "chamber" => Some(Self::Portal),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Original => "ORIGINAL // DIESEL DECKS",
            Self::Doom => "TECH BASE // DOOM PASS",
            Self::Portal => "TEST CHAMBER // PORTAL PASS",
        }
    }

    pub fn hud(self) -> &'static str {
        match self {
            Self::Original => "CHANNEL 01 // RED DWARF",
            Self::Doom => "CHANNEL 01 // TECH BASE",
            Self::Portal => "CHANNEL 01 // TEST CHAMBER",
        }
    }

    /// Top-centre wave banner. The shipped art pass keeps its original text.
    pub fn wave_label(self) -> &'static str {
        match self {
            Self::Original => "CHANNEL 01 // DIESEL DECKS",
            Self::Doom => "CHANNEL 01 // TECH BASE",
            Self::Portal => "CHANNEL 01 // TEST CHAMBER",
        }
    }

    /// Intro banner subtitle shown under "CHANNEL 01".
    pub fn subtitle(self) -> &'static str {
        match self {
            Self::Original => "THE DIESEL DECKS // RED DWARF",
            Self::Doom => "TECH BASE // DOOM PASS",
            Self::Portal => "TEST CHAMBER // PORTAL PASS",
        }
    }

    /// Opening toast text.
    pub fn toast(self) -> &'static str {
        match self {
            Self::Original => "CHANNEL 01 // THE DIESEL DECKS",
            Self::Doom => "CHANNEL 01 // TECH BASE",
            Self::Portal => "CHANNEL 01 // TEST CHAMBER",
        }
    }
}

pub struct World {
    pub half_x: f32,
    pub half_z: f32,
    pub wall_h: f32,
    pub obstacles: Vec<Aabb>,
    pub meshes: Vec<Mesh>,
    pub glows: Vec<Glow>,
    pub vents: Vec<Vec3>,
    pub crates: Vec<CrateInstance>,
    pub player_spawn: Vec3,
    /// Top centre of the Drive Room navigation console, if this arena has one.
    /// Intended for future objective markers/interaction; the cargo bay leaves
    /// this as `None`.
    #[allow(dead_code)]
    pub nav_console: Option<Vec3>,
    /// Hand-placed enemy entry points for arenas that provide them. Empty for
    /// the cargo bay, which keeps using its procedural edge spawning.
    pub enemy_spawn_markers: Vec<Vec3>,
    /// Named sections and objective anchors for multi-room channel arenas.
    /// Single-room generators leave this as `None`.
    pub channel: Option<ChannelLayout>,
    /// Visual art direction used for the Channel 01 deck.
    pub deck_style: DeckStyle,
}

impl World {
    pub fn generate(textures: &Textures, rng: &mut Rng) -> Self {
        let half_x = 18.5;
        let half_z = 12.5;
        let wall_h = 4.8;
        let ceiling = 4.65;
        let player_spawn = vec3(0.0, 0.0, 9.0);

        let mut floor_b = MeshBuilder::new();
        let mut wall_b = MeshBuilder::new();
        let mut ceiling_b = MeshBuilder::new();
        let crate_b = MeshBuilder::new();
        let mut hazard_b = MeshBuilder::new();
        let mut sign_b = MeshBuilder::new();
        let mut salvage_b = MeshBuilder::new();
        let mut warning_b = MeshBuilder::new();
        let mut detail_b = MeshBuilder::new();
        let mut emissive_b = MeshBuilder::new();
        let mut decal_b = MeshBuilder::new();
        let mut obstacles: Vec<Aabb> = Vec::new();
        let mut glows: Vec<Glow> = Vec::new();
        let mut vents: Vec<Vec3> = Vec::new();

        // ---------------------------------------------------------------- floor
        floor_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, 0.0, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // hazard border
        let e = 0.35;
        let hs = 1.6;
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, -half_z),
                vec3(-half_x, 0.012, -half_z + e),
                vec3(half_x, 0.012, -half_z + e),
                vec3(half_x, 0.012, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, e * hs),
                vec2(half_x * 2.0 * hs, e * hs),
                vec2(half_x * 2.0 * hs, 0.0),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, half_z - e),
                vec3(half_x, 0.012, half_z - e),
                vec3(half_x, 0.012, half_z),
                vec3(-half_x, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * hs, 0.0),
                vec2(half_x * 2.0 * hs, e * hs),
                vec2(0.0, e * hs),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, -half_z),
                vec3(-half_x + e, 0.012, -half_z),
                vec3(-half_x + e, 0.012, half_z),
                vec3(-half_x, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(e * hs, 0.0),
                vec2(e * hs, half_z * 2.0 * hs),
                vec2(0.0, half_z * 2.0 * hs),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(half_x - e, 0.012, -half_z),
                vec3(half_x, 0.012, -half_z),
                vec3(half_x, 0.012, half_z),
                vec3(half_x - e, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(e * hs, 0.0),
                vec2(e * hs, half_z * 2.0 * hs),
                vec2(0.0, half_z * 2.0 * hs),
            ],
            pal::WHITE,
            false,
        );

        // amber guide strips set into the deck plating
        for x in [-10.5f32, 10.5] {
            emissive_b.box_full(
                vec3(x, 0.028, 0.0),
                vec3(0.055, 0.016, 18.0),
                Color::new(1.0, 0.34, 0.06, 1.0),
            );
            for k in -2..=2 {
                glows.push(Glow {
                    pos: vec3(x, 0.09, k as f32 * 4.0),
                    size: 0.30,
                    color: Color::new(1.0, 0.24, 0.04, 0.10),
                    phase: k as f32 * 1.3,
                    pulse: 0.18,
                });
            }
        }
        emissive_b.box_full(
            vec3(0.0, 0.028, 0.0),
            vec3(18.0, 0.016, 0.055),
            Color::new(0.9, 0.26, 0.04, 1.0),
        );

        // --------------------------------------------------------------- ceiling
        ceiling_b.quad(
            [
                vec3(-half_x, ceiling, -half_z),
                vec3(half_x, ceiling, -half_z),
                vec3(half_x, ceiling, half_z),
                vec3(-half_x, ceiling, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * 0.5, 0.0),
                vec2(half_x * 2.0 * 0.5, half_z * 2.0 * 0.5),
                vec2(0.0, half_z * 2.0 * 0.5),
            ],
            pal::WHITE,
            false,
        );

        // ----------------------------------------------------------------- walls
        let uv = 0.4;
        wall_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, wall_h, half_z),
                vec3(half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, wall_h, half_z),
                vec3(half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );

        // wall ribs, base plates and pipes
        let dark_steel = Color::new(0.13, 0.15, 0.17, 1.0);
        let pipe_red = Color::new(0.32, 0.12, 0.09, 1.0);
        let pipe_green = Color::new(0.13, 0.20, 0.14, 1.0);
        for x in (-16..=16).step_by(4) {
            let x = x as f32;
            detail_b.box_full(
                vec3(x, wall_h * 0.5, -half_z + 0.11),
                vec3(0.24, wall_h, 0.18),
                dark_steel,
            );
            detail_b.box_full(
                vec3(x, wall_h * 0.5, half_z - 0.11),
                vec3(0.24, wall_h, 0.18),
                dark_steel,
            );
        }
        for z in (-10..=10).step_by(4) {
            let z = z as f32;
            detail_b.box_full(
                vec3(-half_x + 0.11, wall_h * 0.5, z),
                vec3(0.18, wall_h, 0.24),
                dark_steel,
            );
            detail_b.box_full(
                vec3(half_x - 0.11, wall_h * 0.5, z),
                vec3(0.18, wall_h, 0.24),
                dark_steel,
            );
        }
        // long pipes on back/front walls
        for (y, r, c) in [(3.30, 0.075, pipe_red), (3.52, 0.05, pipe_green)] {
            detail_b.cylinder_between(
                vec3(-half_x + 0.4, y, -half_z + 0.2),
                vec3(half_x - 0.4, y, -half_z + 0.2),
                r,
                10,
                c,
                false,
            );
            detail_b.cylinder_between(
                vec3(-half_x + 0.4, y, half_z - 0.2),
                vec3(half_x - 0.4, y, half_z - 0.2),
                r,
                10,
                c,
                false,
            );
        }
        // ceiling trusses and lamps
        for z in (-10..=10).step_by(5) {
            let z = z as f32;
            detail_b.box_full(
                vec3(0.0, ceiling - 0.12, z),
                vec3(half_x * 2.0, 0.18, 0.26),
                Color::new(0.09, 0.11, 0.13, 1.0),
            );
        }
        let lamp_positions = [
            vec3(-9.0, ceiling - 0.05, -7.0),
            vec3(9.0, ceiling - 0.05, -7.0),
            vec3(-9.0, ceiling - 0.05, 0.0),
            vec3(9.0, ceiling - 0.05, 0.0),
            vec3(-9.0, ceiling - 0.05, 7.0),
            vec3(9.0, ceiling - 0.05, 7.0),
        ];
        for p in lamp_positions {
            emissive_b.box_full(p, vec3(2.0, 0.06, 0.20), Color::new(0.45, 0.7, 0.75, 1.0));
            glows.push(Glow {
                pos: p - vec3(0.0, 0.18, 0.0),
                size: 1.05,
                color: Color::new(0.30, 0.6, 0.7, 0.10),
                phase: p.x,
                pulse: 0.15,
            });
        }

        // red warning strips at waist height
        let strip_y = 2.45;
        for (a, b) in [
            (
                vec3(-half_x + 0.5, strip_y, -half_z + 0.06),
                vec3(half_x - 0.5, strip_y, -half_z + 0.06),
            ),
            (
                vec3(-half_x + 0.5, strip_y, half_z - 0.06),
                vec3(half_x - 0.5, strip_y, half_z - 0.06),
            ),
            (
                vec3(-half_x + 0.06, strip_y, -half_z + 0.5),
                vec3(-half_x + 0.06, strip_y, half_z - 0.5),
            ),
            (
                vec3(half_x - 0.06, strip_y, -half_z + 0.5),
                vec3(half_x - 0.06, strip_y, half_z - 0.5),
            ),
        ] {
            let len = (b - a).length();
            let mid = (a + b) * 0.5;
            let rot = if (b.x - a.x).abs() > (b.z - a.z).abs() {
                Quat::IDENTITY
            } else {
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
            };
            emissive_b.box_rot(
                mid + vec3(0.0, 0.04, 0.0),
                vec3(len, 0.06, 0.035),
                rot,
                pal::RED,
            );
            let glow_n = 5;
            for i in 0..glow_n {
                let t = (i as f32 + 0.5) / glow_n as f32;
                let p = a + (b - a) * t + vec3(0.0, 0.04, 0.0);
                glows.push(Glow {
                    pos: p,
                    size: 0.32,
                    color: Color::new(0.9, 0.08, 0.04, 0.30),
                    phase: i as f32 * 1.7,
                    pulse: 0.35,
                });
            }
        }

        // back wall sign
        let sign_w = 8.8;
        let sign_h = 2.2;
        sign_b.quad(
            [
                vec3(-sign_w / 2.0, 3.05 - sign_h / 2.0, -half_z + 0.14),
                vec3(sign_w / 2.0, 3.05 - sign_h / 2.0, -half_z + 0.14),
                vec3(sign_w / 2.0, 3.05 + sign_h / 2.0, -half_z + 0.14),
                vec3(-sign_w / 2.0, 3.05 + sign_h / 2.0, -half_z + 0.14),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        detail_b.box_full(
            vec3(0.0, 3.05, -half_z + 0.09),
            vec3(sign_w + 0.22, 0.10, 0.10),
            dark_steel,
        );
        detail_b.box_full(
            vec3(0.0, 3.05 - sign_h / 2.0 - 0.05, -half_z + 0.09),
            vec3(sign_w + 0.22, 0.10, 0.10),
            dark_steel,
        );

        // Starfleet salvage placard: a small TOS homage on the back wall.
        let salvage_w = 4.4;
        let salvage_h = 1.6;
        let salvage_x = 7.6;
        salvage_b.quad(
            [
                vec3(
                    salvage_x - salvage_w / 2.0,
                    3.05 - salvage_h / 2.0,
                    -half_z + 0.14,
                ),
                vec3(
                    salvage_x + salvage_w / 2.0,
                    3.05 - salvage_h / 2.0,
                    -half_z + 0.14,
                ),
                vec3(
                    salvage_x + salvage_w / 2.0,
                    3.05 + salvage_h / 2.0,
                    -half_z + 0.14,
                ),
                vec3(
                    salvage_x - salvage_w / 2.0,
                    3.05 + salvage_h / 2.0,
                    -half_z + 0.14,
                ),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        for y in [3.05 - salvage_h / 2.0 - 0.04, 3.05 + salvage_h / 2.0 + 0.04] {
            detail_b.box_full(
                vec3(salvage_x, y, -half_z + 0.09),
                vec3(salvage_w + 0.14, 0.08, 0.08),
                dark_steel,
            );
        }

        // warning sign on the front wall
        let warn_w = 4.6;
        let warn_h = 2.3;
        warning_b.quad(
            [
                vec3(7.0 + warn_w / 2.0, 2.75 - warn_h / 2.0, half_z - 0.14),
                vec3(7.0 - warn_w / 2.0, 2.75 - warn_h / 2.0, half_z - 0.14),
                vec3(7.0 - warn_w / 2.0, 2.75 + warn_h / 2.0, half_z - 0.14),
                vec3(7.0 + warn_w / 2.0, 2.75 + warn_h / 2.0, half_z - 0.14),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // ------------------------------------------------------------- pillars
        let pillar_positions = [
            vec2(-9.5, -6.0),
            vec2(9.5, -6.0),
            vec2(-9.5, 6.0),
            vec2(9.5, 6.0),
        ];
        for p in pillar_positions {
            let center = vec3(p.x, ceiling * 0.5, p.y);
            detail_b.cylinder_between(
                vec3(p.x, 0.0, p.y),
                vec3(p.x, ceiling, p.y),
                0.55,
                16,
                Color::new(0.16, 0.18, 0.20, 1.0),
                false,
            );
            detail_b.cylinder_between(
                vec3(p.x, 0.0, p.y),
                vec3(p.x, 0.25, p.y),
                0.68,
                16,
                dark_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(p.x, 1.15, p.y),
                vec3(p.x, 1.24, p.y),
                0.62,
                16,
                pal::RED,
                true,
            );
            obstacles.push(Aabb::from_center_size(
                vec3(p.x, 1.5, p.y),
                vec3(1.1, 3.0, 1.1),
            ));
            let _ = center;
        }

        // ---------------------------------------- salvage bay and service crawl
        // These AABBs are registered before the procedural crate pass so random
        // cargo never spawns inside the new bay, corridor or console footprints.
        let bay_wall = Color::new(0.18, 0.21, 0.23, 1.0);
        let bay_trim = Color::new(0.31, 0.34, 0.36, 1.0);
        let bay_screen = Color::new(0.10, 0.52, 0.48, 1.0);
        let bay_amber = Color::new(1.0, 0.46, 0.08, 1.0);
        let bay_h = 3.15;

        // Left-wall salvage bay: return walls to the hull, a partition with a
        // 2.2 m door, and a header carrying the bay stencil.
        let bay_x = -14.55;
        let bay_z0 = -0.30;
        let bay_z1 = 4.70;
        let door_z0 = 1.15;
        let door_z1 = 3.35;
        for z in [bay_z0, bay_z1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(-16.55, bay_h * 0.5, z),
                vec3(3.90, bay_h, 0.26),
                bay_wall,
            );
        }
        for (z0, z1) in [(bay_z0, door_z0), (door_z1, bay_z1)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(bay_x, bay_h * 0.5, (z0 + z1) * 0.5),
                vec3(0.26, bay_h, z1 - z0),
                bay_wall,
            );
        }
        detail_b.box_full(
            vec3(bay_x, 2.86, (door_z0 + door_z1) * 0.5),
            vec3(0.30, 0.58, door_z1 - door_z0),
            bay_trim,
        );
        detail_b.box_full(
            vec3(bay_x + 0.02, 0.10, (door_z0 + door_z1) * 0.5),
            vec3(0.34, 0.20, door_z1 - door_z0 + 0.18),
            dark_steel,
        );
        emissive_b.box_full(
            vec3(bay_x + 0.155, 2.53, (door_z0 + door_z1) * 0.5),
            vec3(0.035, 0.055, 2.02),
            bay_amber,
        );
        hazard_b.quad(
            [
                vec3(bay_x - 0.20, 0.018, door_z0 - 0.10),
                vec3(bay_x - 0.20, 0.018, door_z1 + 0.10),
                vec3(bay_x + 0.20, 0.018, door_z1 + 0.10),
                vec3(bay_x + 0.20, 0.018, door_z0 - 0.10),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, 2.4 * 1.6),
                vec2(0.4 * 1.6, 2.4 * 1.6),
                vec2(0.4 * 1.6, 0.0),
            ],
            pal::WHITE,
            false,
        );
        // Bay fixtures.
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(-17.15, 0.0, 2.25),
            std::f32::consts::FRAC_PI_2,
            1.90,
            0.66,
            bay_screen,
            bay_amber,
            bay_trim,
            dark_steel,
            0.4,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(-18.16, 0.0, 0.78),
            std::f32::consts::FRAC_PI_2,
            1.05,
            0.50,
            1.90,
            bay_wall,
            dark_steel,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(-18.16, 0.0, 3.96),
            std::f32::consts::FRAC_PI_2,
            1.05,
            0.50,
            1.90,
            bay_wall,
            dark_steel,
        );
        add_cable_spool(
            &mut detail_b,
            &mut obstacles,
            vec3(-16.15, 0.0, 0.50),
            std::f32::consts::FRAC_PI_2,
            bay_trim,
            Color::new(0.24, 0.16, 0.09, 1.0),
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(-16.90, 0.0, 4.08),
            0.32,
            1.02,
            Color::new(0.24, 0.30, 0.22, 1.0),
            bay_amber,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(-16.30, 0.0, -0.25),
            0.0,
            Color::new(0.55, 0.07, 0.04, 1.0),
            bay_amber,
        );
        emissive_b.box_full(
            vec3(-16.70, 3.06, 2.25),
            vec3(1.30, 0.045, 0.32),
            Color::new(0.36, 0.72, 0.74, 1.0),
        );
        glows.push(Glow {
            pos: vec3(-16.70, 2.96, 2.25),
            size: 0.70,
            color: Color::new(0.20, 0.60, 0.62, 0.10),
            phase: 0.7,
            pulse: 0.14,
        });
        add_extinguisher(
            &mut detail_b,
            vec3(18.32, 0.0, 9.40),
            -std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            bay_amber,
        );
        add_decal(
            &mut decal_b,
            vec3(bay_x + 0.165, 2.87, 2.25),
            std::f32::consts::FRAC_PI_2,
            1.35,
            0.45,
            0,
        );
        add_decal(
            &mut decal_b,
            vec3(-16.62, 1.62, -0.155),
            0.0,
            0.55,
            0.55,
            11,
        );
        // A small containment placard above the 42 stencil.
        panel_quad(
            &mut warning_b,
            vec3(-16.62, 2.42, -0.145),
            0.0,
            1.35,
            0.68,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // Front-right service corridor: a 1.95 m-wide crawl between the hull and
        // a ribbed partition, with a central door and an open far end.
        let corr_z = 10.42;
        let corr_t = 0.26;
        let corr_x0 = 11.60;
        let corr_x1 = 18.50;
        let corr_h = 3.30;
        solid_box(
            &mut detail_b,
            &mut obstacles,
            vec3(corr_x0, corr_h * 0.5, (corr_z + half_z) * 0.5),
            vec3(corr_t, corr_h, half_z - corr_z),
            bay_wall,
        );
        for (x0, x1) in [(11.60f32, 14.20f32), (16.20, 17.00)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, corr_h * 0.5, corr_z),
                vec3(x1 - x0, corr_h, corr_t),
                bay_wall,
            );
        }
        // Ribs and a low cable tray above the doorway.
        for x in [12.20f32, 13.30, 16.45, 16.85] {
            detail_b.box_full(
                vec3(x, corr_h * 0.46, corr_z - 0.16),
                vec3(0.16, corr_h * 0.80, 0.10),
                bay_trim,
            );
        }
        detail_b.box_full(
            vec3((corr_x0 + corr_x1) * 0.5, 4.08, corr_z),
            vec3(corr_x1 - corr_x0, 0.14, 0.34),
            bay_trim,
        );
        emissive_b.box_full(
            vec3(15.20, 3.92, corr_z - 0.02),
            vec3(1.55, 0.045, 0.10),
            Color::new(0.32, 0.66, 0.70, 1.0),
        );
        glows.push(Glow {
            pos: vec3(15.20, 3.82, corr_z - 0.10),
            size: 0.72,
            color: Color::new(0.20, 0.55, 0.60, 0.09),
            phase: 2.2,
            pulse: 0.14,
        });
        emissive_b.box_full(
            vec3(15.00, 0.026, 11.55),
            vec3(5.60, 0.014, 0.055),
            bay_amber,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(14.85, 2.80, half_z - 0.10),
            std::f32::consts::PI,
            1.35,
            0.82,
            bay_trim,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(corr_x0 + 0.18, 1.85, 11.48),
            std::f32::consts::FRAC_PI_2,
            0.46,
            0.62,
            0.16,
            bay_trim,
            dark_steel,
            bay_amber,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(17.62, 1.75, half_z - 0.15),
            std::f32::consts::PI,
            0.42,
            0.56,
            0.15,
            bay_trim,
            dark_steel,
            bay_screen,
        );
        add_cable_run(
            &mut detail_b,
            vec3(11.95, 4.35, 11.10),
            vec3(18.20, 4.35, 11.10),
            0.16,
            0.035,
            dark_steel,
        );
        add_cable_run(
            &mut detail_b,
            vec3(11.95, 4.30, 11.62),
            vec3(18.20, 4.30, 11.62),
            0.12,
            0.028,
            pipe_green,
        );
        panel_quad(
            &mut warning_b,
            vec3(12.90, 2.10, corr_z - 0.145),
            std::f32::consts::PI,
            1.55,
            0.78,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        add_decal(
            &mut decal_b,
            vec3(17.95, 1.55, half_z - 0.145),
            std::f32::consts::PI,
            1.25,
            0.50,
            1,
        );
        add_decal(
            &mut decal_b,
            vec3(corr_x0 + 0.145, 1.44, 11.40),
            std::f32::consts::FRAC_PI_2,
            1.30,
            0.32,
            4,
        );

        // Freestanding consoles: right-wall duty desk and a rear salvage desk.
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(18.05, 0.0, -2.80),
            -std::f32::consts::FRAC_PI_2,
            1.80,
            0.62,
            Color::new(0.82, 0.40, 0.07, 1.0),
            bay_amber,
            bay_trim,
            dark_steel,
            1.2,
        );
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(-14.20, 0.0, -9.20),
            0.0,
            1.90,
            0.64,
            Color::new(0.10, 0.46, 0.58, 1.0),
            bay_screen,
            bay_trim,
            dark_steel,
            2.6,
        );
        add_tool_cart(
            &mut detail_b,
            &mut obstacles,
            vec3(-11.72, 0.0, -9.18),
            0.35,
            Color::new(0.34, 0.36, 0.33, 1.0),
            dark_steel,
            bay_amber,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(17.15, 0.0, -5.95),
            0.34,
            1.08,
            Color::new(0.30, 0.30, 0.22, 1.0),
            bay_trim,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(16.38, 0.0, -6.82),
            0.30,
            0.94,
            Color::new(0.22, 0.34, 0.34, 1.0),
            bay_amber,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-18.34, 1.90, 6.35),
            std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.16,
            bay_trim,
            dark_steel,
            bay_screen,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(-7.10, 2.95, -half_z + 0.10),
            0.0,
            1.40,
            0.82,
            bay_trim,
            dark_steel,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-8.80, 4.32, -11.70),
            vec3(7.20, 4.32, -11.70),
            0.18,
            0.032,
            dark_steel,
        );

        // -------------------------------------------------------------- crates
        let mut crates: Vec<CrateInstance> = Vec::new();
        let mut placed = 0;
        for _ in 0..120 {
            if placed >= 11 {
                break;
            }
            let w = rng.range(1.2, 2.7);
            let d = rng.range(1.2, 2.5);
            let h = rng.range(0.85, 1.8);
            let x = rng.range(-14.5, 14.5);
            let z = rng.range(-9.0, 8.0);
            if x.abs() < 4.0 && z.abs() < 3.5 {
                continue;
            }
            if (vec2(x, z) - vec2(player_spawn.x, player_spawn.z)).length() < 4.0 {
                continue;
            }
            let aabb = Aabb {
                min: vec3(x - w * 0.5, 0.0, z - d * 0.5),
                max: vec3(x + w * 0.5, h, z + d * 0.5),
            };
            if obstacles
                .iter()
                .any(|o| o.expanded(0.5).intersects_xz(&aabb))
            {
                continue;
            }
            obstacles.push(aabb);
            crates.push(CrateInstance {
                model: rng.usize(3) as u8,
                pos: vec3(x, 0.0, z),
                size: vec3(w, h, d),
            });
            placed += 1;
            if rng.chance(0.28) && h < 1.5 {
                let w2 = w * rng.range(0.45, 0.7);
                let d2 = d * rng.range(0.45, 0.7);
                let h2 = rng.range(0.45, 0.8);
                let ox = rng.range(-0.15, 0.15);
                let oz = rng.range(-0.15, 0.15);
                crates.push(CrateInstance {
                    model: rng.usize(3) as u8,
                    pos: vec3(x + ox, h, z + oz),
                    size: vec3(w2, h2, d2),
                });
                if let Some(o) = obstacles.last_mut() {
                    o.max.y = h + h2;
                }
            }
        }

        // floor vents
        for p in [
            vec3(-6.0, 0.02, -4.0),
            vec3(6.0, 0.02, 4.0),
            vec3(5.0, 0.02, -7.0),
        ] {
            detail_b.box_full(p, vec3(1.1, 0.025, 1.1), Color::new(0.06, 0.07, 0.08, 1.0));
            for i in 0..4 {
                detail_b.box_full(
                    p + vec3(-0.4 + i as f32 * 0.26, 0.02, 0.0),
                    vec3(0.08, 0.02, 1.0),
                    Color::new(0.22, 0.25, 0.27, 1.0),
                );
            }
            vents.push(p);
        }

        let mut meshes = Vec::new();
        meshes.push(floor_b.static_mesh(Some(textures.floor.clone())));
        meshes.push(wall_b.static_mesh(Some(textures.wall.clone())));
        meshes.push(ceiling_b.static_mesh(Some(textures.ceiling.clone())));
        meshes.push(crate_b.static_mesh(Some(textures.crate_tex.clone())));
        meshes.push(hazard_b.static_mesh(Some(textures.hazard.clone())));
        meshes.push(sign_b.static_mesh(Some(textures.sign.clone())));
        meshes.push(salvage_b.static_mesh(Some(textures.salvage_sign.clone())));
        meshes.push(warning_b.static_mesh(Some(textures.warning.clone())));
        meshes.push(decal_b.static_mesh(Some(textures.decals.clone())));
        meshes.push(detail_b.static_mesh(None));
        meshes.push(emissive_b.static_mesh(None));

        Self {
            half_x,
            half_z,
            wall_h,
            obstacles,
            meshes,
            glows,
            vents,
            crates,
            player_spawn,
            nav_console: None,
            enemy_spawn_markers: Vec::new(),
            channel: None,
            deck_style: DeckStyle::Original,
        }
    }

    /// Build the Drive Room arena: a raised navigation console under a large
    /// starfield viewscreen, with railed catwalks along both sides.
    ///
    /// The existing cargo-bay generator is untouched. Game/menu integration can
    /// opt into this arena later by calling this method in place of
    /// [`World::generate`].
    #[allow(dead_code)]
    pub fn generate_drive_room(textures: &Textures, rng: &mut Rng) -> Self {
        let half_x = 18.5;
        let half_z = 12.5;
        let wall_h = 4.8;
        let ceiling = 4.65;
        let player_spawn = vec3(0.0, 0.0, 8.40);
        let console_z = -2.6;
        let nav_console = vec3(0.0, 1.32, console_z);
        let enemy_spawn_markers = vec![
            vec3(-15.0, 0.0, -9.4),
            vec3(15.0, 0.0, -9.4),
            vec3(-15.0, 0.0, 9.4),
            vec3(15.0, 0.0, 9.4),
        ];

        let mut floor_b = MeshBuilder::new();
        let mut wall_b = MeshBuilder::new();
        let mut ceiling_b = MeshBuilder::new();
        let mut starfield_b = MeshBuilder::new();
        let mut sign_b = MeshBuilder::new();
        let mut warning_b = MeshBuilder::new();
        let mut hazard_b = MeshBuilder::new();
        let crate_b = MeshBuilder::new();
        let mut detail_b = MeshBuilder::new();
        let mut emissive_b = MeshBuilder::new();
        let mut decal_b = MeshBuilder::new();
        let mut obstacles: Vec<Aabb> = Vec::new();
        let mut crates: Vec<CrateInstance> = Vec::new();
        let mut glows: Vec<Glow> = Vec::new();
        let mut vents: Vec<Vec3> = Vec::new();

        let dark_steel = Color::new(0.10, 0.12, 0.15, 1.0);
        let mid_steel = Color::new(0.20, 0.24, 0.29, 1.0);
        let rail_steel = Color::new(0.34, 0.38, 0.40, 1.0);
        let warm_steel = Color::new(0.46, 0.41, 0.33, 1.0);
        let pipe_red = Color::new(0.42, 0.11, 0.07, 1.0);
        let pipe_green = Color::new(0.10, 0.24, 0.14, 1.0);
        let pipe_amber = Color::new(0.56, 0.31, 0.06, 1.0);
        let screen_blue = Color::new(0.08, 0.38, 0.60, 1.0);
        let screen_amber = Color::new(0.82, 0.40, 0.07, 1.0);
        let amber = Color::new(1.0, 0.46, 0.08, 1.0);
        let blue = Color::new(0.22, 0.56, 1.0, 1.0);

        // ---------------------------------------------------------------- floor
        floor_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, 0.0, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, 0.0),
            ],
            Color::new(0.86, 0.92, 1.0, 1.0),
            false,
        );

        // --------------------------------------------------------------- ceiling
        ceiling_b.quad(
            [
                vec3(-half_x, ceiling, -half_z),
                vec3(half_x, ceiling, -half_z),
                vec3(half_x, ceiling, half_z),
                vec3(-half_x, ceiling, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * 0.5, 0.0),
                vec2(half_x * 2.0 * 0.5, half_z * 2.0 * 0.5),
                vec2(0.0, half_z * 2.0 * 0.5),
            ],
            pal::WHITE,
            false,
        );

        // ----------------------------------------------------------------- walls
        let uv = 0.4;
        wall_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, wall_h, half_z),
                vec3(half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, wall_h, half_z),
                vec3(half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            pal::WHITE,
            false,
        );

        // Wall ribs, base skirting and corner conduits. Keep the viewscreen
        // and the front-wall sign/door clear of vertical ribs.
        for x in (-16..=16).step_by(4) {
            let x = x as f32;
            if x.abs() >= 16.0 {
                detail_b.box_full(
                    vec3(x, wall_h * 0.5, -half_z + 0.11),
                    vec3(0.24, wall_h, 0.18),
                    dark_steel,
                );
            }
            if x.abs() >= 8.0 {
                detail_b.box_full(
                    vec3(x, wall_h * 0.5, half_z - 0.11),
                    vec3(0.24, wall_h, 0.18),
                    dark_steel,
                );
            }
        }
        for z in (-10..=10).step_by(4) {
            let z = z as f32;
            detail_b.box_full(
                vec3(-half_x + 0.11, wall_h * 0.5, z),
                vec3(0.18, wall_h, 0.24),
                dark_steel,
            );
            detail_b.box_full(
                vec3(half_x - 0.11, wall_h * 0.5, z),
                vec3(0.18, wall_h, 0.24),
                dark_steel,
            );
        }
        for y in [0.22f32, 0.44] {
            detail_b.box_full(
                vec3(0.0, y, -half_z + 0.20),
                vec3(half_x * 2.0, 0.14, 0.20),
                dark_steel,
            );
            detail_b.box_full(
                vec3(0.0, y, half_z - 0.20),
                vec3(half_x * 2.0, 0.14, 0.20),
                dark_steel,
            );
            detail_b.box_full(
                vec3(-half_x + 0.20, y, 0.0),
                vec3(0.20, 0.14, half_z * 2.0),
                dark_steel,
            );
            detail_b.box_full(
                vec3(half_x - 0.20, y, 0.0),
                vec3(0.20, 0.14, half_z * 2.0),
                dark_steel,
            );
        }
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let x = sx * (half_x - 0.30);
            let z = sz * (half_z - 0.30);
            detail_b.cylinder_between(
                vec3(x, 0.0, z),
                vec3(x, wall_h - 0.05, z),
                0.11,
                10,
                pipe_red,
                false,
            );
            detail_b.cylinder_between(
                vec3(x - sx * 0.18, 0.0, z),
                vec3(x - sx * 0.18, wall_h - 0.05, z),
                0.06,
                8,
                pipe_green,
                false,
            );
        }

        // Ceiling trusses, longitudinal beams and service trays.
        for z in (-10..=10).step_by(5) {
            let z = z as f32;
            detail_b.box_full(
                vec3(0.0, ceiling - 0.12, z),
                vec3(half_x * 2.0, 0.18, 0.26),
                dark_steel,
            );
        }
        for x in [-6.2f32, 6.2] {
            detail_b.box_full(
                vec3(x, ceiling - 0.10, 0.0),
                vec3(0.20, 0.16, half_z * 2.0 - 0.5),
                mid_steel,
            );
        }
        for x in [-10.4f32, 10.4] {
            for y in [ceiling - 0.32, ceiling - 0.24] {
                detail_b.cylinder_between(
                    vec3(x, y, -half_z + 0.5),
                    vec3(x, y, half_z - 0.5),
                    0.045,
                    7,
                    if y > ceiling - 0.28 {
                        pipe_amber
                    } else {
                        pipe_green
                    },
                    false,
                );
            }
        }

        // ------------------------------------------------ catwalks and railings
        for side in [-1.0f32, 1.0] {
            let x_in = 11.9 * side;
            let x_out = 17.25 * side;
            let x_min = x_in.min(x_out);
            let x_max = x_in.max(x_out);
            let mid_x = (x_min + x_max) * 0.5;

            // Raised deck plate, reuse the cargo-bay floor texture with a
            // cooler tint so the walkways read as separate circulation space.
            floor_b.quad(
                [
                    vec3(x_min, 0.05, -10.8),
                    vec3(x_min, 0.05, 10.8),
                    vec3(x_max, 0.05, 10.8),
                    vec3(x_max, 0.05, -10.8),
                ],
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, 21.6 * 0.55),
                    vec2(5.35 * 0.55, 21.6 * 0.55),
                    vec2(5.35 * 0.55, 0.0),
                ],
                Color::new(0.70, 0.79, 0.93, 1.0),
                false,
            );
            detail_b.box_full(vec3(x_in, 0.09, 0.0), vec3(0.22, 0.18, 21.6), dark_steel);
            // Grating seams across the walkway.
            for k in 0..=12 {
                let z = -10.8 + k as f32 * (21.6 / 12.0);
                detail_b.box_full(
                    vec3(mid_x, 0.056, z),
                    vec3(5.35, 0.008, 0.035),
                    Color::new(0.07, 0.09, 0.11, 1.0),
                );
            }
            // Hazard lip on the inside edge.
            let lip0 = x_in;
            let lip1 = x_in + side * 0.42;
            hazard_b.quad(
                [
                    vec3(lip0.min(lip1), 0.062, -10.8),
                    vec3(lip0.min(lip1), 0.062, 10.8),
                    vec3(lip0.max(lip1), 0.062, 10.8),
                    vec3(lip0.max(lip1), 0.062, -10.8),
                ],
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, 21.6 * 1.4),
                    vec2(0.42 * 1.4, 21.6 * 1.4),
                    vec2(0.42 * 1.4, 0.0),
                ],
                pal::WHITE,
                false,
            );

            // Two rail runs with a central access gap.
            let rail_x = side * 11.88;
            for (z0, z1) in [(-9.6f32, -2.35f32), (2.35, 9.6)] {
                for k in 0..=5 {
                    let z = z0 + (z1 - z0) * k as f32 / 5.0;
                    detail_b.cylinder_between(
                        vec3(rail_x, 0.10, z),
                        vec3(rail_x, 1.12, z),
                        0.055,
                        8,
                        rail_steel,
                        false,
                    );
                    glows.push(Glow {
                        pos: vec3(rail_x, 1.15, z),
                        size: 0.17,
                        color: Color::new(1.0, 0.36, 0.05, 0.16),
                        phase: rng.range(0.0, 10.0),
                        pulse: 0.22,
                    });
                }
                detail_b.cylinder_between(
                    vec3(rail_x, 0.18, z0),
                    vec3(rail_x, 0.18, z1),
                    0.045,
                    8,
                    dark_steel,
                    false,
                );
                detail_b.cylinder_between(
                    vec3(rail_x, 0.62, z0),
                    vec3(rail_x, 0.62, z1),
                    0.040,
                    8,
                    rail_steel,
                    false,
                );
                detail_b.cylinder_between(
                    vec3(rail_x, 1.10, z0),
                    vec3(rail_x, 1.10, z1),
                    0.058,
                    8,
                    warm_steel,
                    false,
                );
                emissive_b.cylinder_between(
                    vec3(rail_x, 1.145, z0),
                    vec3(rail_x, 1.145, z1),
                    0.015,
                    6,
                    amber,
                    true,
                );
                obstacles.push(Aabb::from_center_size(
                    vec3(rail_x, 0.60, (z0 + z1) * 0.5),
                    vec3(0.18, 1.20, z1 - z0),
                ));
            }
        }

        // ------------------------------------------------ navigation console
        // Octagonal plinth and console drum.
        detail_b.frustum(
            vec3(0.0, 0.0, console_z),
            3.55,
            3.35,
            0.34,
            8,
            dark_steel,
            false,
            true,
        );
        wall_b.frustum(
            vec3(0.0, 0.34, console_z),
            3.10,
            2.72,
            0.80,
            8,
            Color::new(0.62, 0.72, 0.84, 1.0),
            false,
            true,
        );
        detail_b.frustum(
            vec3(0.0, 1.14, console_z),
            2.80,
            2.82,
            0.18,
            8,
            mid_steel,
            false,
            true,
        );
        // Amber and blue bands around the base and desk lip.
        emissive_b.frustum(
            vec3(0.0, 0.29, console_z),
            3.38,
            3.38,
            0.045,
            8,
            amber,
            true,
            false,
        );
        emissive_b.frustum(
            vec3(0.0, 1.09, console_z),
            2.835,
            2.835,
            0.045,
            8,
            blue,
            true,
            false,
        );

        // Terminal ring. Each screen faces outwards toward the room.
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let radial = vec3(a.sin(), 0.0, a.cos());
            let pos = vec3(0.0, 1.56, console_z) + radial * 2.18;
            detail_b.box_rot(
                pos,
                vec3(1.18, 0.62, 0.30),
                Quat::from_rotation_y(a),
                dark_steel,
            );
            let face = pos + radial * 0.165 + vec3(0.0, 0.03, 0.0);
            let color = if i % 2 == 0 {
                screen_blue
            } else {
                screen_amber
            };
            emissive_panel(&mut emissive_b, face, a, 0.98, 0.38, color);
            emissive_panel(
                &mut emissive_b,
                face + radial * 0.006 + vec3(0.0, -0.13, 0.0),
                a,
                0.70,
                0.045,
                Color::new(0.72, 0.92, 1.0, 1.0),
            );
            glows.push(Glow {
                pos: face + radial * 0.10,
                size: 0.38,
                color: Color::new(0.20, 0.55, 0.9, 0.12),
                phase: rng.range(0.0, 10.0),
                pulse: 0.28,
            });
        }

        // Holo projector: pedestal, rings and a glowing navigational sphere.
        detail_b.frustum(
            vec3(0.0, 1.32, console_z),
            0.52,
            0.32,
            0.62,
            12,
            warm_steel,
            false,
            true,
        );
        emissive_b.frustum(
            vec3(0.0, 1.925, console_z),
            0.36,
            0.36,
            0.045,
            12,
            blue,
            true,
            false,
        );
        let holo = vec3(0.0, 2.48, console_z);
        emissive_b.sphere(holo, 0.34, 12, 8, Color::new(0.18, 0.55, 0.84, 1.0), true);
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let p = holo + vec3(a.sin() * 0.56, 0.0, a.cos() * 0.56);
            emissive_b.box_rot(
                p,
                vec3(0.23, 0.025, 0.045),
                Quat::from_rotation_y(a),
                Color::new(0.32, 0.74, 1.0, 1.0),
            );
        }
        glows.push(Glow {
            pos: holo,
            size: 1.35,
            color: Color::new(0.18, 0.46, 0.95, 0.20),
            phase: 1.7,
            pulse: 0.32,
        });

        // Console collision: the plinth footprint plus the projector core.
        obstacles.push(Aabb::from_center_size(
            vec3(0.0, 1.0, console_z),
            vec3(7.10, 2.00, 7.10),
        ));
        obstacles.push(Aabb {
            min: vec3(-0.62, 2.0, console_z - 0.62),
            max: vec3(0.62, 2.92, console_z + 0.62),
        });

        // Hazard ring and floor guidance around the objective.
        let hazard_r = 4.15;
        for (a, b) in [
            (
                vec3(-hazard_r, 0.016, console_z + hazard_r - 0.22),
                vec3(hazard_r, 0.016, console_z + hazard_r - 0.22),
            ),
            (
                vec3(-hazard_r, 0.016, console_z - hazard_r + 0.22),
                vec3(hazard_r, 0.016, console_z - hazard_r + 0.22),
            ),
            (
                vec3(-hazard_r + 0.22, 0.016, console_z - hazard_r),
                vec3(-hazard_r + 0.22, 0.016, console_z + hazard_r),
            ),
            (
                vec3(hazard_r - 0.22, 0.016, console_z - hazard_r),
                vec3(hazard_r - 0.22, 0.016, console_z + hazard_r),
            ),
        ] {
            let len = (b - a).length();
            let mid = (a + b) * 0.5;
            let rot = if (b.x - a.x).abs() > (b.z - a.z).abs() {
                Quat::IDENTITY
            } else {
                Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)
            };
            emissive_b.box_rot(mid, vec3(len, 0.012, 0.08), rot, blue);
        }
        for x in [-2.35f32, 2.35] {
            emissive_b.box_full(vec3(x, 0.020, 5.65), vec3(0.055, 0.012, 7.30), amber);
            for k in 0..=3 {
                glows.push(Glow {
                    pos: vec3(x, 0.08, 2.2 + k as f32 * 2.2),
                    size: 0.22,
                    color: Color::new(1.0, 0.30, 0.04, 0.16),
                    phase: k as f32 * 1.7 + x,
                    pulse: 0.18,
                });
            }
        }

        // --------------------------------------------------- viewscreen window
        let win_w = 15.2;
        let win_x = win_w * 0.5;
        let win_y0 = 0.65;
        let win_y1 = 4.20;
        let win_z = -half_z + 0.115;
        starfield_b.quad(
            [
                vec3(-win_x, win_y0, win_z),
                vec3(win_x, win_y0, win_z),
                vec3(win_x, win_y1, win_z),
                vec3(-win_x, win_y1, win_z),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            true,
        );
        detail_b.box_full(
            vec3(-win_x - 0.38, (win_y0 + win_y1) * 0.5, -half_z + 0.23),
            vec3(0.76, win_y1 - win_y0 + 0.4, 0.42),
            dark_steel,
        );
        detail_b.box_full(
            vec3(win_x + 0.38, (win_y0 + win_y1) * 0.5, -half_z + 0.23),
            vec3(0.76, win_y1 - win_y0 + 0.4, 0.42),
            dark_steel,
        );
        detail_b.box_full(
            vec3(0.0, win_y1 + 0.22, -half_z + 0.23),
            vec3(win_w + 1.5, 0.44, 0.42),
            dark_steel,
        );
        detail_b.box_full(
            vec3(0.0, win_y0 - 0.24, -half_z + 0.23),
            vec3(win_w + 1.5, 0.48, 0.42),
            mid_steel,
        );
        // Frame bevels and luminous trim.
        for (x, y, w, h) in [
            (-win_x - 0.02, win_y0 - 0.02, 0.10, 0.10),
            (win_x + 0.02, win_y0 - 0.02, 0.10, 0.10),
            (-win_x - 0.02, win_y1 + 0.02, 0.10, 0.10),
            (win_x + 0.02, win_y1 + 0.02, 0.10, 0.10),
        ] {
            detail_b.box_full(
                vec3(x, y, -half_z + 0.30),
                vec3(w + 0.18, h + 0.18, 0.08),
                mid_steel,
            );
        }
        emissive_b.box_full(
            vec3(0.0, win_y0, -half_z + 0.345),
            vec3(win_w, 0.045, 0.045),
            blue,
        );
        emissive_b.box_full(
            vec3(0.0, win_y1, -half_z + 0.345),
            vec3(win_w, 0.045, 0.045),
            blue,
        );
        for x in [-win_x, win_x] {
            emissive_b.box_full(
                vec3(x, (win_y0 + win_y1) * 0.5, -half_z + 0.345),
                vec3(0.045, win_y1 - win_y0, 0.045),
                blue,
            );
        }
        for k in 0..=6 {
            glows.push(Glow {
                pos: vec3(-6.4 + k as f32 * 2.13, win_y1 - 0.05, -half_z + 0.42),
                size: 0.55,
                color: Color::new(0.20, 0.45, 0.90, 0.10),
                phase: k as f32 * 0.9,
                pulse: 0.12,
            });
        }

        // Back-wall warning placards either side of the screen.
        for side in [-1.0f32, 1.0] {
            let cx = side * 12.1;
            let w = 4.2;
            let h = 2.1;
            let cy = 2.65;
            warning_b.quad(
                [
                    vec3(cx - w * 0.5, cy - h * 0.5, -half_z + 0.14),
                    vec3(cx + w * 0.5, cy - h * 0.5, -half_z + 0.14),
                    vec3(cx + w * 0.5, cy + h * 0.5, -half_z + 0.14),
                    vec3(cx - w * 0.5, cy + h * 0.5, -half_z + 0.14),
                ],
                [
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                    vec2(0.0, 0.0),
                ],
                pal::WHITE,
                false,
            );
            detail_b.box_full(
                vec3(cx, cy + h * 0.5 + 0.05, -half_z + 0.11),
                vec3(w + 0.2, 0.10, 0.10),
                mid_steel,
            );
            detail_b.box_full(
                vec3(cx, cy - h * 0.5 - 0.05, -half_z + 0.11),
                vec3(w + 0.2, 0.10, 0.10),
                mid_steel,
            );
        }

        // Screen-flanking power pylons (freestanding obstacles).
        for side in [-1.0f32, 1.0] {
            let px = side * 10.1;
            let pz = -11.15;
            detail_b.box_full(vec3(px, 1.30, pz), vec3(1.25, 2.60, 1.05), mid_steel);
            detail_b.box_full(vec3(px, 2.68, pz), vec3(1.45, 0.20, 1.25), dark_steel);
            detail_b.box_full(vec3(px, 0.14, pz), vec3(1.55, 0.28, 1.35), dark_steel);
            let face = vec3(px, 1.75, pz + 0.535);
            emissive_panel(
                &mut emissive_b,
                face,
                0.0,
                0.62,
                1.55,
                if side < 0.0 {
                    screen_amber
                } else {
                    screen_blue
                },
            );
            emissive_panel(
                &mut emissive_b,
                face + vec3(0.0, -0.92, 0.0),
                0.0,
                0.45,
                0.06,
                Color::new(0.70, 0.90, 1.0, 1.0),
            );
            glows.push(Glow {
                pos: vec3(px, 2.0, pz + 0.65),
                size: 0.72,
                color: if side < 0.0 {
                    Color::new(1.0, 0.38, 0.05, 0.14)
                } else {
                    Color::new(0.20, 0.50, 0.95, 0.14)
                },
                phase: side * 2.1,
                pulse: 0.25,
            });
            obstacles.push(Aabb::from_center_size(
                vec3(px, 1.30, pz),
                vec3(1.25, 2.60, 1.05),
            ));
        }

        // ------------------------------------------------------- side consoles
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.16);
            let yaw = if side > 0.0 {
                -std::f32::consts::FRAC_PI_2
            } else {
                std::f32::consts::FRAC_PI_2
            };
            for (i, z) in [-8.8f32, -3.6, 1.6, 6.8].iter().enumerate() {
                detail_b.box_full(vec3(x, 1.72, *z), vec3(0.34, 1.42, 2.28), mid_steel);
                detail_b.box_full(vec3(x, 2.48, *z), vec3(0.42, 0.10, 2.42), dark_steel);
                detail_b.box_full(vec3(x, 0.98, *z), vec3(0.40, 0.10, 2.42), dark_steel);
                let face = vec3(x - side * 0.185, 1.90, *z);
                let color = if i % 2 == 0 {
                    screen_blue
                } else {
                    screen_amber
                };
                emissive_panel(&mut emissive_b, face, yaw, 1.70, 0.56, color);
                emissive_panel(
                    &mut emissive_b,
                    face + vec3(0.0, -0.39, 0.0),
                    yaw,
                    0.62,
                    0.055,
                    Color::new(0.72, 0.90, 1.0, 1.0),
                );
                glows.push(Glow {
                    pos: face + vec3(-side * 0.10, 0.0, 0.0),
                    size: 0.50,
                    color: if i % 2 == 0 {
                        Color::new(0.18, 0.48, 0.95, 0.12)
                    } else {
                        Color::new(1.0, 0.40, 0.05, 0.12)
                    },
                    phase: rng.range(0.0, 10.0),
                    pulse: 0.20,
                });
                let x0 = (x - 0.25).min(x);
                let x1 = (x + 0.25).max(x);
                obstacles.push(Aabb {
                    min: vec3(x0, 0.90, z - 1.22),
                    max: vec3(x1, 2.56, z + 1.22),
                });
            }
        }

        // Long service pipes along the side walls, above the console banks.
        for (y, r, c) in [
            (3.12f32, 0.075f32, pipe_red),
            (3.34, 0.050, pipe_green),
            (3.52, 0.040, pipe_amber),
        ] {
            for side in [-1.0f32, 1.0] {
                detail_b.cylinder_between(
                    vec3(side * (half_x - 0.22), y, -half_z + 0.55),
                    vec3(side * (half_x - 0.22), y, half_z - 0.55),
                    r,
                    10,
                    c,
                    false,
                );
            }
        }
        // Drooping cable bundles at the screen corners.
        for side in [-1.0f32, 1.0] {
            let x = side * 9.35;
            detail_b.cylinder_between(
                vec3(x, 4.52, -half_z + 0.45),
                vec3(x - side * 0.25, 4.10, -half_z + 0.90),
                0.035,
                6,
                dark_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(x - side * 0.25, 4.10, -half_z + 0.90),
                vec3(x - side * 0.15, 3.72, -half_z + 1.45),
                0.028,
                6,
                pipe_amber,
                false,
            );
            detail_b.cylinder_between(
                vec3(x + side * 0.14, 4.58, -half_z + 0.55),
                vec3(x + side * 0.30, 3.88, -half_z + 1.05),
                0.025,
                6,
                pipe_green,
                false,
            );
        }

        // ---------------------------------------------------- front-wall entry
        // Blast door and Drive Room sign behind the player spawn.
        detail_b.box_full(
            vec3(0.0, 1.30, half_z - 0.15),
            vec3(6.8, 2.60, 0.20),
            dark_steel,
        );
        for x in [-3.45f32, 3.45] {
            detail_b.box_full(
                vec3(x, 1.30, half_z - 0.25),
                vec3(0.22, 2.66, 0.34),
                mid_steel,
            );
        }
        detail_b.box_full(
            vec3(0.0, 2.62, half_z - 0.24),
            vec3(7.2, 0.16, 0.34),
            mid_steel,
        );
        detail_b.box_full(
            vec3(0.0, 1.30, half_z - 0.26),
            vec3(0.08, 2.55, 0.05),
            Color::new(0.05, 0.06, 0.08, 1.0),
        );
        for x in [-2.4f32, 2.4] {
            emissive_b.box_full(vec3(x, 2.30, half_z - 0.31), vec3(0.30, 0.06, 0.03), amber);
        }
        // Hazard chevrons at the base of the blast door.
        hazard_b.quad(
            [
                vec3(3.15, 0.20, half_z - 0.34),
                vec3(-3.15, 0.20, half_z - 0.34),
                vec3(-3.15, 0.64, half_z - 0.34),
                vec3(3.15, 0.64, half_z - 0.34),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        let sign_w = 7.2;
        let sign_h = 1.8;
        let sign_y = 3.50;
        sign_b.quad(
            [
                vec3(sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
                vec3(sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        detail_b.box_full(
            vec3(0.0, sign_y - sign_h * 0.5 - 0.06, half_z - 0.10),
            vec3(sign_w + 0.22, 0.10, 0.12),
            mid_steel,
        );
        detail_b.box_full(
            vec3(0.0, sign_y + sign_h * 0.5 + 0.06, half_z - 0.10),
            vec3(sign_w + 0.22, 0.10, 0.12),
            mid_steel,
        );
        // A single Dalek-containment warning beside the main sign.
        let warn_w = 3.9;
        let warn_h = 1.95;
        let warn_cx = -10.1;
        let warn_cy = 2.30;
        warning_b.quad(
            [
                vec3(
                    warn_cx + warn_w * 0.5,
                    warn_cy - warn_h * 0.5,
                    half_z - 0.14,
                ),
                vec3(
                    warn_cx - warn_w * 0.5,
                    warn_cy - warn_h * 0.5,
                    half_z - 0.14,
                ),
                vec3(
                    warn_cx - warn_w * 0.5,
                    warn_cy + warn_h * 0.5,
                    half_z - 0.14,
                ),
                vec3(
                    warn_cx + warn_w * 0.5,
                    warn_cy + warn_h * 0.5,
                    half_z - 0.14,
                ),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // --------------------------------------------------------- ceiling ring
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let p =
                vec3(0.0, ceiling - 0.25, console_z) + vec3(a.sin() * 3.75, 0.0, a.cos() * 3.75);
            detail_b.box_rot(
                p,
                vec3(0.30, 0.10, 0.12),
                Quat::from_rotation_y(a),
                dark_steel,
            );
            emissive_b.box_rot(
                p - vec3(0.0, 0.07, 0.0),
                vec3(0.24, 0.035, 0.07),
                Quat::from_rotation_y(a),
                blue,
            );
        }
        glows.push(Glow {
            pos: vec3(0.0, ceiling - 0.35, console_z),
            size: 2.4,
            color: Color::new(0.16, 0.40, 0.90, 0.12),
            phase: 0.4,
            pulse: 0.10,
        });

        // Amber and blue ceiling luminaires.
        let lamps = [
            (vec3(-8.2, ceiling - 0.05, -7.6), blue),
            (vec3(8.2, ceiling - 0.05, -7.6), blue),
            (vec3(-8.2, ceiling - 0.05, 0.6), blue),
            (vec3(8.2, ceiling - 0.05, 0.6), blue),
            (vec3(-8.2, ceiling - 0.05, 8.0), amber),
            (vec3(8.2, ceiling - 0.05, 8.0), amber),
        ];
        for (i, (p, color)) in lamps.iter().enumerate() {
            emissive_b.box_full(*p, vec3(2.1, 0.06, 0.18), *color);
            glows.push(Glow {
                pos: *p - vec3(0.0, 0.18, 0.0),
                size: 1.10,
                color: Color::new(color.r * 0.8, color.g * 0.8, color.b * 0.8, 0.10),
                phase: i as f32 * 1.3,
                pulse: 0.16,
            });
        }

        // Emergency beacons in the four ceiling corners.
        for (i, (sx, sz)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .enumerate()
        {
            let p = vec3(sx * 16.6, 4.18, sz * 10.6);
            emissive_b.sphere(p, 0.16, 8, 6, amber, true);
            glows.push(Glow {
                pos: p,
                size: 0.85,
                color: Color::new(1.0, 0.26, 0.03, 0.20),
                phase: i as f32 * 1.9,
                pulse: 0.45,
            });
        }

        // ------------------------------------------------------------- vents
        for p in [
            vec3(-6.6, 0.02, 6.4),
            vec3(6.6, 0.02, 6.4),
            vec3(0.0, 0.02, -9.2),
        ] {
            detail_b.box_full(
                p,
                vec3(1.15, 0.025, 1.15),
                Color::new(0.05, 0.06, 0.07, 1.0),
            );
            for i in 0..4 {
                detail_b.box_full(
                    p + vec3(-0.42 + i as f32 * 0.28, 0.02, 0.0),
                    vec3(0.08, 0.022, 1.05),
                    Color::new(0.20, 0.23, 0.25, 1.0),
                );
            }
            vents.push(p);
        }

        // ---------------------------------------------------------- equipment
        // Two high-tech cargo crates provide waist-high cover on the catwalks.
        for (i, (x, z, w, h, d)) in [
            (-15.55f32, -5.60f32, 1.65f32, 1.30f32, 1.35f32),
            (15.55, 5.60, 1.65, 1.30, 1.35),
        ]
        .into_iter()
        .enumerate()
        {
            crates.push(CrateInstance {
                model: i as u8 % 3,
                pos: vec3(x, 0.0, z),
                size: vec3(w, h, d),
            });
            obstacles.push(Aabb {
                min: vec3(x - w * 0.5, 0.0, z - d * 0.5),
                max: vec3(x + w * 0.5, h, z + d * 0.5),
            });
        }

        // -------------------------------------- forward salvage bay and conduit
        // Right-hand bay tucked behind the forward catwalk, with a 2 m doorway
        // facing the main deck. Marker (15, 9.4) sits in the doorway gap and
        // stays clear of every solid AABB.
        let bay_wall = Color::new(0.17, 0.21, 0.26, 1.0);
        let bay_h = 3.20;
        let bay_x0 = 13.00f32;
        let bay_x1 = 17.40f32;
        let bay_z = 10.20f32;
        let bay_door0 = 14.10f32;
        let bay_door1 = 16.10f32;
        for x in [bay_x0, bay_x1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(x, bay_h * 0.5, (bay_z + half_z) * 0.5),
                vec3(0.26, bay_h, half_z - bay_z),
                bay_wall,
            );
        }
        for (x0, x1) in [(bay_x0, bay_door0), (bay_door1, bay_x1)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, bay_h * 0.5, bay_z),
                vec3(x1 - x0, bay_h, 0.26),
                bay_wall,
            );
        }
        detail_b.box_full(
            vec3((bay_door0 + bay_door1) * 0.5, 2.86, bay_z),
            vec3(bay_door1 - bay_door0, 0.58, 0.30),
            mid_steel,
        );
        for x in [bay_door0, bay_door1] {
            detail_b.box_full(
                vec3(x, 1.35, bay_z - 0.15),
                vec3(0.12, 2.70, 0.12),
                warm_steel,
            );
            emissive_b.box_full(vec3(x, 2.20, bay_z - 0.22), vec3(0.045, 0.28, 0.03), amber);
        }
        emissive_b.box_full(
            vec3((bay_door0 + bay_door1) * 0.5, 2.55, bay_z - 0.165),
            vec3(bay_door1 - bay_door0, 0.045, 0.03),
            blue,
        );
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(15.20, 0.0, 11.92),
            std::f32::consts::PI,
            1.80,
            0.55,
            screen_blue,
            amber,
            mid_steel,
            dark_steel,
            0.9,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(13.32, 0.0, 11.28),
            std::f32::consts::FRAC_PI_2,
            1.00,
            0.46,
            1.90,
            mid_steel,
            dark_steel,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(17.08, 0.0, 11.28),
            -std::f32::consts::FRAC_PI_2,
            1.00,
            0.46,
            1.90,
            mid_steel,
            dark_steel,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(16.75, 2.90, half_z - 0.10),
            std::f32::consts::PI,
            1.10,
            0.70,
            mid_steel,
            dark_steel,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(13.55, 0.0, half_z - 0.16),
            std::f32::consts::PI,
            Color::new(0.52, 0.07, 0.04, 1.0),
            amber,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(17.26, 1.90, (bay_z + half_z) * 0.5),
            -std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.15,
            mid_steel,
            dark_steel,
            blue,
        );
        emissive_b.box_full(
            vec3(15.20, 3.06, 11.30),
            vec3(1.20, 0.045, 0.30),
            Color::new(0.40, 0.68, 0.92, 1.0),
        );
        glows.push(Glow {
            pos: vec3(15.20, 2.96, 11.30),
            size: 0.62,
            color: Color::new(0.20, 0.44, 0.90, 0.10),
            phase: 0.5,
            pulse: 0.14,
        });
        add_decal(
            &mut decal_b,
            vec3((bay_door0 + bay_door1) * 0.5, 2.87, bay_z - 0.165),
            std::f32::consts::PI,
            1.25,
            0.42,
            2,
        );

        // Front-left service conduit: a fully enclosed 2.3 m-wide run with two
        // 1.5 m doorways. It sits outside the player spawn at (0, 8.4).
        let run_x0 = -17.40f32;
        let run_x1 = -12.40f32;
        let run_z = 10.55f32;
        let run_h = 3.20;
        for x in [run_x0, run_x1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(x, run_h * 0.5, (run_z + half_z) * 0.5),
                vec3(0.26, run_h, half_z - run_z),
                bay_wall,
            );
        }
        for (x0, x1) in [(-17.40f32, -16.20f32), (-14.60, -13.90)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, run_h * 0.5, run_z),
                vec3(x1 - x0, run_h, 0.26),
                bay_wall,
            );
        }
        for x in [-17.05f32, -16.35, -14.25, -13.40] {
            detail_b.box_full(
                vec3(x, run_h * 0.45, run_z - 0.16),
                vec3(0.16, run_h * 0.78, 0.10),
                mid_steel,
            );
        }
        add_wall_vent(
            &mut detail_b,
            vec3(-14.55, 2.80, half_z - 0.10),
            std::f32::consts::PI,
            1.25,
            0.78,
            mid_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(run_x1 - 0.18, 1.85, 11.45),
            -std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.15,
            mid_steel,
            dark_steel,
            amber,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-16.75, 1.80, half_z - 0.15),
            std::f32::consts::PI,
            0.40,
            0.54,
            0.15,
            mid_steel,
            dark_steel,
            blue,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-17.05, 4.30, 11.10),
            vec3(-12.75, 4.30, 11.10),
            0.14,
            0.032,
            dark_steel,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(-10.20, 0.0, 6.60),
            0.30,
            0.96,
            Color::new(0.22, 0.30, 0.34, 1.0),
            amber,
        );
        add_tool_cart(
            &mut detail_b,
            &mut obstacles,
            vec3(-8.60, 0.0, 9.40),
            0.30,
            Color::new(0.32, 0.36, 0.40, 1.0),
            dark_steel,
            amber,
        );
        emissive_b.box_full(vec3(-15.00, 0.026, 11.35), vec3(3.90, 0.014, 0.05), amber);
        panel_quad(
            &mut warning_b,
            vec3(-16.80, 2.05, run_z - 0.145),
            std::f32::consts::PI,
            1.00,
            0.55,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        add_decal(
            &mut decal_b,
            vec3(run_x0 + 0.145, 1.55, 11.35),
            std::f32::consts::FRAC_PI_2,
            1.10,
            0.36,
            5,
        );
        add_decal(
            &mut decal_b,
            vec3(-15.85, 1.55, half_z - 0.145),
            std::f32::consts::PI,
            1.05,
            0.40,
            13,
        );

        // Extra duty consoles: one in the starboard wall gap and one free-
        // standing on the port side of the main deck.
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(18.14, 0.0, -5.85),
            -std::f32::consts::FRAC_PI_2,
            1.80,
            0.56,
            screen_blue,
            amber,
            mid_steel,
            dark_steel,
            1.7,
        );
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(-8.60, 0.0, 3.80),
            0.0,
            1.80,
            0.60,
            screen_amber,
            blue,
            mid_steel,
            dark_steel,
            3.1,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(-18.46, 2.75, -0.30),
            std::f32::consts::FRAC_PI_2,
            1.30,
            0.86,
            mid_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-18.32, 1.85, 4.40),
            std::f32::consts::FRAC_PI_2,
            0.48,
            0.64,
            0.16,
            mid_steel,
            dark_steel,
            amber,
        );
        add_decal(
            &mut decal_b,
            vec3(18.47, 2.20, 8.00),
            -std::f32::consts::FRAC_PI_2,
            0.72,
            0.52,
            8,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-17.20, 4.42, 4.60),
            vec3(-3.80, 4.42, 4.60),
            0.20,
            0.034,
            pipe_amber,
        );

        let mut meshes = Vec::new();
        meshes.push(floor_b.static_mesh(Some(textures.floor.clone())));
        meshes.push(wall_b.static_mesh(Some(textures.wall.clone())));
        meshes.push(ceiling_b.static_mesh(Some(textures.ceiling.clone())));
        meshes.push(starfield_b.static_mesh(Some(textures.starfield.clone())));
        meshes.push(sign_b.static_mesh(Some(textures.drive_sign.clone())));
        meshes.push(warning_b.static_mesh(Some(textures.warning.clone())));
        meshes.push(hazard_b.static_mesh(Some(textures.hazard.clone())));
        meshes.push(crate_b.static_mesh(Some(textures.crate_tex.clone())));
        meshes.push(decal_b.static_mesh(Some(textures.decals.clone())));
        meshes.push(detail_b.static_mesh(None));
        meshes.push(emissive_b.static_mesh(None));

        Self {
            half_x,
            half_z,
            wall_h,
            obstacles,
            meshes,
            glows,
            vents,
            crates,
            player_spawn,
            nav_console: Some(nav_console),
            enemy_spawn_markers,
            channel: None,
            deck_style: DeckStyle::Original,
        }
    }

    /// Build the Observation Deck arena: Red Dwarf's upper viewing gallery.
    ///
    /// A long blue-lit hall with a curved starfield window, a central
    /// holographic star-map plinth (hard cover), low viewing benches, a
    /// window railing, cargo crates, ceiling light strips, vents and gallery
    /// signage.
    ///
    /// The curved window and trim are visual only: all combat remains on the
    /// floor plane and the room is enclosed by the existing rectangular
    /// wall/raycast bounds. Game/menu integration can opt into this arena by
    /// calling this method in place of [`World::generate`].
    #[allow(dead_code)]
    pub fn generate_observation_deck(textures: &Textures, rng: &mut Rng) -> Self {
        let half_x = 22.0;
        let half_z = 10.5;
        let wall_h = 4.8;
        let ceiling = 4.65;
        let player_spawn = vec3(0.0, 0.0, 8.20);
        let star_map = vec3(0.0, 0.0, -1.0);
        let enemy_spawn_markers = vec![
            vec3(-18.6, 0.0, -7.6),
            vec3(18.6, 0.0, -7.6),
            vec3(-18.6, 0.0, 7.6),
            vec3(18.6, 0.0, 7.6),
            vec3(-10.5, 0.0, -7.0),
            vec3(10.5, 0.0, -7.0),
        ];

        let mut floor_b = MeshBuilder::new();
        let mut wall_b = MeshBuilder::new();
        let mut ceiling_b = MeshBuilder::new();
        let mut window_b = MeshBuilder::new();
        let mut sign_b = MeshBuilder::new();
        let mut warning_b = MeshBuilder::new();
        let mut hazard_b = MeshBuilder::new();
        let crate_b = MeshBuilder::new();
        let mut detail_b = MeshBuilder::new();
        let mut emissive_b = MeshBuilder::new();
        let mut decal_b = MeshBuilder::new();
        let mut obstacles: Vec<Aabb> = Vec::new();
        let mut crates: Vec<CrateInstance> = Vec::new();
        let mut glows: Vec<Glow> = Vec::new();
        let mut vents: Vec<Vec3> = Vec::new();

        let dark_steel = Color::new(0.08, 0.12, 0.16, 1.0);
        let mid_steel = Color::new(0.16, 0.25, 0.31, 1.0);
        let pale_steel = Color::new(0.34, 0.47, 0.54, 1.0);
        let bench_blue = Color::new(0.18, 0.29, 0.38, 1.0);
        let trim_blue = Color::new(0.20, 0.54, 0.86, 1.0);
        let teal = Color::new(0.14, 0.72, 0.76, 1.0);
        let cold_white = Color::new(0.74, 0.92, 1.0, 1.0);

        // ---------------------------------------------------------------- floor
        floor_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, 0.0, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, 0.0),
            ],
            Color::new(0.84, 0.94, 1.0, 1.0),
            false,
        );

        // Cool guidance strips running the length of the gallery.
        for x in [-5.0f32, 5.0] {
            emissive_b.box_full(vec3(x, 0.026, -0.3), vec3(0.055, 0.014, 14.5), teal);
            for k in 0..5 {
                glows.push(Glow {
                    pos: vec3(x, 0.09, -6.2 + k as f32 * 3.1),
                    size: 0.26,
                    color: Color::new(0.14, 0.62, 0.72, 0.10),
                    phase: rng.range(0.0, 10.0),
                    pulse: 0.16,
                });
            }
        }

        // Decorative hazard ring around the star-map plinth.
        let rr = 3.55;
        let hw = 0.34;
        for (x0, x1, z0, z1) in [
            (-rr, rr, star_map.z - rr, star_map.z - rr + hw),
            (-rr, rr, star_map.z + rr - hw, star_map.z + rr),
            (-rr, -rr + hw, star_map.z - rr, star_map.z + rr),
            (rr - hw, rr, star_map.z - rr, star_map.z + rr),
        ] {
            let lx = x1 - x0;
            let lz = z1 - z0;
            hazard_b.quad(
                [
                    vec3(x0, 0.014, z0),
                    vec3(x0, 0.014, z1),
                    vec3(x1, 0.014, z1),
                    vec3(x1, 0.014, z0),
                ],
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, lz * 1.6),
                    vec2(lx * 1.6, lz * 1.6),
                    vec2(lx * 1.6, 0.0),
                ],
                pal::WHITE,
                false,
            );
        }

        // --------------------------------------------------------------- ceiling
        ceiling_b.quad(
            [
                vec3(-half_x, ceiling, -half_z),
                vec3(half_x, ceiling, -half_z),
                vec3(half_x, ceiling, half_z),
                vec3(-half_x, ceiling, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * 0.5, 0.0),
                vec2(half_x * 2.0 * 0.5, half_z * 2.0 * 0.5),
                vec2(0.0, half_z * 2.0 * 0.5),
            ],
            Color::new(0.52, 0.66, 0.78, 1.0),
            false,
        );

        // ---------------------------------------------------------------- walls
        let uv = 0.4;
        wall_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.68, 0.82, 0.96, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, wall_h, half_z),
                vec3(half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.68, 0.82, 0.96, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.68, 0.82, 0.96, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, wall_h, half_z),
                vec3(half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.68, 0.82, 0.96, 1.0),
            false,
        );

        // Base skirting around the room.
        for side in [-1.0f32, 1.0] {
            detail_b.box_full(
                vec3(side * (half_x - 0.15), 0.16, 0.0),
                vec3(0.30, 0.32, half_z * 2.0),
                dark_steel,
            );
        }
        for side in [-1.0f32, 1.0] {
            detail_b.box_full(
                vec3(0.0, 0.16, side * (half_z - 0.15)),
                vec3(half_x * 2.0, 0.32, 0.30),
                dark_steel,
            );
        }

        // Wall ribs, corner posts and high service pipes.
        for z in (-8..=8).step_by(4) {
            let z = z as f32;
            for side in [-1.0f32, 1.0] {
                detail_b.box_full(
                    vec3(side * (half_x - 0.11), wall_h * 0.5, z),
                    vec3(0.22, wall_h, 0.26),
                    dark_steel,
                );
            }
        }
        for x in [-20.5f32, 20.5] {
            detail_b.box_full(
                vec3(x, wall_h * 0.5, -half_z + 0.12),
                vec3(0.28, wall_h, 0.20),
                dark_steel,
            );
            detail_b.box_full(
                vec3(x, wall_h * 0.5, half_z - 0.12),
                vec3(0.28, wall_h, 0.20),
                dark_steel,
            );
        }
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.22);
            for (y, r, c) in [
                (3.22f32, 0.070f32, trim_blue),
                (3.43, 0.050, teal),
                (3.60, 0.035, Color::new(0.62, 0.36, 0.10, 1.0)),
            ] {
                detail_b.cylinder_between(
                    vec3(x, y, -half_z + 0.55),
                    vec3(x, y, half_z - 0.55),
                    r,
                    9,
                    c,
                    false,
                );
            }
        }

        // Cool waist-height marker strips along the side walls.
        for side in [-1.0f32, 1.0] {
            emissive_b.box_full(
                vec3(side * (half_x - 0.05), 2.42, 0.0),
                vec3(0.03, 0.05, half_z * 2.0 - 1.0),
                trim_blue,
            );
        }

        // ------------------------------------------------------- starfield window
        // Gentle inward bow so the window reads as a curved gallery wall. The
        // collision wall behind it stays flat at -half_z.
        let win_w = 36.0;
        let win_x = win_w * 0.5;
        let win_y0 = 0.60;
        let win_y1 = 4.05;
        let win_segs = 12usize;
        let win_z = |x: f32| -half_z + 0.12 + 0.42 * (1.0 - (x / win_x).powi(2));
        let seg_w = win_w / win_segs as f32;
        for i in 0..win_segs {
            let x0 = -win_x + i as f32 * seg_w;
            let x1 = x0 + seg_w;
            let z0 = win_z(x0);
            let z1 = win_z(x1);
            let u0 = i as f32 / win_segs as f32;
            let u1 = (i + 1) as f32 / win_segs as f32;
            window_b.quad(
                [
                    vec3(x0, win_y0, z0),
                    vec3(x1, win_y0, z1),
                    vec3(x1, win_y1, z1),
                    vec3(x0, win_y1, z0),
                ],
                [vec2(u0, 1.0), vec2(u1, 1.0), vec2(u1, 0.0), vec2(u0, 0.0)],
                pal::WHITE,
                true,
            );

            // Curved top and bottom frame beams plus a luminous inner trim.
            detail_b.cylinder_between(
                vec3(x0, win_y1 + 0.18, z0 + 0.12),
                vec3(x1, win_y1 + 0.18, z1 + 0.12),
                0.18,
                8,
                mid_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(x0, win_y0 - 0.18, z0 + 0.12),
                vec3(x1, win_y0 - 0.18, z1 + 0.12),
                0.16,
                8,
                pale_steel,
                false,
            );
            emissive_b.cylinder_between(
                vec3(x0, win_y1 + 0.01, z0 + 0.14),
                vec3(x1, win_y1 + 0.01, z1 + 0.14),
                0.022,
                6,
                trim_blue,
                true,
            );
            emissive_b.cylinder_between(
                vec3(x0, win_y0 - 0.01, z0 + 0.14),
                vec3(x1, win_y0 - 0.01, z1 + 0.14),
                0.018,
                6,
                teal,
                true,
            );

            // Window sill ledge.
            let dx = x1 - x0;
            let dz = z1 - z0;
            let len = (dx * dx + dz * dz).sqrt();
            let yaw = -dz.atan2(dx);
            detail_b.box_rot(
                vec3((x0 + x1) * 0.5, win_y0 - 0.19, (z0 + z1) * 0.5 + 0.10),
                vec3(len + 0.02, 0.40, 0.50),
                Quat::from_rotation_y(yaw),
                pale_steel,
            );

            glows.push(Glow {
                pos: vec3((x0 + x1) * 0.5, win_y1 - 0.10, (z0 + z1) * 0.5 + 0.20),
                size: 0.58,
                color: Color::new(0.20, 0.48, 0.92, 0.07),
                phase: rng.range(0.0, 10.0),
                pulse: 0.10,
            });
        }
        // Vertical mullions at every panel seam and heavy end posts.
        for i in 0..=win_segs {
            let x = -win_x + i as f32 * seg_w;
            detail_b.box_full(
                vec3(x, (win_y0 + win_y1) * 0.5, win_z(x) + 0.10),
                vec3(0.16, win_y1 - win_y0 + 0.34, 0.26),
                dark_steel,
            );
        }
        for side in [-1.0f32, 1.0] {
            let x = side * (win_x + 0.42);
            detail_b.box_full(
                vec3(x, (win_y0 + win_y1) * 0.5, -half_z + 0.30),
                vec3(0.84, win_y1 - win_y0 + 0.55, 0.55),
                dark_steel,
            );
            detail_b.box_full(
                vec3(x, 0.22, -half_z + 0.30),
                vec3(1.10, 0.44, 0.75),
                mid_steel,
            );
        }

        // Keep the player from clipping into the window sill at the glass.
        obstacles.push(Aabb {
            min: vec3(-win_x, 0.0, -half_z + 0.80),
            max: vec3(win_x, 0.60, -half_z + 1.10),
        });

        // ------------------------------------------------ viewing rail and gap
        let rail_z = -half_z + 2.10;
        for (x0, x1) in [(-16.0f32, -3.0f32), (3.0, 16.0)] {
            let len = x1 - x0;
            for k in 0..=6 {
                let x = x0 + len * k as f32 / 6.0;
                detail_b.cylinder_between(
                    vec3(x, 0.10, rail_z),
                    vec3(x, 1.06, rail_z),
                    0.055,
                    8,
                    pale_steel,
                    false,
                );
                if k % 2 == 0 {
                    glows.push(Glow {
                        pos: vec3(x, 1.10, rail_z),
                        size: 0.18,
                        color: Color::new(0.16, 0.60, 0.80, 0.12),
                        phase: rng.range(0.0, 10.0),
                        pulse: 0.20,
                    });
                }
            }
            detail_b.cylinder_between(
                vec3(x0, 1.04, rail_z),
                vec3(x1, 1.04, rail_z),
                0.060,
                8,
                mid_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(x0, 0.56, rail_z),
                vec3(x1, 0.56, rail_z),
                0.036,
                8,
                pale_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(x0, 0.14, rail_z),
                vec3(x1, 0.14, rail_z),
                0.030,
                8,
                dark_steel,
                false,
            );
            obstacles.push(Aabb::from_center_size(
                vec3((x0 + x1) * 0.5, 0.55, rail_z),
                vec3(len, 1.10, 0.18),
            ));
        }

        // --------------------------------------------- holographic star map
        detail_b.frustum(
            vec3(0.0, 0.0, star_map.z),
            2.75,
            2.45,
            0.26,
            10,
            dark_steel,
            false,
            true,
        );
        wall_b.frustum(
            vec3(0.0, 0.26, star_map.z),
            2.20,
            2.02,
            0.80,
            10,
            Color::new(0.26, 0.44, 0.56, 1.0),
            false,
            true,
        );
        detail_b.frustum(
            vec3(0.0, 1.06, star_map.z),
            2.08,
            2.10,
            0.14,
            10,
            mid_steel,
            false,
            true,
        );
        emissive_b.frustum(
            vec3(0.0, 0.20, star_map.z),
            2.62,
            2.62,
            0.05,
            10,
            trim_blue,
            true,
            false,
        );
        emissive_b.frustum(
            vec3(0.0, 1.05, star_map.z),
            2.075,
            2.075,
            0.04,
            10,
            teal,
            true,
            false,
        );
        // Projector pedestal and holo core.
        detail_b.frustum(
            vec3(0.0, 1.20, star_map.z),
            0.55,
            0.30,
            0.62,
            12,
            pale_steel,
            false,
            true,
        );
        emissive_b.frustum(
            vec3(0.0, 1.80, star_map.z),
            0.34,
            0.34,
            0.04,
            12,
            trim_blue,
            true,
            false,
        );
        let holo = vec3(0.0, 2.52, star_map.z);
        emissive_b.sphere_smooth(holo, 0.40, 16, 10, Color::new(0.16, 0.56, 0.96, 1.0), true);
        for (ring_i, (radius, tilt)) in [(0.74f32, 0.0f32), (0.62, 0.85)].iter().enumerate() {
            for i in 0..18 {
                let a = i as f32 * std::f32::consts::TAU / 18.0;
                let p = if *tilt == 0.0 {
                    holo + vec3(a.cos() * radius, 0.0, a.sin() * radius)
                } else {
                    holo + vec3(
                        a.cos() * radius,
                        a.sin() * radius * tilt.sin(),
                        a.sin() * radius * tilt.cos(),
                    )
                };
                emissive_b.box_rot(
                    p,
                    vec3(0.17, 0.022, 0.040),
                    Quat::from_rotation_y(a),
                    if (i + ring_i) % 3 == 0 {
                        cold_white
                    } else {
                        trim_blue
                    },
                );
            }
        }
        for (i, p) in [
            vec3(0.24, 2.32, -0.16),
            vec3(-0.28, 2.66, 0.20),
            vec3(0.10, 2.72, 0.30),
            vec3(0.34, 2.48, -0.30),
            vec3(-0.18, 2.42, -0.26),
        ]
        .iter()
        .enumerate()
        {
            emissive_b.sphere_smooth(
                star_map + *p,
                0.035,
                6,
                4,
                if i % 2 == 0 { cold_white } else { teal },
                true,
            );
        }
        glows.push(Glow {
            pos: holo,
            size: 1.55,
            color: Color::new(0.14, 0.48, 0.95, 0.20),
            phase: 1.3,
            pulse: 0.30,
        });
        // Hard cover: the plinth and its drum.
        obstacles.push(Aabb::from_center_size(
            vec3(0.0, 0.70, star_map.z),
            vec3(5.40, 1.40, 5.40),
        ));

        // ------------------------------------------------ side benches/consoles
        for side in [-1.0f32, 1.0] {
            let bx = side * (half_x - 0.95);
            let yaw = if side > 0.0 {
                -std::f32::consts::FRAC_PI_2
            } else {
                std::f32::consts::FRAC_PI_2
            };
            for (i, z) in [-6.0f32, 0.0, 6.0].iter().enumerate() {
                detail_b.box_full(vec3(bx, 0.30, *z), vec3(1.50, 0.60, 3.20), bench_blue);
                detail_b.box_full(vec3(bx, 0.63, *z), vec3(1.62, 0.08, 3.30), mid_steel);
                detail_b.box_full(
                    vec3(bx + side * 0.62, 0.86, *z),
                    vec3(0.12, 0.52, 3.30),
                    dark_steel,
                );
                let face = vec3(bx - side * 0.78, 0.92, *z);
                emissive_panel(
                    &mut emissive_b,
                    face,
                    yaw,
                    2.55,
                    0.34,
                    if i % 2 == 0 {
                        Color::new(0.10, 0.40, 0.58, 1.0)
                    } else {
                        Color::new(0.10, 0.52, 0.54, 1.0)
                    },
                );
                emissive_panel(
                    &mut emissive_b,
                    face + vec3(0.0, -0.22, 0.0),
                    yaw,
                    1.30,
                    0.045,
                    cold_white,
                );
                glows.push(Glow {
                    pos: face + vec3(0.0, 0.10, 0.0),
                    size: 0.42,
                    color: Color::new(0.16, 0.52, 0.86, 0.10),
                    phase: rng.range(0.0, 10.0),
                    pulse: 0.18,
                });
                let x0 = bx - 0.81;
                let x1 = bx + 0.81;
                obstacles.push(Aabb {
                    min: vec3(x0.min(x1), 0.0, z - 1.68),
                    max: vec3(x0.max(x1), 1.12, z + 1.68),
                });
            }
        }

        // --------------------------------------------------------- cargo crates
        for (i, (x, z, w, h, d)) in [
            (-13.5f32, 4.2f32, 2.45f32, 1.40f32, 1.90f32),
            (13.2, 4.4, 2.05, 1.20, 1.80),
            (12.8, -4.8, 2.60, 1.60, 1.85),
            (-12.6, -4.4, 2.20, 1.30, 1.70),
        ]
        .into_iter()
        .enumerate()
        {
            crates.push(CrateInstance {
                model: i as u8 % 3,
                pos: vec3(x, 0.0, z),
                size: vec3(w, h, d),
            });
            obstacles.push(Aabb {
                min: vec3(x - w * 0.5, 0.0, z - d * 0.5),
                max: vec3(x + w * 0.5, h, z + d * 0.5),
            });
        }

        // --------------------------------------------------- entry door and sign
        detail_b.box_full(
            vec3(0.0, 1.30, half_z - 0.16),
            vec3(6.8, 2.60, 0.22),
            dark_steel,
        );
        for x in [-3.45f32, 3.45] {
            detail_b.box_full(
                vec3(x, 1.30, half_z - 0.26),
                vec3(0.22, 2.66, 0.36),
                mid_steel,
            );
        }
        detail_b.box_full(
            vec3(0.0, 2.62, half_z - 0.24),
            vec3(7.2, 0.16, 0.36),
            mid_steel,
        );
        detail_b.box_full(
            vec3(0.0, 1.30, half_z - 0.28),
            vec3(0.08, 2.55, 0.05),
            Color::new(0.03, 0.05, 0.07, 1.0),
        );
        for x in [-2.4f32, 2.4] {
            emissive_b.box_full(vec3(x, 2.30, half_z - 0.32), vec3(0.30, 0.06, 0.03), teal);
        }
        hazard_b.quad(
            [
                vec3(3.15, 0.20, half_z - 0.36),
                vec3(-3.15, 0.20, half_z - 0.36),
                vec3(-3.15, 0.64, half_z - 0.36),
                vec3(3.15, 0.64, half_z - 0.36),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        let sign_w = 8.0;
        let sign_h = 2.0;
        let sign_y = 3.55;
        sign_b.quad(
            [
                vec3(sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
                vec3(sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        for y in [sign_y - sign_h * 0.5 - 0.06, sign_y + sign_h * 0.5 + 0.06] {
            detail_b.box_full(
                vec3(0.0, y, half_z - 0.10),
                vec3(sign_w + 0.22, 0.10, 0.12),
                mid_steel,
            );
        }

        // Warning placards flanking the entry and on the side walls.
        for cx in [-12.0f32, 12.0] {
            let w = 4.2;
            let h = 2.1;
            let cy = 2.55;
            warning_b.quad(
                [
                    vec3(cx + w * 0.5, cy - h * 0.5, half_z - 0.14),
                    vec3(cx - w * 0.5, cy - h * 0.5, half_z - 0.14),
                    vec3(cx - w * 0.5, cy + h * 0.5, half_z - 0.14),
                    vec3(cx + w * 0.5, cy + h * 0.5, half_z - 0.14),
                ],
                [
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                    vec2(0.0, 0.0),
                ],
                pal::WHITE,
                false,
            );
            for y in [cy - h * 0.5 - 0.05, cy + h * 0.5 + 0.05] {
                detail_b.box_full(
                    vec3(cx, y, half_z - 0.10),
                    vec3(w + 0.20, 0.10, 0.12),
                    mid_steel,
                );
            }
        }
        // Observation Deck banners on the side walls, clear of the wall ribs.
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.16);
            let cz = -6.0;
            let w = 3.4;
            let h = 0.85;
            let cy = 2.90;
            if side > 0.0 {
                sign_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            } else {
                sign_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            }
            for y in [cy - h * 0.5 - 0.04, cy + h * 0.5 + 0.04] {
                detail_b.box_full(
                    vec3(side * (half_x - 0.20), y, cz),
                    vec3(0.10, 0.08, w + 0.16),
                    mid_steel,
                );
            }
        }

        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.16);
            let cz = -2.0;
            let w = 3.0;
            let h = 1.5;
            let cy = 2.55;
            if side > 0.0 {
                warning_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            } else {
                warning_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            }
            for y in [cy - h * 0.5 - 0.05, cy + h * 0.5 + 0.05] {
                detail_b.box_full(
                    vec3(side * (half_x - 0.20), y, cz),
                    vec3(0.10, 0.10, w + 0.20),
                    mid_steel,
                );
            }
        }

        // --------------------------------------------------- ceiling and vents
        for z in (-8..=8).step_by(4) {
            let z = z as f32;
            detail_b.box_full(
                vec3(0.0, ceiling - 0.12, z),
                vec3(half_x * 2.0, 0.16, 0.22),
                dark_steel,
            );
        }
        for x in [-13.0f32, 13.0] {
            detail_b.box_full(
                vec3(x, ceiling - 0.10, 0.0),
                vec3(0.18, 0.14, half_z * 2.0 - 0.5),
                mid_steel,
            );
        }
        for x in [-7.0f32, 7.0] {
            emissive_b.box_full(
                vec3(x, ceiling - 0.04, 0.0),
                vec3(0.22, 0.06, 18.0),
                cold_white,
            );
            for k in 0..5 {
                glows.push(Glow {
                    pos: vec3(x, ceiling - 0.18, -8.0 + k as f32 * 4.0),
                    size: 0.85,
                    color: Color::new(0.45, 0.75, 0.92, 0.08),
                    phase: rng.range(0.0, 10.0),
                    pulse: 0.12,
                });
            }
        }
        for (x, z) in [(-12.0f32, 0.0f32), (12.0, 0.0)] {
            detail_b.box_full(vec3(x, ceiling - 0.05, z), vec3(1.5, 0.08, 1.0), dark_steel);
            for k in 0..4 {
                detail_b.box_full(
                    vec3(x - 0.5 + k as f32 * 0.33, ceiling - 0.09, z),
                    vec3(0.07, 0.05, 0.85),
                    pale_steel,
                );
            }
        }
        // Wall vent grilles above the benches.
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.20);
            detail_b.box_full(vec3(x, 3.05, 4.6), vec3(0.06, 0.82, 1.4), dark_steel);
            for k in 0..4 {
                detail_b.box_full(
                    vec3(x - side * 0.04, 2.76 + k as f32 * 0.19, 4.6),
                    vec3(0.04, 0.07, 1.20),
                    pale_steel,
                );
            }
        }

        // ------------------------------------------------------------- vents
        for p in [
            vec3(-8.0, 0.02, 6.0),
            vec3(8.0, 0.02, 6.0),
            vec3(0.0, 0.02, -6.5),
        ] {
            detail_b.box_full(
                p,
                vec3(1.15, 0.025, 1.15),
                Color::new(0.03, 0.06, 0.08, 1.0),
            );
            for i in 0..4 {
                detail_b.box_full(
                    p + vec3(-0.42 + i as f32 * 0.28, 0.02, 0.0),
                    vec3(0.08, 0.022, 1.05),
                    Color::new(0.16, 0.26, 0.30, 1.0),
                );
            }
            vents.push(p);
        }

        // ----------------------------------------------------------- emergency
        // Sparse warm beacons keep the cold gallery from reading as flat.
        for (i, (sx, sz)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .enumerate()
        {
            let p = vec3(sx * 20.6, 4.16, sz * 9.2);
            emissive_b.sphere(p, 0.13, 8, 6, Color::new(1.0, 0.48, 0.14, 1.0), true);
            glows.push(Glow {
                pos: p,
                size: 0.60,
                color: Color::new(1.0, 0.34, 0.08, 0.14),
                phase: i as f32 * 1.9,
                pulse: 0.38,
            });
        }

        // ----------------------------- starboard chart bay and forward service
        // The bay slots into the gap between the two right-hand viewing
        // benches. Its doorway faces the gallery floor, clear of every enemy
        // marker and the central star-map plinth.
        let bay_wall = Color::new(0.10, 0.17, 0.22, 1.0);
        let bay_h = 3.10;
        let bay_x = 17.10f32;
        let bay_x_out = 21.90f32;
        let bay_z0 = 1.85f32;
        let bay_z1 = 4.15f32;
        let bay_door0 = 2.15f32;
        let bay_door1 = 3.85f32;
        for z in [bay_z0, bay_z1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((bay_x + bay_x_out) * 0.5, bay_h * 0.5, z),
                vec3(bay_x_out - bay_x, bay_h, 0.26),
                bay_wall,
            );
        }
        for (z0, z1) in [(bay_z0, bay_door0), (bay_door1, bay_z1)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(bay_x, bay_h * 0.5, (z0 + z1) * 0.5),
                vec3(0.26, bay_h, z1 - z0),
                bay_wall,
            );
        }
        detail_b.box_full(
            vec3(bay_x, 2.78, (bay_door0 + bay_door1) * 0.5),
            vec3(0.30, 0.55, bay_door1 - bay_door0),
            mid_steel,
        );
        for z in [bay_door0, bay_door1] {
            detail_b.box_full(
                vec3(bay_x - 0.14, 1.32, z),
                vec3(0.12, 2.64, 0.12),
                pale_steel,
            );
            emissive_b.box_full(vec3(bay_x - 0.21, 2.12, z), vec3(0.03, 0.26, 0.045), teal);
        }
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(21.72, 0.0, 3.00),
            -std::f32::consts::FRAC_PI_2,
            1.60,
            0.54,
            Color::new(0.10, 0.48, 0.56, 1.0),
            teal,
            mid_steel,
            dark_steel,
            0.8,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(19.60, 0.0, 2.20),
            0.0,
            1.05,
            0.30,
            1.85,
            mid_steel,
            dark_steel,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(19.60, 0.0, 3.80),
            std::f32::consts::PI,
            1.05,
            0.30,
            1.85,
            mid_steel,
            dark_steel,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(17.74, 0.0, 3.66),
            0.28,
            0.94,
            Color::new(0.20, 0.30, 0.34, 1.0),
            teal,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(18.20, 0.0, bay_z0 + 0.15),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.50, 0.08, 0.05, 1.0),
            teal,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(21.96, 3.02, 3.00),
            -std::f32::consts::FRAC_PI_2,
            1.20,
            0.66,
            pale_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(bay_x - 0.18, 1.76, 3.92),
            -std::f32::consts::FRAC_PI_2,
            0.40,
            0.54,
            0.14,
            mid_steel,
            dark_steel,
            teal,
        );
        emissive_b.box_full(vec3(19.35, 2.98, 3.00), vec3(1.30, 0.045, 0.30), cold_white);
        glows.push(Glow {
            pos: vec3(19.35, 2.88, 3.00),
            size: 0.65,
            color: Color::new(0.35, 0.70, 0.88, 0.09),
            phase: 1.1,
            pulse: 0.12,
        });
        add_decal(
            &mut decal_b,
            vec3(bay_x - 0.165, 2.78, (bay_door0 + bay_door1) * 0.5),
            -std::f32::consts::FRAC_PI_2,
            1.35,
            0.52,
            6,
        );
        add_decal(
            &mut decal_b,
            vec3(19.60, 2.45, bay_z0 + 0.145),
            0.0,
            0.95,
            0.36,
            14,
        );
        panel_quad(
            &mut warning_b,
            vec3(19.60, 2.05, bay_z1 - 0.145),
            std::f32::consts::PI,
            1.05,
            0.55,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // Front-right service passage: a 1.75 m-wide recess with an inner door
        // and an open end, tucked between the entry blast door and the bay.
        let run_z = 8.75f32;
        let run_x0 = 12.90f32;
        let run_h = 3.20;
        solid_box(
            &mut detail_b,
            &mut obstacles,
            vec3(run_x0, run_h * 0.5, (run_z + half_z) * 0.5),
            vec3(0.26, run_h, half_z - run_z),
            bay_wall,
        );
        for (x0, x1) in [(12.90f32, 14.40f32), (16.20, 17.00)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, run_h * 0.5, run_z),
                vec3(x1 - x0, run_h, 0.26),
                bay_wall,
            );
        }
        for x in [13.35f32, 14.05, 16.45, 16.85] {
            detail_b.box_full(
                vec3(x, run_h * 0.44, run_z - 0.16),
                vec3(0.16, run_h * 0.76, 0.10),
                pale_steel,
            );
        }
        add_wall_vent(
            &mut detail_b,
            vec3(15.20, 2.72, half_z - 0.10),
            std::f32::consts::PI,
            1.20,
            0.72,
            pale_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(run_x0 + 0.18, 1.80, 9.62),
            std::f32::consts::FRAC_PI_2,
            0.42,
            0.56,
            0.15,
            mid_steel,
            dark_steel,
            teal,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(15.80, 0.0, 6.40),
            0.30,
            0.94,
            Color::new(0.18, 0.30, 0.36, 1.0),
            teal,
        );
        emissive_b.box_full(vec3(15.00, 0.026, 9.40), vec3(3.80, 0.014, 0.05), teal);
        add_cable_run(
            &mut detail_b,
            vec3(13.10, 4.30, 9.10),
            vec3(16.80, 4.30, 9.10),
            0.14,
            0.030,
            dark_steel,
        );
        panel_quad(
            &mut warning_b,
            vec3(16.55, 2.02, run_z - 0.145),
            std::f32::consts::PI,
            0.82,
            0.45,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        add_decal(
            &mut decal_b,
            vec3(15.55, 1.58, half_z - 0.145),
            std::f32::consts::PI,
            1.20,
            0.38,
            7,
        );

        // Extra consoles: port wall gap and a free-standing gallery desk.
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(-21.25, 0.0, -3.00),
            std::f32::consts::FRAC_PI_2,
            1.80,
            0.55,
            Color::new(0.10, 0.44, 0.52, 1.0),
            cold_white,
            mid_steel,
            dark_steel,
            1.4,
        );
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(8.60, 0.0, 7.40),
            0.0,
            1.80,
            0.60,
            Color::new(0.12, 0.40, 0.62, 1.0),
            teal,
            mid_steel,
            dark_steel,
            2.8,
        );
        add_decal(
            &mut decal_b,
            vec3(-21.95, 2.10, -3.00),
            std::f32::consts::FRAC_PI_2,
            0.90,
            0.42,
            9,
        );
        add_cable_spool(
            &mut detail_b,
            &mut obstacles,
            vec3(15.20, 0.0, 0.00),
            0.0,
            pale_steel,
            Color::new(0.20, 0.34, 0.40, 1.0),
        );
        add_tool_cart(
            &mut detail_b,
            &mut obstacles,
            vec3(-15.60, 0.0, 6.20),
            0.20,
            Color::new(0.26, 0.36, 0.42, 1.0),
            dark_steel,
            cold_white,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(-8.60, 0.0, half_z - 0.16),
            std::f32::consts::PI,
            Color::new(0.50, 0.08, 0.05, 1.0),
            cold_white,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-21.95, 1.85, 4.90),
            std::f32::consts::FRAC_PI_2,
            0.44,
            0.58,
            0.15,
            mid_steel,
            dark_steel,
            teal,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-20.80, 4.30, -0.20),
            vec3(-6.80, 4.30, -0.20),
            0.18,
            0.030,
            trim_blue,
        );

        let mut meshes = Vec::new();
        meshes.push(floor_b.static_mesh(Some(textures.obs_floor.clone())));
        meshes.push(wall_b.static_mesh(Some(textures.wall.clone())));
        meshes.push(ceiling_b.static_mesh(Some(textures.ceiling.clone())));
        meshes.push(window_b.static_mesh(Some(textures.obs_starfield.clone())));
        meshes.push(sign_b.static_mesh(Some(textures.obs_sign.clone())));
        meshes.push(warning_b.static_mesh(Some(textures.warning.clone())));
        meshes.push(hazard_b.static_mesh(Some(textures.hazard.clone())));
        meshes.push(crate_b.static_mesh(Some(textures.crate_tex.clone())));
        meshes.push(decal_b.static_mesh(Some(textures.decals.clone())));
        meshes.push(detail_b.static_mesh(None));
        meshes.push(emissive_b.static_mesh(None));

        Self {
            half_x,
            half_z,
            wall_h,
            obstacles,
            meshes,
            glows,
            vents,
            crates,
            player_spawn,
            nav_console: Some(vec3(8.60, 1.30, 7.40)),
            enemy_spawn_markers,
            channel: None,
            deck_style: DeckStyle::Original,
        }
    }

    /// Build the Engine Room arena: the industrial heart of Red Dwarf and the
    /// mini-season finale. A towering reactor core under an extraction hood
    /// dominates the back of the hall, ringed by hazard deck markings and
    /// flanked by coolant tanks and pipe columns. Raised catwalks with solid
    /// railings run along the side and back walls; they are visual only, and
    /// all combat stays on the main floor plane.
    ///
    /// The existing generators are untouched. Game/menu integration can opt
    /// into this arena by calling this method in place of [`World::generate`].
    #[allow(dead_code)]
    pub fn generate_engine_room(textures: &Textures, rng: &mut Rng) -> Self {
        let half_x = 20.0;
        let half_z = 14.0;
        let wall_h = 5.6;
        let ceiling = 5.45;
        let player_spawn = vec3(0.0, 0.0, 10.40);
        let reactor = vec3(0.0, 0.0, -3.20);
        let enemy_spawn_markers = vec![
            vec3(-16.0, 0.0, -10.0),
            vec3(16.0, 0.0, -10.0),
            vec3(-16.0, 0.0, 9.4),
            vec3(16.0, 0.0, 9.4),
            vec3(-9.2, 0.0, 1.2),
            vec3(9.2, 0.0, 1.2),
        ];

        let mut floor_b = MeshBuilder::new();
        let mut wall_b = MeshBuilder::new();
        let mut ceiling_b = MeshBuilder::new();
        let mut catwalk_b = MeshBuilder::new();
        let mut sign_b = MeshBuilder::new();
        let mut warning_b = MeshBuilder::new();
        let mut hazard_b = MeshBuilder::new();
        let crate_b = MeshBuilder::new();
        let mut pipe_b = MeshBuilder::new();
        let mut detail_b = MeshBuilder::new();
        let mut emissive_b = MeshBuilder::new();
        let mut decal_b = MeshBuilder::new();
        let mut obstacles: Vec<Aabb> = Vec::new();
        let mut crates: Vec<CrateInstance> = Vec::new();
        let mut glows: Vec<Glow> = Vec::new();
        let mut vents: Vec<Vec3> = Vec::new();

        let dark_steel = Color::new(0.08, 0.09, 0.10, 1.0);
        let mid_steel = Color::new(0.17, 0.18, 0.19, 1.0);
        let plate_steel = Color::new(0.26, 0.27, 0.28, 1.0);
        let rail_steel = Color::new(0.38, 0.37, 0.34, 1.0);
        let pipe_red = Color::new(0.58, 0.14, 0.08, 1.0);
        let pipe_green = Color::new(0.14, 0.32, 0.20, 1.0);
        let pipe_amber = Color::new(0.68, 0.38, 0.07, 1.0);
        let coolant_teal = Color::new(0.16, 0.48, 0.52, 1.0);
        let hot_orange = Color::new(1.0, 0.34, 0.06, 1.0);
        let hot_red = Color::new(0.96, 0.10, 0.05, 1.0);
        let amber = Color::new(1.0, 0.52, 0.09, 1.0);

        // ---------------------------------------------------------------- floor
        floor_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, 0.0, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, half_z * 2.0 * 0.55),
                vec2(half_x * 2.0 * 0.55, 0.0),
            ],
            pal::WHITE,
            false,
        );

        // Hazard border around the deck perimeter.
        let e = 0.40;
        let hs = 1.6;
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, -half_z),
                vec3(-half_x, 0.012, -half_z + e),
                vec3(half_x, 0.012, -half_z + e),
                vec3(half_x, 0.012, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, e * hs),
                vec2(half_x * 2.0 * hs, e * hs),
                vec2(half_x * 2.0 * hs, 0.0),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, half_z - e),
                vec3(half_x, 0.012, half_z - e),
                vec3(half_x, 0.012, half_z),
                vec3(-half_x, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * hs, 0.0),
                vec2(half_x * 2.0 * hs, e * hs),
                vec2(0.0, e * hs),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(-half_x, 0.012, -half_z),
                vec3(-half_x + e, 0.012, -half_z),
                vec3(-half_x + e, 0.012, half_z),
                vec3(-half_x, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(e * hs, 0.0),
                vec2(e * hs, half_z * 2.0 * hs),
                vec2(0.0, half_z * 2.0 * hs),
            ],
            pal::WHITE,
            false,
        );
        hazard_b.quad(
            [
                vec3(half_x - e, 0.012, -half_z),
                vec3(half_x, 0.012, -half_z),
                vec3(half_x, 0.012, half_z),
                vec3(half_x - e, 0.012, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(e * hs, 0.0),
                vec2(e * hs, half_z * 2.0 * hs),
                vec2(0.0, half_z * 2.0 * hs),
            ],
            pal::WHITE,
            false,
        );

        // Amber guide lines funnel the player towards the reactor.
        for x in [-2.30f32, 2.30] {
            emissive_b.box_full(vec3(x, 0.028, 7.35), vec3(0.06, 0.016, 10.30), amber);
            for k in 0..=4 {
                glows.push(Glow {
                    pos: vec3(x, 0.09, 2.7 + k as f32 * 2.3),
                    size: 0.24,
                    color: Color::new(1.0, 0.34, 0.04, 0.14),
                    phase: k as f32 * 1.6 + x,
                    pulse: 0.16,
                });
            }
        }
        // Containment hazard band and glowing ring around the reactor plinth.
        let ring_r = 5.30f32;
        let rw = 0.42f32;
        for (x0, x1, z0, z1) in [
            (-ring_r, ring_r, reactor.z - ring_r, reactor.z - ring_r + rw),
            (-ring_r, ring_r, reactor.z + ring_r - rw, reactor.z + ring_r),
            (
                -ring_r,
                -ring_r + rw,
                reactor.z - ring_r,
                reactor.z + ring_r,
            ),
            (ring_r - rw, ring_r, reactor.z - ring_r, reactor.z + ring_r),
        ] {
            let lx = x1 - x0;
            let lz = z1 - z0;
            hazard_b.quad(
                [
                    vec3(x0, 0.014, z0),
                    vec3(x0, 0.014, z1),
                    vec3(x1, 0.014, z1),
                    vec3(x1, 0.014, z0),
                ],
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, lz * 1.6),
                    vec2(lx * 1.6, lz * 1.6),
                    vec2(lx * 1.6, 0.0),
                ],
                pal::WHITE,
                false,
            );
        }
        for i in 0..20 {
            let a = i as f32 * std::f32::consts::TAU / 20.0;
            let p = reactor + vec3(a.sin() * 4.92, 0.022, a.cos() * 4.92);
            emissive_b.box_rot(
                p,
                vec3(0.52, 0.012, 0.075),
                Quat::from_rotation_y(a),
                if i % 2 == 0 { amber } else { hot_red },
            );
            if i % 2 == 0 {
                glows.push(Glow {
                    pos: p + vec3(0.0, 0.06, 0.0),
                    size: 0.26,
                    color: Color::new(1.0, 0.30, 0.05, 0.16),
                    phase: i as f32 * 1.4,
                    pulse: 0.24,
                });
            }
        }

        // --------------------------------------------------------------- ceiling
        ceiling_b.quad(
            [
                vec3(-half_x, ceiling, -half_z),
                vec3(half_x, ceiling, -half_z),
                vec3(half_x, ceiling, half_z),
                vec3(-half_x, ceiling, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * 0.5, 0.0),
                vec2(half_x * 2.0 * 0.5, half_z * 2.0 * 0.5),
                vec2(0.0, half_z * 2.0 * 0.5),
            ],
            Color::new(0.62, 0.60, 0.58, 1.0),
            false,
        );

        // ----------------------------------------------------------------- walls
        let uv = 0.36;
        wall_b.quad(
            [
                vec3(-half_x, 0.0, -half_z),
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.78, 0.70, 0.64, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, half_z),
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, wall_h, half_z),
                vec3(half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_x * 2.0 * uv, 0.0),
                vec2(half_x * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.78, 0.70, 0.64, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(-half_x, 0.0, half_z),
                vec3(-half_x, 0.0, -half_z),
                vec3(-half_x, wall_h, -half_z),
                vec3(-half_x, wall_h, half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.72, 0.66, 0.61, 1.0),
            false,
        );
        wall_b.quad(
            [
                vec3(half_x, 0.0, -half_z),
                vec3(half_x, 0.0, half_z),
                vec3(half_x, wall_h, half_z),
                vec3(half_x, wall_h, -half_z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(half_z * 2.0 * uv, 0.0),
                vec2(half_z * 2.0 * uv, wall_h * uv),
                vec2(0.0, wall_h * uv),
            ],
            Color::new(0.72, 0.66, 0.61, 1.0),
            false,
        );

        // Wall ribs, base skirting and corner service pipes.
        for x in (-18..=18).step_by(4) {
            let x = x as f32;
            detail_b.box_full(
                vec3(x, wall_h * 0.5, -half_z + 0.12),
                vec3(0.30, wall_h, 0.20),
                dark_steel,
            );
            if x.abs() >= 12.0 {
                detail_b.box_full(
                    vec3(x, wall_h * 0.5, half_z - 0.12),
                    vec3(0.30, wall_h, 0.20),
                    dark_steel,
                );
            }
        }
        for z in (-12..=12).step_by(4) {
            let z = z as f32;
            for side in [-1.0f32, 1.0] {
                detail_b.box_full(
                    vec3(side * (half_x - 0.12), wall_h * 0.5, z),
                    vec3(0.22, wall_h, 0.30),
                    dark_steel,
                );
            }
        }
        for side in [-1.0f32, 1.0] {
            detail_b.box_full(
                vec3(side * (half_x - 0.20), 0.18, 0.0),
                vec3(0.40, 0.36, half_z * 2.0),
                dark_steel,
            );
            detail_b.box_full(
                vec3(0.0, 0.18, side * (half_z - 0.20)),
                vec3(half_x * 2.0, 0.36, 0.40),
                dark_steel,
            );
        }
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let x = sx * (half_x - 0.42);
            let z = sz * (half_z - 0.42);
            pipe_b.cylinder_between(
                vec3(x, 0.0, z),
                vec3(x, wall_h - 0.05, z),
                0.16,
                10,
                pipe_red,
                false,
            );
            pipe_b.cylinder_between(
                vec3(x - sx * 0.32, 0.0, z),
                vec3(x - sx * 0.32, wall_h - 0.05, z),
                0.09,
                8,
                pipe_amber,
                false,
            );
            for y in [1.2f32, 2.6, 4.0] {
                detail_b.cylinder_between(
                    vec3(x, y, z),
                    vec3(x, y + 0.16, z),
                    0.21,
                    6,
                    plate_steel,
                    false,
                );
            }
        }
        // Long high-pressure runs along the side and back walls.
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.34);
            for (y, r, c) in [
                (3.42f32, 0.20f32, pipe_red),
                (3.78, 0.14, pipe_amber),
                (4.08, 0.11, coolant_teal),
            ] {
                pipe_b.cylinder_between(
                    vec3(x, y, -half_z + 0.40),
                    vec3(x, y, half_z - 0.40),
                    r,
                    8,
                    c,
                    false,
                );
            }
            for z in (-10..=10).step_by(5) {
                let z = z as f32;
                detail_b.box_full(
                    vec3(side * (half_x - 0.30), 3.75, z),
                    vec3(0.60, 1.10, 0.22),
                    dark_steel,
                );
            }
        }
        for (y, r, c) in [
            (3.42f32, 0.20f32, pipe_red),
            (3.78, 0.14, pipe_amber),
            (4.08, 0.11, coolant_teal),
        ] {
            pipe_b.cylinder_between(
                vec3(-half_x + 0.45, y, -half_z + 0.34),
                vec3(half_x - 0.45, y, -half_z + 0.34),
                r,
                8,
                c,
                false,
            );
        }

        // Ceiling trusses, lamps and extraction ducting.
        for z in (-12..=12).step_by(4) {
            let z = z as f32;
            detail_b.box_full(
                vec3(0.0, ceiling - 0.14, z),
                vec3(half_x * 2.0, 0.22, 0.30),
                dark_steel,
            );
        }
        for x in [-8.0f32, 0.0, 8.0] {
            detail_b.box_full(
                vec3(x, ceiling - 0.10, 0.0),
                vec3(0.22, 0.18, half_z * 2.0 - 0.6),
                mid_steel,
            );
        }
        let lamps = [
            (vec3(-10.5, ceiling - 0.05, -8.0), amber),
            (vec3(10.5, ceiling - 0.05, -8.0), amber),
            (vec3(-10.5, ceiling - 0.05, 1.0), hot_red),
            (vec3(10.5, ceiling - 0.05, 1.0), hot_red),
            (vec3(-10.5, ceiling - 0.05, 10.0), amber),
            (vec3(10.5, ceiling - 0.05, 10.0), amber),
        ];
        for (i, (p, color)) in lamps.iter().enumerate() {
            detail_b.box_full(*p + vec3(0.0, 0.02, 0.0), vec3(2.4, 0.10, 0.42), dark_steel);
            emissive_b.box_full(*p - vec3(0.0, 0.05, 0.0), vec3(2.1, 0.05, 0.20), *color);
            glows.push(Glow {
                pos: *p - vec3(0.0, 0.20, 0.0),
                size: 1.15,
                color: Color::new(color.r * 0.8, 0.16, 0.05, 0.11),
                phase: i as f32 * 1.3,
                pulse: 0.18,
            });
        }
        // Circular extraction collar above the reactor.
        for i in 0..16 {
            let a = i as f32 * std::f32::consts::TAU / 16.0;
            let p = reactor + vec3(a.sin() * 2.35, ceiling - 0.22, a.cos() * 2.35);
            detail_b.box_rot(
                p,
                vec3(0.50, 0.18, 0.16),
                Quat::from_rotation_y(a),
                mid_steel,
            );
            if i % 2 == 0 {
                emissive_b.box_rot(
                    p - vec3(0.0, 0.11, 0.0),
                    vec3(0.42, 0.035, 0.09),
                    Quat::from_rotation_y(a),
                    hot_orange,
                );
            }
        }

        // ------------------------------------------------ catwalks and railings
        // Raised side galleries and a back gallery: visual only. Their inner
        // railings are solid so the player and Daleks stay on the main deck.
        let cat_y = 1.37;
        let cat_top = 1.45;
        for side in [-1.0f32, 1.0] {
            let x_in = side * 17.70;
            let x_out = side * 19.62;
            let mid_x = (x_in + x_out) * 0.5;
            let width = (x_out - x_in).abs();
            catwalk_b.box_full(
                vec3(mid_x, cat_y, -0.10),
                vec3(width, 0.16, 25.00),
                Color::new(0.82, 0.84, 0.86, 1.0),
            );
            detail_b.box_full(
                vec3(x_in, cat_y + 0.02, -0.10),
                vec3(0.24, 0.24, 25.00),
                dark_steel,
            );
            for k in 0..=8 {
                let z = -12.60 + k as f32 * (25.00 / 8.0);
                catwalk_b.box_full(
                    vec3(mid_x, cat_top + 0.004, z),
                    vec3(width, 0.008, 0.045),
                    Color::new(0.10, 0.11, 0.12, 1.0),
                );
            }
            // Hazard lip along the gallery's inner edge.
            let lip0 = x_in;
            let lip1 = x_in + side * 0.36;
            hazard_b.quad(
                [
                    vec3(lip0.min(lip1), cat_top + 0.008, -12.60),
                    vec3(lip0.min(lip1), cat_top + 0.008, 12.40),
                    vec3(lip0.max(lip1), cat_top + 0.008, 12.40),
                    vec3(lip0.max(lip1), cat_top + 0.008, -12.60),
                ],
                [
                    vec2(0.0, 0.0),
                    vec2(0.0, 25.0 * 1.4),
                    vec2(0.36 * 1.4, 25.0 * 1.4),
                    vec2(0.36 * 1.4, 0.0),
                ],
                pal::WHITE,
                false,
            );

            // Diagonal support brackets down to the wall.
            for k in 0..=4 {
                let z = -10.5 + k as f32 * 5.25;
                detail_b.cylinder_between(
                    vec3(side * 19.45, 0.55, z),
                    vec3(side * 17.95, 1.30, z),
                    0.075,
                    4,
                    plate_steel,
                    false,
                );
            }

            // Railing posts, rails and an emergency-lit top cap.
            let rail_x = side * 17.70;
            let z0 = -11.70f32;
            let z1 = 12.30f32;
            for k in 0..=10 {
                let z = z0 + (z1 - z0) * k as f32 / 10.0;
                detail_b.cylinder_between(
                    vec3(rail_x, cat_top, z),
                    vec3(rail_x, 2.55, z),
                    0.050,
                    4,
                    rail_steel,
                    false,
                );
                if k % 2 == 0 {
                    glows.push(Glow {
                        pos: vec3(rail_x, 2.58, z),
                        size: 0.17,
                        color: Color::new(1.0, 0.36, 0.05, 0.15),
                        phase: rng.range(0.0, 10.0),
                        pulse: 0.22,
                    });
                }
            }
            for (y, r, c) in [
                (1.60f32, 0.042f32, dark_steel),
                (2.06, 0.040, rail_steel),
                (2.50, 0.058, rail_steel),
            ] {
                detail_b.cylinder_between(vec3(rail_x, y, z0), vec3(rail_x, y, z1), r, 4, c, false);
            }
            emissive_b.cylinder_between(
                vec3(rail_x, 2.555, z0),
                vec3(rail_x, 2.555, z1),
                0.016,
                4,
                amber,
                true,
            );
            obstacles.push(Aabb::from_center_size(
                vec3(rail_x, 1.30, (z0 + z1) * 0.5),
                vec3(0.30, 2.60, z1 - z0),
            ));
        }

        // Back gallery deck and railing.
        catwalk_b.box_full(
            vec3(0.0, cat_y, -12.66),
            vec3(39.24, 0.16, 1.90),
            Color::new(0.82, 0.84, 0.86, 1.0),
        );
        for k in 0..=10 {
            let x = -18.8 + k as f32 * (37.6 / 10.0);
            catwalk_b.box_full(
                vec3(x, cat_top + 0.004, -12.66),
                vec3(0.045, 0.008, 1.90),
                Color::new(0.10, 0.11, 0.12, 1.0),
            );
        }
        hazard_b.quad(
            [
                vec3(-17.70, cat_top + 0.008, -11.70),
                vec3(-17.70, cat_top + 0.008, -11.34),
                vec3(17.70, cat_top + 0.008, -11.34),
                vec3(17.70, cat_top + 0.008, -11.70),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, 0.36 * 1.4),
                vec2(35.4 * 1.4, 0.36 * 1.4),
                vec2(35.4 * 1.4, 0.0),
            ],
            pal::WHITE,
            false,
        );
        let back_rail_z = -11.70f32;
        for k in 0..=14 {
            let x = -17.70 + k as f32 * (35.4 / 14.0);
            detail_b.cylinder_between(
                vec3(x, cat_top, back_rail_z),
                vec3(x, 2.55, back_rail_z),
                0.050,
                4,
                rail_steel,
                false,
            );
            if k % 2 == 0 {
                glows.push(Glow {
                    pos: vec3(x, 2.58, back_rail_z),
                    size: 0.17,
                    color: Color::new(1.0, 0.36, 0.05, 0.15),
                    phase: rng.range(0.0, 10.0),
                    pulse: 0.22,
                });
            }
        }
        for (y, r, c) in [
            (1.60f32, 0.042f32, dark_steel),
            (2.06, 0.040, rail_steel),
            (2.50, 0.058, rail_steel),
        ] {
            detail_b.cylinder_between(
                vec3(-17.70, y, back_rail_z),
                vec3(17.70, y, back_rail_z),
                r,
                4,
                c,
                false,
            );
        }
        emissive_b.cylinder_between(
            vec3(-17.70, 2.555, back_rail_z),
            vec3(17.70, 2.555, back_rail_z),
            0.016,
            4,
            amber,
            true,
        );
        obstacles.push(Aabb::from_center_size(
            vec3(0.0, 1.30, back_rail_z),
            vec3(35.4, 2.60, 0.30),
        ));
        // Access ladders: visual only, tucked against the back wall.
        for x in [-12.5f32, 12.5] {
            for ox in [-0.30f32, 0.30] {
                detail_b.cylinder_between(
                    vec3(x + ox, cat_top, -13.55),
                    vec3(x + ox, wall_h - 0.15, -13.55),
                    0.055,
                    4,
                    rail_steel,
                    false,
                );
            }
            for k in 1..=7 {
                let y = cat_top + k as f32 * 0.55;
                detail_b.cylinder_between(
                    vec3(x - 0.30, y, -13.55),
                    vec3(x + 0.30, y, -13.55),
                    0.035,
                    4,
                    rail_steel,
                    false,
                );
            }
        }

        // --------------------------------------------------------- reactor core
        // Octagonal plinth (hard cover) and reactor housing.
        detail_b.frustum(reactor, 4.55, 4.32, 0.50, 12, dark_steel, false, true);
        detail_b.frustum(
            reactor + vec3(0.0, 0.50, 0.0),
            4.30,
            4.12,
            0.16,
            12,
            plate_steel,
            false,
            true,
        );
        detail_b.frustum_smooth(
            reactor + vec3(0.0, 0.66, 0.0),
            3.28,
            3.06,
            3.84,
            12,
            Color::new(0.14, 0.13, 0.12, 1.0),
            false,
            false,
        );
        // Dark separator collars between the glowing rings.
        for y in [1.28f32, 1.78, 2.28, 2.78, 3.28, 3.78] {
            detail_b.frustum_smooth(
                vec3(reactor.x, y, reactor.z),
                3.40,
                3.40,
                0.14,
                12,
                mid_steel,
                false,
                false,
            );
        }
        // Hot reactor rings: the visual centrepiece of the arena.
        for (i, y) in [1.03f32, 1.53, 2.03, 2.53, 3.03, 3.53, 4.03]
            .iter()
            .enumerate()
        {
            let color = if i % 2 == 0 { hot_orange } else { hot_red };
            emissive_b.frustum_smooth(
                vec3(reactor.x, *y, reactor.z),
                3.36,
                3.36,
                0.10,
                12,
                color,
                true,
                false,
            );
            for (j, (sx, sz)) in [(-1.0f32, 0.0f32), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)]
                .iter()
                .enumerate()
            {
                let p = vec3(reactor.x + sx * 3.50, *y + 0.04, reactor.z + sz * 3.50);
                glows.push(Glow {
                    pos: p,
                    size: 0.55,
                    color: Color::new(1.0, 0.22, 0.03, 0.15),
                    phase: i as f32 * 1.2 + j as f32 * 0.7,
                    pulse: 0.30,
                });
            }
        }
        // Vertical coolant pipes hugging the housing.
        for i in 0..8 {
            let a = i as f32 * std::f32::consts::TAU / 8.0;
            let x = reactor.x + a.sin() * 3.58;
            let z = reactor.z + a.cos() * 3.58;
            let color = match i % 3 {
                0 => pipe_red,
                1 => pipe_amber,
                _ => coolant_teal,
            };
            pipe_b.cylinder_between(vec3(x, 0.62, z), vec3(x, 4.55, z), 0.105, 6, color, false);
            detail_b.cylinder_between(
                vec3(x, 4.50, z),
                vec3(x, 4.63, z),
                0.16,
                6,
                plate_steel,
                false,
            );
        }
        // Housing crown, glowing throat and core bulb.
        detail_b.frustum_smooth(
            reactor + vec3(0.0, 4.50, 0.0),
            3.10,
            2.48,
            0.30,
            12,
            plate_steel,
            false,
            true,
        );
        emissive_b.frustum_smooth(
            reactor + vec3(0.0, 4.45, 0.0),
            1.22,
            1.04,
            0.58,
            12,
            hot_orange,
            true,
            false,
        );
        emissive_b.sphere_smooth(
            vec3(reactor.x, 5.06, reactor.z),
            0.30,
            8,
            4,
            Color::new(1.0, 0.62, 0.20, 1.0),
            true,
        );
        for (i, (r, y)) in [(1.42f32, 4.72f32), (1.58, 4.92), (1.40, 5.10)]
            .iter()
            .enumerate()
        {
            emissive_b.frustum_smooth(
                vec3(reactor.x, *y, reactor.z),
                *r,
                *r,
                0.035,
                10,
                if i == 1 { amber } else { hot_orange },
                true,
                false,
            );
        }
        glows.push(Glow {
            pos: vec3(reactor.x, 4.95, reactor.z),
            size: 3.1,
            color: Color::new(1.0, 0.24, 0.04, 0.20),
            phase: 0.7,
            pulse: 0.22,
        });
        // Core collision: the plinth footprint is solid hard cover.
        obstacles.push(Aabb::from_center_size(
            vec3(reactor.x, 2.80, reactor.z),
            vec3(9.10, 5.60, 9.10),
        ));

        // Pipe bridges feeding the reactor from both side walls.
        for side in [-1.0f32, 1.0] {
            let x_in = side * 4.05;
            let x_out = side * 19.55;
            for (zoff, y, r, c) in [
                (-0.55f32, 4.42f32, 0.20f32, pipe_red),
                (0.00, 4.52, 0.17, pipe_green),
                (0.55, 4.36, 0.22, pipe_amber),
            ] {
                pipe_b.cylinder_between(
                    vec3(x_in, y, reactor.z + zoff),
                    vec3(x_out, y, reactor.z + zoff),
                    r,
                    8,
                    c,
                    false,
                );
                detail_b.cylinder_between(
                    vec3(x_in, y, reactor.z + zoff),
                    vec3(x_in + side * 0.28, y, reactor.z + zoff),
                    r + 0.07,
                    6,
                    dark_steel,
                    false,
                );
            }
            // Lower feed pipes entering at shoulder height.
            for (y, r, c) in [(2.92f32, 0.16f32, pipe_amber), (3.16, 0.12, coolant_teal)] {
                pipe_b.cylinder_between(
                    vec3(side * 4.15, y, reactor.z),
                    vec3(side * 19.55, y, reactor.z),
                    r,
                    8,
                    c,
                    false,
                );
            }
        }

        // ------------------------------------------------------ coolant tanks
        for (i, (x, z, color)) in [
            (-12.60f32, -9.30f32, coolant_teal),
            (12.60, -9.30, pipe_green),
            (-13.00, 5.00, pipe_green),
            (13.00, 5.00, coolant_teal),
        ]
        .iter()
        .enumerate()
        {
            detail_b.box_full(vec3(*x, 0.10, *z), vec3(2.70, 0.20, 2.70), dark_steel);
            detail_b.cylinder_between(
                vec3(*x, 0.20, *z),
                vec3(*x, 2.30, *z),
                1.15,
                10,
                mid_steel,
                false,
            );
            for y in [0.62f32, 1.46] {
                emissive_b.frustum_smooth(
                    vec3(*x, y, *z),
                    1.18,
                    1.18,
                    0.08,
                    10,
                    *color,
                    true,
                    false,
                );
            }
            detail_b.sphere_sector_smooth(
                vec3(*x, 2.30, *z),
                1.15,
                10,
                2,
                0.0,
                std::f32::consts::FRAC_PI_2,
                mid_steel,
                false,
            );
            detail_b.cylinder_between(
                vec3(*x, 3.30, *z),
                vec3(*x, 3.68, *z),
                0.22,
                6,
                dark_steel,
                false,
            );
            pipe_b.cylinder_between(
                vec3(*x, 3.66, *z),
                vec3(*x, 4.08, *z),
                0.13,
                6,
                *color,
                false,
            );
            detail_b.cylinder_between(
                vec3(*x, 4.06, *z),
                vec3(*x, 4.20, *z),
                0.18,
                6,
                plate_steel,
                false,
            );
            glows.push(Glow {
                pos: vec3(*x, 1.05, *z),
                size: 1.05,
                color: Color::new(0.20, 0.55, 0.78, 0.10),
                phase: i as f32 * 1.7,
                pulse: 0.20,
            });
            obstacles.push(Aabb::from_center_size(
                vec3(*x, 1.30, *z),
                vec3(2.50, 2.60, 2.50),
            ));
        }

        // ------------------------------------------------------- pipe columns
        for side in [-1.0f32, 1.0] {
            let x = side * 8.20;
            let z = -6.80;
            detail_b.cylinder_between(
                vec3(x, 0.0, z),
                vec3(x, ceiling, z),
                0.56,
                8,
                mid_steel,
                false,
            );
            for (y, r) in [(0.55f32, 0.66f32), (2.55, 0.62), (4.65, 0.66)] {
                detail_b.cylinder_between(
                    vec3(x, y, z),
                    vec3(x, y + 0.18, z),
                    r,
                    8,
                    dark_steel,
                    false,
                );
            }
            emissive_b.frustum_smooth(
                vec3(x, 2.78, z),
                0.60,
                0.60,
                0.10,
                8,
                hot_orange,
                true,
                false,
            );
            pipe_b.cylinder_between(
                vec3(x + side * 0.62, 0.0, z + 0.20),
                vec3(x + side * 0.62, 3.90, z + 0.20),
                0.14,
                6,
                if side < 0.0 { pipe_red } else { pipe_green },
                false,
            );
            obstacles.push(Aabb::from_center_size(
                vec3(x, 1.40, z),
                vec3(1.30, 2.80, 1.30),
            ));
        }

        // --------------------------------------------------------- cargo crates
        for (i, (x, z, w, h, d)) in [
            (-10.60f32, 7.60f32, 2.30f32, 1.40f32, 1.90f32),
            (10.90, 8.20, 1.90, 1.25, 1.70),
            (-14.50, 0.50, 2.10, 1.50, 1.80),
            (14.20, -0.80, 2.40, 1.35, 1.90),
        ]
        .into_iter()
        .enumerate()
        {
            crates.push(CrateInstance {
                model: i as u8 % 3,
                pos: vec3(x, 0.0, z),
                size: vec3(w, h, d),
            });
            obstacles.push(Aabb {
                min: vec3(x - w * 0.5, 0.0, z - d * 0.5),
                max: vec3(x + w * 0.5, h, z + d * 0.5),
            });
        }

        // ------------------------------------------------ entry door and signs
        detail_b.box_full(
            vec3(0.0, 1.32, half_z - 0.16),
            vec3(6.80, 2.64, 0.22),
            dark_steel,
        );
        for x in [-3.45f32, 3.45] {
            detail_b.box_full(
                vec3(x, 1.32, half_z - 0.26),
                vec3(0.22, 2.70, 0.36),
                mid_steel,
            );
        }
        detail_b.box_full(
            vec3(0.0, 2.66, half_z - 0.24),
            vec3(7.20, 0.16, 0.36),
            mid_steel,
        );
        detail_b.box_full(
            vec3(0.0, 1.32, half_z - 0.28),
            vec3(0.08, 2.58, 0.05),
            Color::new(0.03, 0.03, 0.04, 1.0),
        );
        for x in [-2.40f32, 2.40] {
            emissive_b.box_full(
                vec3(x, 2.33, half_z - 0.32),
                vec3(0.30, 0.06, 0.03),
                hot_red,
            );
        }
        hazard_b.quad(
            [
                vec3(3.15, 0.20, half_z - 0.36),
                vec3(-3.15, 0.20, half_z - 0.36),
                vec3(-3.15, 0.66, half_z - 0.36),
                vec3(3.15, 0.66, half_z - 0.36),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        // Engine Room sign above the blast door.
        let sign_w = 8.60;
        let sign_h = 2.15;
        let sign_y = 4.18;
        sign_b.quad(
            [
                vec3(sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y - sign_h * 0.5, half_z - 0.14),
                vec3(-sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
                vec3(sign_w * 0.5, sign_y + sign_h * 0.5, half_z - 0.14),
            ],
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        for y in [sign_y - sign_h * 0.5 - 0.06, sign_y + sign_h * 0.5 + 0.06] {
            detail_b.box_full(
                vec3(0.0, y, half_z - 0.10),
                vec3(sign_w + 0.22, 0.10, 0.12),
                mid_steel,
            );
        }
        // Reactor warnings flanking the entry.
        for cx in [-12.0f32, 12.0] {
            let w = 4.40;
            let h = 2.10;
            let cy = 2.55;
            warning_b.quad(
                [
                    vec3(cx + w * 0.5, cy - h * 0.5, half_z - 0.14),
                    vec3(cx - w * 0.5, cy - h * 0.5, half_z - 0.14),
                    vec3(cx - w * 0.5, cy + h * 0.5, half_z - 0.14),
                    vec3(cx + w * 0.5, cy + h * 0.5, half_z - 0.14),
                ],
                [
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                    vec2(0.0, 0.0),
                ],
                pal::WHITE,
                false,
            );
            for y in [cy - h * 0.5 - 0.05, cy + h * 0.5 + 0.05] {
                detail_b.box_full(
                    vec3(cx, y, half_z - 0.10),
                    vec3(w + 0.20, 0.10, 0.12),
                    mid_steel,
                );
            }
        }
        // Reactor warnings on the back wall either side of the core.
        for cx in [-13.2f32, 13.2] {
            let w = 5.00;
            let h = 2.20;
            let cy = 3.05;
            warning_b.quad(
                [
                    vec3(cx - w * 0.5, cy - h * 0.5, -half_z + 0.14),
                    vec3(cx + w * 0.5, cy - h * 0.5, -half_z + 0.14),
                    vec3(cx + w * 0.5, cy + h * 0.5, -half_z + 0.14),
                    vec3(cx - w * 0.5, cy + h * 0.5, -half_z + 0.14),
                ],
                [
                    vec2(0.0, 1.0),
                    vec2(1.0, 1.0),
                    vec2(1.0, 0.0),
                    vec2(0.0, 0.0),
                ],
                pal::WHITE,
                false,
            );
            for y in [cy - h * 0.5 - 0.05, cy + h * 0.5 + 0.05] {
                detail_b.box_full(
                    vec3(cx, y, -half_z + 0.10),
                    vec3(w + 0.20, 0.10, 0.12),
                    mid_steel,
                );
            }
        }
        // Side-wall reactor placards, above the gallery rail.
        for side in [-1.0f32, 1.0] {
            let x = side * (half_x - 0.16);
            let cz = 5.40;
            let w = 4.20;
            let h = 1.80;
            let cy = 3.60;
            if side > 0.0 {
                warning_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            } else {
                warning_b.quad(
                    [
                        vec3(x, cy - h * 0.5, cz + w * 0.5),
                        vec3(x, cy - h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz - w * 0.5),
                        vec3(x, cy + h * 0.5, cz + w * 0.5),
                    ],
                    [
                        vec2(0.0, 1.0),
                        vec2(1.0, 1.0),
                        vec2(1.0, 0.0),
                        vec2(0.0, 0.0),
                    ],
                    pal::WHITE,
                    false,
                );
            }
            for y in [cy - h * 0.5 - 0.05, cy + h * 0.5 + 0.05] {
                detail_b.box_full(
                    vec3(side * (half_x - 0.20), y, cz),
                    vec3(0.10, 0.10, w + 0.20),
                    mid_steel,
                );
            }
        }

        // --------------------------------------------------------- emergency
        // Red ceiling beacons in the four corners.
        for (i, (sx, sz)) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)]
            .iter()
            .enumerate()
        {
            let p = vec3(sx * (half_x - 2.2), 5.06, sz * (half_z - 2.2));
            detail_b.box_full(p + vec3(0.0, 0.10, 0.0), vec3(0.36, 0.20, 0.36), dark_steel);
            emissive_b.sphere(p, 0.16, 6, 4, hot_red, true);
            glows.push(Glow {
                pos: p,
                size: 0.95,
                color: Color::new(1.0, 0.16, 0.03, 0.22),
                phase: i as f32 * 1.9,
                pulse: 0.48,
            });
        }
        // Amber rotating beacons on the reactor crown.
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::TAU / 4.0 + 0.4;
            let p = reactor + vec3(a.sin() * 2.95, 4.72, a.cos() * 2.95);
            emissive_b.sphere(p, 0.13, 6, 4, amber, true);
            glows.push(Glow {
                pos: p,
                size: 0.70,
                color: Color::new(1.0, 0.34, 0.04, 0.22),
                phase: i as f32 * 1.5,
                pulse: 0.55,
            });
        }
        // Red emergency strip along the back wall above the gallery.
        emissive_b.box_full(
            vec3(0.0, 2.72, -half_z + 0.055),
            vec3(half_x * 2.0 - 1.0, 0.055, 0.03),
            hot_red,
        );
        for k in 0..=8 {
            glows.push(Glow {
                pos: vec3(-17.0 + k as f32 * 4.25, 2.72, -half_z + 0.12),
                size: 0.34,
                color: Color::new(1.0, 0.12, 0.03, 0.18),
                phase: k as f32 * 1.4,
                pulse: 0.30,
            });
        }

        // ------------------------------------------------------------- vents
        for (i, p) in [
            vec3(-6.80, 0.02, 6.20),
            vec3(6.80, 0.02, 6.20),
            vec3(0.0, 0.02, -9.50),
        ]
        .iter()
        .enumerate()
        {
            detail_b.box_full(
                *p,
                vec3(1.20, 0.025, 1.20),
                Color::new(0.04, 0.05, 0.06, 1.0),
            );
            for k in 0..4 {
                detail_b.box_full(
                    *p + vec3(-0.42 + k as f32 * 0.28, 0.02, 0.0),
                    vec3(0.08, 0.022, 1.05),
                    Color::new(0.18, 0.19, 0.20, 1.0),
                );
            }
            // Hot glow spilling out of the vent.
            emissive_b.box_full(
                *p + vec3(0.0, 0.018, 0.0),
                vec3(0.88, 0.010, 0.88),
                Color::new(0.30, 0.10, 0.04, 1.0),
            );
            glows.push(Glow {
                pos: *p + vec3(0.0, 0.10, 0.0),
                size: 0.80,
                color: Color::new(1.0, 0.32, 0.05, 0.10),
                phase: i as f32 * 1.9,
                pulse: 0.20,
            });
            vents.push(*p);
        }

        // ------------------------------- forward tool bay and service conduit
        // Right-hand bay behind the forward deck, with a 2 m doorway. The
        // (16, 9.4) marker lies in the doorway gap, clear of the partition.
        let bay_wall = Color::new(0.15, 0.15, 0.15, 1.0);
        let bay_h = 3.30;
        let bay_x0 = 13.00f32;
        let bay_x1 = 17.40f32;
        let bay_z = 11.70f32;
        let bay_door0 = 14.20f32;
        let bay_door1 = 16.20f32;
        for x in [bay_x0, bay_x1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(x, bay_h * 0.5, (bay_z + half_z) * 0.5),
                vec3(0.26, bay_h, half_z - bay_z),
                bay_wall,
            );
        }
        for (x0, x1) in [(bay_x0, bay_door0), (bay_door1, bay_x1)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, bay_h * 0.5, bay_z),
                vec3(x1 - x0, bay_h, 0.26),
                bay_wall,
            );
        }
        detail_b.box_full(
            vec3((bay_door0 + bay_door1) * 0.5, 2.92, bay_z),
            vec3(bay_door1 - bay_door0, 0.60, 0.30),
            plate_steel,
        );
        for x in [bay_door0, bay_door1] {
            detail_b.box_full(
                vec3(x, 1.36, bay_z - 0.15),
                vec3(0.12, 2.72, 0.12),
                rail_steel,
            );
            emissive_b.box_full(vec3(x, 2.20, bay_z - 0.22), vec3(0.045, 0.28, 0.03), amber);
        }
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(15.20, 0.0, 13.42),
            std::f32::consts::PI,
            1.80,
            0.55,
            Color::new(0.72, 0.34, 0.08, 1.0),
            amber,
            plate_steel,
            dark_steel,
            1.0,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(13.32, 0.0, 12.68),
            std::f32::consts::FRAC_PI_2,
            1.00,
            0.46,
            1.85,
            plate_steel,
            dark_steel,
        );
        add_locker(
            &mut detail_b,
            &mut obstacles,
            vec3(17.08, 0.0, 12.68),
            -std::f32::consts::FRAC_PI_2,
            1.00,
            0.46,
            1.85,
            plate_steel,
            dark_steel,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(13.76, 0.0, 13.58),
            0.28,
            0.94,
            Color::new(0.28, 0.26, 0.20, 1.0),
            amber,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(13.55, 0.0, half_z - 0.16),
            std::f32::consts::PI,
            Color::new(0.54, 0.07, 0.04, 1.0),
            amber,
        );
        add_wall_vent(
            &mut detail_b,
            vec3(16.95, 2.95, half_z - 0.10),
            std::f32::consts::PI,
            1.05,
            0.68,
            plate_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(17.26, 1.90, (bay_z + half_z) * 0.5),
            -std::f32::consts::FRAC_PI_2,
            0.42,
            0.58,
            0.15,
            plate_steel,
            dark_steel,
            hot_orange,
        );
        emissive_b.box_full(
            vec3(15.20, 3.14, 12.86),
            vec3(1.30, 0.045, 0.32),
            Color::new(0.96, 0.48, 0.12, 1.0),
        );
        glows.push(Glow {
            pos: vec3(15.20, 3.04, 12.86),
            size: 0.68,
            color: Color::new(1.0, 0.38, 0.05, 0.10),
            phase: 0.6,
            pulse: 0.16,
        });
        add_decal(
            &mut decal_b,
            vec3((bay_door0 + bay_door1) * 0.5, 2.92, bay_z - 0.165),
            std::f32::consts::PI,
            1.45,
            0.58,
            3,
        );

        // Port-side service conduit: enclosed 2.7 m-wide passage with two
        // 1.5 m doorways, well clear of the player spawn and reaction core.
        let run_x0 = -17.40f32;
        let run_x1 = -12.60f32;
        let run_z = 11.20f32;
        let run_h = 3.30;
        for x in [run_x0, run_x1] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3(x, run_h * 0.5, (run_z + half_z) * 0.5),
                vec3(0.26, run_h, half_z - run_z),
                bay_wall,
            );
        }
        for (x0, x1) in [(-17.40f32, -16.30f32), (-14.80, -14.10)] {
            solid_box(
                &mut detail_b,
                &mut obstacles,
                vec3((x0 + x1) * 0.5, run_h * 0.5, run_z),
                vec3(x1 - x0, run_h, 0.26),
                bay_wall,
            );
        }
        for x in [-17.05f32, -16.55, -14.45, -13.70] {
            detail_b.box_full(
                vec3(x, run_h * 0.44, run_z - 0.16),
                vec3(0.16, run_h * 0.76, 0.10),
                plate_steel,
            );
        }
        add_wall_vent(
            &mut detail_b,
            vec3(-14.40, 2.85, half_z - 0.10),
            std::f32::consts::PI,
            1.25,
            0.76,
            plate_steel,
            dark_steel,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(run_x1 - 0.18, 1.88, 12.70),
            -std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.15,
            plate_steel,
            dark_steel,
            amber,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-16.35, 1.82, half_z - 0.15),
            std::f32::consts::PI,
            0.40,
            0.54,
            0.15,
            plate_steel,
            dark_steel,
            hot_orange,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-17.05, 4.45, 12.10),
            vec3(-13.00, 4.45, 12.10),
            0.16,
            0.034,
            dark_steel,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(-16.85, 0.0, 12.85),
            0.30,
            0.96,
            Color::new(0.26, 0.24, 0.20, 1.0),
            amber,
        );
        add_tool_cart(
            &mut detail_b,
            &mut obstacles,
            vec3(-13.45, 0.0, 12.88),
            0.0,
            Color::new(0.30, 0.29, 0.26, 1.0),
            dark_steel,
            hot_orange,
        );
        emissive_b.box_full(vec3(-15.00, 0.026, 12.35), vec3(4.10, 0.014, 0.05), amber);
        panel_quad(
            &mut warning_b,
            vec3(-16.85, 2.10, run_z - 0.145),
            std::f32::consts::PI,
            0.95,
            0.52,
            [
                vec2(0.0, 1.0),
                vec2(1.0, 1.0),
                vec2(1.0, 0.0),
                vec2(0.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        add_decal(
            &mut decal_b,
            vec3(run_x0 + 0.145, 1.58, 12.30),
            std::f32::consts::FRAC_PI_2,
            1.15,
            0.38,
            10,
        );
        add_decal(
            &mut decal_b,
            vec3(-15.10, 1.60, half_z - 0.145),
            std::f32::consts::PI,
            1.25,
            0.40,
            15,
        );

        // Extra consoles: one near the port coolant tank and one covering the
        // starboard reactor approach.
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(-6.60, 0.0, 6.80),
            0.0,
            1.80,
            0.60,
            Color::new(0.62, 0.30, 0.08, 1.0),
            amber,
            plate_steel,
            dark_steel,
            1.5,
        );
        add_console(
            &mut detail_b,
            &mut emissive_b,
            &mut obstacles,
            &mut glows,
            vec3(6.80, 0.0, 4.20),
            -std::f32::consts::FRAC_PI_2,
            1.80,
            0.60,
            Color::new(0.12, 0.72, 0.82, 1.0),
            Color::new(0.30, 0.92, 0.96, 1.0),
            plate_steel,
            dark_steel,
            2.9,
        );
        // Reactor-control beacon: a physical holo ring above the console and a
        // dedicated glow so the return point reads across the hall.
        let control_cyan = Color::new(0.24, 0.88, 0.94, 1.0);
        detail_b.cylinder_between(
            vec3(6.80, 1.58, 4.20),
            vec3(6.80, 2.58, 4.20),
            0.035,
            8,
            dark_steel,
            false,
        );
        for k in 0..8 {
            let a = k as f32 / 8.0 * std::f32::consts::TAU;
            emissive_b.box_full(
                vec3(6.80 + a.cos() * 0.30, 2.58, 4.20 + a.sin() * 0.30),
                vec3(0.10, 0.06, 0.10),
                control_cyan,
            );
        }
        emissive_b.box_full(vec3(6.80, 2.58, 4.20), vec3(0.14, 0.10, 0.14), control_cyan);
        glows.push(Glow {
            pos: vec3(6.80, 2.58, 4.20),
            size: 0.95,
            color: Color::new(0.24, 0.88, 0.94, 0.28),
            phase: 3.7,
            pulse: 0.55,
        });
        add_decal(
            &mut decal_b,
            vec3(19.94, 2.90, 2.00),
            -std::f32::consts::FRAC_PI_2,
            0.86,
            0.52,
            12,
        );
        add_cable_spool(
            &mut detail_b,
            &mut obstacles,
            vec3(10.60, 0.0, 10.80),
            0.0,
            plate_steel,
            Color::new(0.22, 0.16, 0.10, 1.0),
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(-11.80, 0.0, 10.10),
            0.32,
            1.02,
            Color::new(0.22, 0.32, 0.24, 1.0),
            coolant_teal,
        );
        add_barrel(
            &mut detail_b,
            &mut obstacles,
            vec3(-11.05, 0.0, 10.80),
            0.28,
            0.92,
            Color::new(0.34, 0.24, 0.16, 1.0),
            amber,
        );
        add_extinguisher(
            &mut detail_b,
            vec3(-19.88, 0.0, 7.60),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.54, 0.07, 0.04, 1.0),
            hot_orange,
        );
        add_junction_box(
            &mut detail_b,
            &mut emissive_b,
            vec3(-19.90, 2.10, -1.20),
            std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.15,
            plate_steel,
            dark_steel,
            hot_orange,
        );
        add_cable_run(
            &mut detail_b,
            vec3(-17.20, 5.00, -2.20),
            vec3(-4.60, 5.00, -2.20),
            0.20,
            0.036,
            pipe_amber,
        );

        // ------------------------------------------------------- mesh assembly
        let mut meshes = Vec::new();
        meshes.push(floor_b.static_mesh(Some(textures.engine_floor.clone())));
        meshes.push(wall_b.static_mesh(Some(textures.wall.clone())));
        meshes.push(ceiling_b.static_mesh(Some(textures.ceiling.clone())));
        meshes.push(catwalk_b.static_mesh(Some(textures.engine_floor.clone())));
        meshes.push(sign_b.static_mesh(Some(textures.engine_sign.clone())));
        meshes.push(warning_b.static_mesh(Some(textures.reactor_warning.clone())));
        meshes.push(hazard_b.static_mesh(Some(textures.hazard.clone())));
        meshes.push(crate_b.static_mesh(Some(textures.crate_tex.clone())));
        meshes.push(pipe_b.static_mesh(Some(textures.engine_pipe.clone())));
        meshes.push(decal_b.static_mesh(Some(textures.decals.clone())));
        meshes.push(detail_b.static_mesh(None));
        meshes.push(emissive_b.static_mesh(None));

        Self {
            half_x,
            half_z,
            wall_h,
            obstacles,
            meshes,
            glows,
            vents,
            crates,
            player_spawn,
            nav_console: Some(vec3(6.80, 1.30, 4.20)),
            enemy_spawn_markers,
            channel: None,
            deck_style: DeckStyle::Original,
        }
    }

    /// Build Channel 01's "Diesel Decks": seven named Red Dwarf spaces
    /// connected by short halls and doorways inside one enclosed deck.
    ///
    /// This is deliberately separate from the four single-room generators so
    /// existing modes keep their exact geometry and spawn behaviour.
    pub fn generate_diesel_decks(textures: &Textures, rng: &mut Rng) -> Self {
        Self::generate_diesel_decks_with_style(textures, rng, DeckStyle::Original)
    }

    /// Build the same seven-room deck with a non-default visual art direction.
    /// Collision, doors, objectives and enemy anchors are identical.
    pub fn generate_diesel_decks_with_style(
        textures: &Textures,
        rng: &mut Rng,
        style: DeckStyle,
    ) -> Self {
        DieselDeckBuild::build_styled(rng, style).finish(textures, style)
    }

    /// Background clear colour for the current deck style.
    pub fn sky_color(&self) -> Color {
        match self.deck_style {
            DeckStyle::Original => Color::new(0.006, 0.008, 0.012, 1.0),
            DeckStyle::Doom => Color::new(0.014, 0.009, 0.006, 1.0),
            DeckStyle::Portal => Color::new(0.016, 0.023, 0.027, 1.0),
        }
    }

    pub fn draw(&self) {
        for mesh in &self.meshes {
            if mesh.vertices.is_empty() {
                continue;
            }
            draw_mesh(mesh);
        }
    }

    pub fn glow_billboards(&self, time: f32) -> Vec<Billboard> {
        self.glows
            .iter()
            .map(|g| {
                let pulse = (0.72 + g.pulse * (time * 1.6 + g.phase).sin()).clamp(0.0, 1.0);
                let c = g.color;
                Billboard {
                    pos: g.pos,
                    size: g.size,
                    color: Color::new(c.r, c.g, c.b, c.a * pulse),
                }
            })
            .collect()
    }

    pub fn clamp_inside(&self, p: &mut Vec3, radius: f32) {
        p.x =
            p.x.clamp(-self.half_x + 0.45 + radius, self.half_x - 0.45 - radius);
        p.z =
            p.z.clamp(-self.half_z + 0.45 + radius, self.half_z - 0.45 - radius);
    }

    pub fn collide(&self, p: &mut Vec3, radius: f32) {
        self.clamp_inside(p, radius);
        for _ in 0..3 {
            for aabb in &self.obstacles {
                let cx = p.x.clamp(aabb.min.x, aabb.max.x);
                let cz = p.z.clamp(aabb.min.z, aabb.max.z);
                let dx = p.x - cx;
                let dz = p.z - cz;
                let d2 = dx * dx + dz * dz;
                if d2 < radius * radius {
                    if d2 > 1e-6 {
                        let d = d2.sqrt();
                        let push = radius - d;
                        p.x += dx / d * push;
                        p.z += dz / d * push;
                    } else {
                        // centre is inside the box: eject along the nearest face
                        let left = (p.x - aabb.min.x).abs();
                        let right = (aabb.max.x - p.x).abs();
                        let back = (p.z - aabb.min.z).abs();
                        let front = (aabb.max.z - p.z).abs();
                        let m = left.min(right).min(back).min(front);
                        if m == left {
                            p.x = aabb.min.x - radius;
                        } else if m == right {
                            p.x = aabb.max.x + radius;
                        } else if m == back {
                            p.z = aabb.min.z - radius;
                        } else {
                            p.z = aabb.max.z + radius;
                        }
                    }
                }
            }
            self.clamp_inside(p, radius);
        }
    }

    pub fn point_blocked(&self, p: Vec3, radius: f32) -> bool {
        if p.x.abs() > self.half_x - 0.5 || p.z.abs() > self.half_z - 0.5 {
            return true;
        }
        self.obstacles
            .iter()
            .any(|a| a.circle_overlap_xz(p, radius))
    }

    pub fn raycast(&self, origin: Vec3, dir: Vec3, max_t: f32) -> f32 {
        let mut best = max_t.max(0.0);
        let dir = if dir.length_squared() > 1e-8 {
            dir.normalize()
        } else {
            return best;
        };
        // room planes
        let mut plane = |t: f32, x: f32, y: f32, z: f32| {
            if t > 0.0
                && t < best
                && x >= -self.half_x - 0.01
                && x <= self.half_x + 0.01
                && z >= -self.half_z - 0.01
                && z <= self.half_z + 0.01
                && y >= -0.01
                && y <= self.wall_h + 0.01
            {
                best = t;
            }
        };
        if dir.x.abs() > 1e-6 {
            for px in [-self.half_x, self.half_x] {
                let t = (px - origin.x) / dir.x;
                let hit = origin + dir * t;
                plane(t, hit.x, hit.y, hit.z);
            }
        }
        if dir.z.abs() > 1e-6 {
            for pz in [-self.half_z, self.half_z] {
                let t = (pz - origin.z) / dir.z;
                let hit = origin + dir * t;
                plane(t, hit.x, hit.y, hit.z);
            }
        }
        if dir.y.abs() > 1e-6 {
            for py in [0.0, self.wall_h] {
                let t = (py - origin.y) / dir.y;
                let hit = origin + dir * t;
                plane(t, hit.x, hit.y, hit.z);
            }
        }
        // obstacles
        for a in &self.obstacles {
            if let Some(t) = ray_aabb(origin, dir, a) {
                if t < best {
                    best = t;
                }
            }
        }
        best
    }

    pub fn line_of_sight(&self, a: Vec3, b: Vec3) -> bool {
        let d = b - a;
        let dist = d.length();
        if dist < 0.001 {
            return true;
        }
        let dir = d / dist;
        let hit = self.raycast(a, dir, dist);
        hit >= dist - 0.25
    }

    pub fn spawn_position(&self, rng: &mut Rng, player_pos: Vec3) -> Vec3 {
        // Arenas with authored entry points use those first. The cargo bay has
        // no markers, so its established edge-spawning path is unchanged.
        if !self.enemy_spawn_markers.is_empty() {
            let candidates: Vec<Vec3> = self
                .enemy_spawn_markers
                .iter()
                .copied()
                .filter(|p| !self.point_blocked(*p, 1.0) && (*p - player_pos).length() >= 8.5)
                .collect();
            if !candidates.is_empty() {
                return candidates[rng.usize(candidates.len())];
            }
        }
        for _ in 0..80 {
            let edge = rng.usize(4);
            let p = match edge {
                0 => vec3(
                    rng.range(-self.half_x + 2.0, self.half_x - 2.0),
                    0.0,
                    -self.half_z + 1.2,
                ),
                1 => vec3(
                    rng.range(-self.half_x + 2.0, self.half_x - 2.0),
                    0.0,
                    self.half_z - 1.2,
                ),
                2 => vec3(
                    -self.half_x + 1.2,
                    0.0,
                    rng.range(-self.half_z + 2.0, self.half_z - 2.0),
                ),
                _ => vec3(
                    self.half_x - 1.2,
                    0.0,
                    rng.range(-self.half_z + 2.0, self.half_z - 2.0),
                ),
            };
            if self.point_blocked(p, 1.0) {
                continue;
            }
            if (p - player_pos).length() < 8.5 {
                continue;
            }
            return p;
        }
        vec3(0.0, 0.0, -self.half_z + 2.0)
    }
}

/// Diesel Decks outer bounds and ceiling height.
const DIESEL_HALF_X: f32 = 30.0;
const DIESEL_HALF_Z: f32 = 22.0;
const DIESEL_WALL_H: f32 = 4.8;
const DIESEL_CEILING: f32 = 4.65;
const DIESEL_DOOR_H: f32 = 2.9;

/// Canonical seven-section layout for Channel 01. Kept GPU-free so tests and
/// gameplay code can inspect it without constructing textures.
fn diesel_deck_channel_layout() -> ChannelLayout {
    ChannelLayout {
        sections: vec![
            SectionInfo {
                name: "Cargo Bay",
                center: vec3(0.0, 0.0, 18.0),
                half: vec2(8.0, 4.0),
            },
            SectionInfo {
                name: "Bunk Room",
                center: vec3(-18.0, 0.0, 12.0),
                half: vec2(10.0, 8.0),
            },
            SectionInfo {
                name: "Observation Lounge",
                center: vec3(0.0, 0.0, 8.0),
                half: vec2(8.0, 4.0),
            },
            SectionInfo {
                name: "Laundry / Service Corridor",
                center: vec3(18.0, 0.0, 8.0),
                half: vec2(10.0, 6.0),
            },
            SectionInfo {
                name: "Galley / Curry Kitchen",
                center: vec3(-18.0, 0.0, -2.0),
                half: vec2(10.0, 6.0),
            },
            SectionInfo {
                name: "Drive Room / Holly Hub",
                center: vec3(0.0, 0.0, -6.0),
                half: vec2(8.0, 6.0),
            },
            SectionInfo {
                name: "Engine Room / Reality Door",
                center: vec3(0.0, 0.0, -16.0),
                half: vec2(13.0, 4.0),
            },
        ],
        fuses: [
            vec3(-18.0, 0.0, 12.0),
            vec3(18.0, 0.0, 8.0),
            vec3(-18.0, 0.0, -2.0),
        ],
        console: vec3(0.0, 0.0, -6.0),
        exit: vec3(0.0, 0.0, -20.0),
    }
}

struct DieselDeckBuild {
    base_floor: MeshBuilder,
    base_wall: MeshBuilder,
    base_ceiling: MeshBuilder,
    cargo_floor: MeshBuilder,
    bunk_floor: MeshBuilder,
    bunk_wall: MeshBuilder,
    obs_floor: MeshBuilder,
    obs_starfield: MeshBuilder,
    laundry_floor: MeshBuilder,
    laundry_wall: MeshBuilder,
    galley_floor: MeshBuilder,
    galley_wall: MeshBuilder,
    drive_floor: MeshBuilder,
    engine_floor: MeshBuilder,
    hazard: MeshBuilder,
    signs: MeshBuilder,
    decals: MeshBuilder,
    reality: MeshBuilder,
    pipe_b: MeshBuilder,
    detail_a: MeshBuilder,
    detail_b: MeshBuilder,
    emissive: MeshBuilder,
    obstacles: Vec<Aabb>,
    glows: Vec<Glow>,
    vents: Vec<Vec3>,
    crates: Vec<CrateInstance>,
    enemy_spawn_markers: Vec<Vec3>,
}

fn tint_mesh(mesh: &mut Mesh, tint: Color) {
    for v in &mut mesh.vertices {
        let c = col8(v.color);
        v.color = c8(Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a));
    }
}

/// Replace room textures by surface role. Mesh order is the order they are
/// pushed in [`DieselDeckBuild::finish`]: floors 0/3/4/6/8/10/12/13, walls
/// 1/5/9/11, ceiling 2, hazard 14, signs 15, decals 16.
fn apply_style_to_meshes(meshes: &mut [Mesh], style: DeckStyle, textures: &Textures) {
    if style == DeckStyle::Original {
        return;
    }
    for (i, mesh) in meshes.iter_mut().enumerate() {
        mesh.texture = match style {
            DeckStyle::Doom => match i {
                0 | 3 | 4 | 6 | 8 | 10 | 12 | 13 => Some(textures.doom_floor.clone()),
                1 | 5 | 9 | 11 => Some(textures.doom_wall.clone()),
                2 => Some(textures.doom_ceiling.clone()),
                14 => Some(textures.doom_hazard.clone()),
                _ => mesh.texture.clone(),
            },
            DeckStyle::Portal => match i {
                0 | 3 | 4 | 6 | 8 | 10 | 12 | 13 => Some(textures.portal_floor.clone()),
                1 | 5 | 9 | 11 => Some(textures.portal_wall.clone()),
                2 => Some(textures.portal_ceiling.clone()),
                14 => Some(textures.portal_hazard.clone()),
                _ => mesh.texture.clone(),
            },
            DeckStyle::Original => mesh.texture.clone(),
        };
    }
    match style {
        DeckStyle::Doom => {
            if let Some(m) = meshes.get_mut(15) {
                tint_mesh(m, Color::new(0.94, 0.84, 0.70, 1.0));
            }
            if let Some(m) = meshes.get_mut(19) {
                tint_mesh(m, Color::new(0.92, 0.82, 0.70, 1.0));
            }
            if let Some(m) = meshes.get_mut(20) {
                tint_mesh(m, Color::new(0.86, 0.76, 0.64, 1.0));
            }
        }
        DeckStyle::Portal => {
            // Portal's test chambers are pristine: drop the oil/grime decals.
            if let Some(m) = meshes.get_mut(16) {
                m.vertices.clear();
                m.indices.clear();
            }
            if let Some(m) = meshes.get_mut(19) {
                tint_mesh(m, Color::new(0.96, 0.99, 1.0, 1.0));
            }
            if let Some(m) = meshes.get_mut(20) {
                tint_mesh(m, Color::new(0.92, 0.97, 1.0, 1.0));
            }
        }
        DeckStyle::Original => {}
    }
}

impl DieselDeckBuild {
    #[cfg(test)]
    fn build(rng: &mut Rng) -> Self {
        Self::build_styled(rng, DeckStyle::Original)
    }

    fn build_styled(rng: &mut Rng, style: DeckStyle) -> Self {
        let mut d = Self {
            base_floor: MeshBuilder::new(),
            base_wall: MeshBuilder::new(),
            base_ceiling: MeshBuilder::new(),
            cargo_floor: MeshBuilder::new(),
            bunk_floor: MeshBuilder::new(),
            bunk_wall: MeshBuilder::new(),
            obs_floor: MeshBuilder::new(),
            obs_starfield: MeshBuilder::new(),
            laundry_floor: MeshBuilder::new(),
            laundry_wall: MeshBuilder::new(),
            galley_floor: MeshBuilder::new(),
            galley_wall: MeshBuilder::new(),
            drive_floor: MeshBuilder::new(),
            engine_floor: MeshBuilder::new(),
            hazard: MeshBuilder::new(),
            signs: MeshBuilder::new(),
            decals: MeshBuilder::new(),
            reality: MeshBuilder::new(),
            pipe_b: MeshBuilder::new(),
            detail_a: MeshBuilder::new(),
            detail_b: MeshBuilder::new(),
            emissive: MeshBuilder::new(),
            obstacles: Vec::new(),
            glows: Vec::new(),
            vents: Vec::new(),
            crates: Vec::new(),
            enemy_spawn_markers: vec![
                vec3(-3.8, 0.0, 15.2),
                vec3(3.8, 0.0, 20.8),
                vec3(-23.0, 0.0, 7.5),
                vec3(-12.0, 0.0, 17.0),
                vec3(6.8, 0.0, 10.6),
                vec3(-6.8, 0.0, 7.0),
                vec3(23.5, 0.0, 11.5),
                vec3(12.5, 0.0, 3.5),
                vec3(-24.0, 0.0, 1.5),
                vec3(-11.5, 0.0, -6.5),
                vec3(-5.5, 0.0, -10.5),
                vec3(5.5, 0.0, -2.5),
                vec3(-6.9, 0.0, -13.1),
                vec3(6.0, 0.0, -13.3),
                vec3(-7.5, 0.0, -17.5),
                vec3(8.0, 0.0, -19.0),
            ],
        };
        d.assemble(rng);
        d.apply_style(style);
        d
    }

    /// Add style-specific, non-blocking dressing. Nothing here touches the
    /// obstacle list, so the doorway and patrol tests remain valid.
    fn apply_style(&mut self, style: DeckStyle) {
        match style {
            DeckStyle::Original => {}
            DeckStyle::Doom => self.apply_doom(),
            DeckStyle::Portal => self.apply_portal(),
        }
    }

    fn apply_doom(&mut self) {
        let layout = diesel_deck_channel_layout();
        let rust = Color::new(0.40, 0.33, 0.25, 1.0);
        let soot = Color::new(0.10, 0.09, 0.08, 1.0);
        let nukage = Color::new(0.10, 0.52, 0.09, 1.0);
        let danger = Color::new(0.82, 0.12, 0.07, 1.0);

        for section in &layout.sections {
            let cx = section.center.x;
            let cz = section.center.z;
            let hx = section.half.x;
            let hz = section.half.y;

            // Heavy ceiling beams.
            for k in -1..=1 {
                let z = cz + k as f32 * hz * 0.52;
                self.detail_a.box_full(
                    vec3(cx, DIESEL_CEILING - 0.16, z),
                    vec3(hx * 2.0 - 1.0, 0.26, 0.22),
                    rust,
                );
            }

            // Corner ribs and hazard boots.
            for sx in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    let x = cx + sx * (hx - 0.34);
                    let z = cz + sz * (hz - 0.34);
                    self.detail_b
                        .box_full(vec3(x, 2.15, z), vec3(0.30, 4.30, 0.30), soot);
                    self.hazard
                        .box_full(vec3(x, 0.45, z), vec3(0.34, 0.90, 0.34), pal::WHITE);
                }
            }

            // Nukage pools in opposite corners: visual only, 4 cm deep.
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
                let x = cx + sx * (hx - 1.65);
                let z = cz + sz * (hz - 1.25);
                self.emissive
                    .box_full(vec3(x, 0.025, z), vec3(2.10, 0.05, 1.45), nukage);
                self.glows.push(Glow {
                    pos: vec3(x, 0.55, z),
                    size: 2.7,
                    color: Color::new(0.30, 0.88, 0.22, 1.0),
                    phase: x + z,
                    pulse: 0.35,
                });
            }

            // One red rotating-beacon glow per room.
            self.emissive.box_full(
                vec3(cx, DIESEL_CEILING - 0.42, cz),
                vec3(0.70, 0.14, 0.22),
                danger,
            );
            self.glows.push(Glow {
                pos: vec3(cx, DIESEL_CEILING - 0.55, cz),
                size: 1.9,
                color: Color::new(0.95, 0.18, 0.08, 1.0),
                phase: cx * 0.5 + cz,
                pulse: 0.75,
            });

            // Riveted ribs above door height along the long walls.
            let ribs = ((hz * 2.0 / 3.0).floor() as i32).max(2);
            for i in 0..=ribs {
                let z = cz - hz + i as f32 * (hz * 2.0 / ribs as f32);
                for sx in [-1.0f32, 1.0] {
                    self.detail_a.box_full(
                        vec3(cx + sx * (hx - 0.10), 3.55, z),
                        vec3(0.10, 1.20, 0.30),
                        rust,
                    );
                }
            }
        }
    }

    fn apply_portal(&mut self) {
        let layout = diesel_deck_channel_layout();
        let panel = Color::new(0.86, 0.90, 0.92, 1.0);
        let cyan = Color::new(0.45, 0.90, 1.0, 1.0);
        let orange = Color::new(1.0, 0.52, 0.14, 1.0);

        for section in &layout.sections {
            let cx = section.center.x;
            let cz = section.center.z;
            let hx = section.half.x;
            let hz = section.half.y;

            // Clean ceiling light panels.
            for (ox, oz) in [(0.0f32, 0.0f32), (-0.55, -0.55), (0.55, 0.55)] {
                let x = cx + ox * hx;
                let z = cz + oz * hz;
                self.emissive.box_full(
                    vec3(x, DIESEL_CEILING - 0.06, z),
                    vec3(1.55, 0.05, 0.34),
                    Color::new(0.76, 0.95, 1.0, 1.0),
                );
                self.glows.push(Glow {
                    pos: vec3(x, DIESEL_CEILING - 0.30, z),
                    size: 2.1,
                    color: Color::new(0.70, 0.92, 1.0, 1.0),
                    phase: x - z,
                    pulse: 0.18,
                });
            }

            // Two clean pedestals with warm status tops, tucked into corners.
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
                let x = cx + sx * (hx - 0.62);
                let z = cz + sz * (hz - 0.62);
                self.detail_a
                    .box_full(vec3(x, 0.45, z), vec3(0.74, 0.90, 0.74), panel);
                self.emissive
                    .box_full(vec3(x, 0.925, z), vec3(0.52, 0.04, 0.52), orange);
                self.glows.push(Glow {
                    pos: vec3(x, 1.10, z),
                    size: 1.25,
                    color: Color::new(1.0, 0.58, 0.22, 1.0),
                    phase: x + z,
                    pulse: 0.25,
                });
            }

            // Thin cyan light lines at the top of every wall, above the doors.
            for sx in [-1.0f32, 1.0] {
                self.emissive.box_full(
                    vec3(cx + sx * (hx - 0.07), 4.05, cz),
                    vec3(0.06, 0.09, hz * 2.0 - 1.9),
                    cyan,
                );
            }
            for sz in [-1.0f32, 1.0] {
                self.emissive.box_full(
                    vec3(cx, 4.05, cz + sz * (hz - 0.07)),
                    vec3(hx * 2.0 - 1.9, 0.09, 0.06),
                    cyan,
                );
            }
        }
    }

    fn finish(self, textures: &Textures, style: DeckStyle) -> World {
        let mut meshes = Vec::new();
        meshes.push(
            self.base_floor
                .static_mesh(Some(textures.diesel_floor.clone())),
        );
        meshes.push(self.base_wall.static_mesh(Some(textures.wall.clone())));
        meshes.push(
            self.base_ceiling
                .static_mesh(Some(textures.ceiling.clone())),
        );
        meshes.push(
            self.cargo_floor
                .static_mesh(Some(textures.diesel_floor.clone())),
        );
        meshes.push(
            self.bunk_floor
                .static_mesh(Some(textures.bunk_floor.clone())),
        );
        meshes.push(self.bunk_wall.static_mesh(Some(textures.bunk_wall.clone())));
        meshes.push(self.obs_floor.static_mesh(Some(textures.obs_floor.clone())));
        meshes.push(
            self.obs_starfield
                .static_mesh(Some(textures.obs_starfield.clone())),
        );
        meshes.push(
            self.laundry_floor
                .static_mesh(Some(textures.laundry_floor.clone())),
        );
        meshes.push(
            self.laundry_wall
                .static_mesh(Some(textures.laundry_wall.clone())),
        );
        meshes.push(
            self.galley_floor
                .static_mesh(Some(textures.galley_floor.clone())),
        );
        meshes.push(
            self.galley_wall
                .static_mesh(Some(textures.galley_wall.clone())),
        );
        meshes.push(
            self.drive_floor
                .static_mesh(Some(textures.drive_floor.clone())),
        );
        meshes.push(
            self.engine_floor
                .static_mesh(Some(textures.engine_floor.clone())),
        );
        meshes.push(self.hazard.static_mesh(Some(textures.hazard.clone())));
        meshes.push(self.signs.static_mesh(Some(textures.diesel_signs.clone())));
        meshes.push(
            self.decals
                .static_mesh(Some(textures.diesel_decals.clone())),
        );
        meshes.push(
            self.reality
                .static_mesh(Some(textures.reality_door.clone())),
        );
        meshes.push(self.pipe_b.static_mesh(Some(textures.engine_pipe.clone())));
        meshes.push(self.detail_a.static_mesh(None));
        meshes.push(self.detail_b.static_mesh(None));
        meshes.push(self.emissive.static_mesh(None));

        apply_style_to_meshes(&mut meshes, style, textures);
        let layout = diesel_deck_channel_layout();
        World {
            half_x: DIESEL_HALF_X,
            half_z: DIESEL_HALF_Z,
            wall_h: DIESEL_WALL_H,
            obstacles: self.obstacles,
            meshes,
            glows: self.glows,
            vents: self.vents,
            crates: self.crates,
            player_spawn: vec3(0.0, 0.0, 18.0),
            nav_console: Some(layout.console),
            enemy_spawn_markers: self.enemy_spawn_markers,
            channel: Some(layout),
            deck_style: style,
        }
    }

    #[cfg(test)]
    fn triangles(&self) -> usize {
        let builders: [&MeshBuilder; 22] = [
            &self.base_floor,
            &self.base_wall,
            &self.base_ceiling,
            &self.cargo_floor,
            &self.bunk_floor,
            &self.bunk_wall,
            &self.obs_floor,
            &self.obs_starfield,
            &self.laundry_floor,
            &self.laundry_wall,
            &self.galley_floor,
            &self.galley_wall,
            &self.drive_floor,
            &self.engine_floor,
            &self.hazard,
            &self.signs,
            &self.decals,
            &self.reality,
            &self.pipe_b,
            &self.detail_a,
            &self.detail_b,
            &self.emissive,
        ];
        builders.iter().map(|b| b.indices.len() / 3).sum()
    }

    fn assemble(&mut self, rng: &mut Rng) {
        self.shell();
        self.partitions();
        self.room_dressing();
        self.cargo_bay(rng);
        self.bunk_room();
        self.observation_lounge();
        self.laundry_service();
        self.galley_kitchen();
        self.drive_room();
        self.engine_room();
        self.common_details();
    }

    fn shell(&mut self) {
        // Full deck and ceiling; room-specific floor overlays sit on top.
        floor_rect(
            &mut self.base_floor,
            -DIESEL_HALF_X,
            -DIESEL_HALF_Z,
            DIESEL_HALF_X,
            DIESEL_HALF_Z,
            0.0,
            0.35,
            pal::WHITE,
        );
        ceiling_rect(
            &mut self.base_ceiling,
            -DIESEL_HALF_X,
            -DIESEL_HALF_Z,
            DIESEL_HALF_X,
            DIESEL_HALF_Z,
            DIESEL_CEILING,
            0.35,
            pal::WHITE,
        );

        let uv = 0.38;
        self.base_wall.quad(
            [
                vec3(-DIESEL_HALF_X, 0.0, -DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, 0.0, -DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, DIESEL_WALL_H, -DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, DIESEL_WALL_H, -DIESEL_HALF_Z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(DIESEL_HALF_X * 2.0 * uv, 0.0),
                vec2(DIESEL_HALF_X * 2.0 * uv, DIESEL_WALL_H * uv),
                vec2(0.0, DIESEL_WALL_H * uv),
            ],
            pal::WHITE,
            false,
        );
        self.base_wall.quad(
            [
                vec3(DIESEL_HALF_X, 0.0, DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, 0.0, DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, DIESEL_WALL_H, DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, DIESEL_WALL_H, DIESEL_HALF_Z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(DIESEL_HALF_X * 2.0 * uv, 0.0),
                vec2(DIESEL_HALF_X * 2.0 * uv, DIESEL_WALL_H * uv),
                vec2(0.0, DIESEL_WALL_H * uv),
            ],
            pal::WHITE,
            false,
        );
        self.base_wall.quad(
            [
                vec3(-DIESEL_HALF_X, 0.0, DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, 0.0, -DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, DIESEL_WALL_H, -DIESEL_HALF_Z),
                vec3(-DIESEL_HALF_X, DIESEL_WALL_H, DIESEL_HALF_Z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(DIESEL_HALF_Z * 2.0 * uv, 0.0),
                vec2(DIESEL_HALF_Z * 2.0 * uv, DIESEL_WALL_H * uv),
                vec2(0.0, DIESEL_WALL_H * uv),
            ],
            pal::WHITE,
            false,
        );
        self.base_wall.quad(
            [
                vec3(DIESEL_HALF_X, 0.0, -DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, 0.0, DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, DIESEL_WALL_H, DIESEL_HALF_Z),
                vec3(DIESEL_HALF_X, DIESEL_WALL_H, -DIESEL_HALF_Z),
            ],
            [
                vec2(0.0, 0.0),
                vec2(DIESEL_HALF_Z * 2.0 * uv, 0.0),
                vec2(DIESEL_HALF_Z * 2.0 * uv, DIESEL_WALL_H * uv),
                vec2(0.0, DIESEL_WALL_H * uv),
            ],
            pal::WHITE,
            false,
        );

        // Heavy skirting around the outer hull.
        let skirt = Color::new(0.10, 0.10, 0.09, 1.0);
        for (center, size) in [
            (
                vec3(0.0, 0.15, -DIESEL_HALF_Z + 0.22),
                vec3(DIESEL_HALF_X * 2.0, 0.30, 0.16),
            ),
            (
                vec3(0.0, 0.15, DIESEL_HALF_Z - 0.22),
                vec3(DIESEL_HALF_X * 2.0, 0.30, 0.16),
            ),
            (
                vec3(-DIESEL_HALF_X + 0.22, 0.15, 0.0),
                vec3(0.16, 0.30, DIESEL_HALF_Z * 2.0),
            ),
            (
                vec3(DIESEL_HALF_X - 0.22, 0.15, 0.0),
                vec3(0.16, 0.30, DIESEL_HALF_Z * 2.0),
            ),
        ] {
            self.detail_a.box_full(center, size, skirt);
        }

        // Sparse hull ribs keep the dock-side voids from reading as open sky.
        for z in (-20..=20).step_by(4) {
            self.detail_a.box_full(
                vec3(-29.75, 2.4, z as f32),
                vec3(0.18, 4.6, 0.30),
                Color::new(0.13, 0.14, 0.14, 1.0),
            );
            self.detail_a.box_full(
                vec3(29.75, 2.4, z as f32),
                vec3(0.18, 4.6, 0.30),
                Color::new(0.13, 0.14, 0.14, 1.0),
            );
        }
    }

    fn partitions(&mut self) {
        let wall = Color::new(0.16, 0.17, 0.17, 1.0);
        let w = 0.34;

        // The spine walls at x=-8 and x=+8 carry most of the section doors.
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            -8.0,
            -8.0,
            22.0,
            &[(-6.0, -3.0), (2.2, 3.8), (7.0, 10.0), (16.0, 19.0)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            8.0,
            -12.0,
            22.0,
            &[(2.2, 3.8), (7.0, 10.0)],
            DIESEL_WALL_H,
            w,
            wall,
        );

        // Room fronts and rears.
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            4.0,
            -28.0,
            -8.0,
            &[(-19.0, -16.0)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            4.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            0.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            12.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            14.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            -12.0,
            -13.0,
            13.0,
            &[(-8.0, 8.0)],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            -8.0,
            -28.0,
            -8.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            20.0,
            -28.0,
            -8.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            2.0,
            8.0,
            28.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            14.0,
            8.0,
            28.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            -28.0,
            -8.0,
            20.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            28.0,
            2.0,
            14.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            -13.0,
            -20.0,
            -12.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        wall_run_x(
            &mut self.detail_a,
            &mut self.obstacles,
            13.0,
            -20.0,
            -12.0,
            &[],
            DIESEL_WALL_H,
            w,
            wall,
        );
        // Engine rear wall; the central gap is the maintenance-lift recess.
        wall_run_z(
            &mut self.detail_a,
            &mut self.obstacles,
            -20.0,
            -13.0,
            13.0,
            &[(-2.7, 2.7)],
            DIESEL_WALL_H,
            w,
            wall,
        );

        // Lift recess sides and back.
        for x in [-2.7f32, 2.7] {
            solid_box(
                &mut self.detail_a,
                &mut self.obstacles,
                vec3(x, 2.4, -21.0),
                vec3(0.24, 4.8, 2.0),
                wall,
            );
        }
        solid_box(
            &mut self.detail_a,
            &mut self.obstacles,
            vec3(0.0, 2.4, -21.95),
            vec3(5.4, 4.8, 0.30),
            Color::new(0.10, 0.11, 0.11, 1.0),
        );

        // Door edge trims and hazard thresholds.
        let amber = Color::new(0.95, 0.56, 0.12, 1.0);
        let blue = Color::new(0.22, 0.64, 0.90, 1.0);
        let sodium = Color::new(0.95, 0.52, 0.18, 1.0);
        let yellow = Color::new(0.96, 0.78, 0.16, 1.0);
        let orange = Color::new(0.96, 0.30, 0.08, 1.0);
        for (x, z0, z1, accent) in [
            (-8.0, -6.0, -3.0, amber),
            (-8.0, 2.2, 3.8, blue),
            (-8.0, 7.0, 10.0, sodium),
            (-8.0, 16.0, 19.0, yellow),
            (8.0, 2.2, 3.8, blue),
            (8.0, 7.0, 10.0, blue),
        ] {
            door_trim_x(
                &mut self.detail_a,
                &mut self.emissive,
                &mut self.hazard,
                x,
                z0,
                z1,
                DIESEL_DOOR_H,
                accent,
            );
        }
        for (z, x0, x1, accent) in [
            (-12.0, -2.5, 2.5, orange),
            (0.0, -2.5, 2.5, blue),
            (4.0, -2.5, 2.5, blue),
            (4.0, -19.0, -16.0, sodium),
            (12.0, -2.5, 2.5, blue),
            (14.0, -2.5, 2.5, yellow),
        ] {
            door_trim_z(
                &mut self.detail_a,
                &mut self.emissive,
                &mut self.hazard,
                z,
                x0,
                x1,
                DIESEL_DOOR_H,
                accent,
            );
        }
    }

    fn room_dressing(&mut self) {
        // Floors.
        floor_rect(
            &mut self.cargo_floor,
            -7.9,
            14.1,
            7.9,
            21.9,
            0.012,
            0.45,
            pal::WHITE,
        );
        floor_rect(
            &mut self.cargo_floor,
            -7.9,
            12.1,
            7.9,
            13.9,
            0.012,
            0.45,
            pal::WHITE,
        );
        floor_rect(
            &mut self.cargo_floor,
            -7.9,
            0.1,
            7.9,
            3.9,
            0.012,
            0.45,
            pal::WHITE,
        );
        floor_rect(
            &mut self.bunk_floor,
            -27.9,
            4.1,
            -8.1,
            19.9,
            0.012,
            0.45,
            pal::WHITE,
        );
        floor_rect(
            &mut self.obs_floor,
            -7.9,
            4.1,
            7.9,
            11.9,
            0.012,
            0.45,
            pal::WHITE,
        );
        floor_rect(
            &mut self.laundry_floor,
            8.1,
            2.1,
            27.9,
            13.9,
            0.012,
            0.58,
            pal::WHITE,
        );
        floor_rect(
            &mut self.galley_floor,
            -27.9,
            -7.9,
            -8.1,
            3.9,
            0.012,
            0.58,
            pal::WHITE,
        );
        floor_rect(
            &mut self.drive_floor,
            -7.9,
            -11.9,
            7.9,
            -0.1,
            0.012,
            0.50,
            pal::WHITE,
        );
        floor_rect(
            &mut self.engine_floor,
            -12.9,
            -19.9,
            12.9,
            -12.1,
            0.012,
            0.50,
            pal::WHITE,
        );
        // Maintenance lift cab floor.
        floor_rect(
            &mut self.engine_floor,
            -2.6,
            -21.9,
            2.6,
            -20.0,
            0.012,
            0.50,
            pal::WHITE,
        );

        // Cargo hazard border and guide strips.
        for (x0, z0, x1, z1) in [
            (-7.8, 14.25, 7.8, 14.95),
            (-7.8, 21.05, 7.8, 21.75),
            (-7.8, 14.25, -7.1, 21.75),
            (7.1, 14.25, 7.8, 21.75),
            (-1.3, 0.12, 1.3, 0.35),
        ] {
            floor_rect(&mut self.hazard, x0, z0, x1, z1, 0.016, 1.6, pal::WHITE);
        }
        // Engine hazard apron around the reality-door threshold.
        floor_rect(
            &mut self.hazard,
            -3.2,
            -19.95,
            3.2,
            -19.15,
            0.016,
            1.8,
            pal::WHITE,
        );
        floor_rect(
            &mut self.hazard,
            -3.2,
            -13.0,
            3.2,
            -12.25,
            0.016,
            1.8,
            pal::WHITE,
        );

        // Wall motifs.
        textured_panel(
            &mut self.bunk_wall,
            vec3(-27.80, 1.50, 12.0),
            std::f32::consts::FRAC_PI_2,
            13.2,
            2.75,
            4.4,
            0.9,
            pal::WHITE,
            false,
        );
        textured_panel(
            &mut self.bunk_wall,
            vec3(-18.0, 1.50, 19.80),
            std::f32::consts::PI,
            17.0,
            2.75,
            5.6,
            0.9,
            pal::WHITE,
            false,
        );
        textured_panel(
            &mut self.laundry_wall,
            vec3(27.80, 1.55, 8.0),
            -std::f32::consts::FRAC_PI_2,
            9.6,
            2.85,
            4.8,
            1.4,
            pal::WHITE,
            false,
        );
        textured_panel(
            &mut self.laundry_wall,
            vec3(18.0, 1.55, 13.80),
            std::f32::consts::PI,
            17.4,
            2.85,
            8.6,
            1.4,
            pal::WHITE,
            false,
        );
        textured_panel(
            &mut self.galley_wall,
            vec3(-27.80, 1.55, -2.0),
            std::f32::consts::FRAC_PI_2,
            9.6,
            2.85,
            4.8,
            1.4,
            pal::WHITE,
            false,
        );
        textured_panel(
            &mut self.galley_wall,
            vec3(-18.0, 1.55, -7.80),
            0.0,
            17.4,
            2.85,
            8.6,
            1.4,
            pal::WHITE,
            false,
        );
        // Bunk-room wainscot cap and laundry tile cap.
        for (center, yaw, width) in [
            (vec3(-27.70, 2.92, 12.0), std::f32::consts::FRAC_PI_2, 13.4),
            (vec3(-18.0, 2.92, 19.70), std::f32::consts::PI, 17.2),
            (vec3(27.70, 2.98, 8.0), -std::f32::consts::FRAC_PI_2, 9.8),
            (vec3(18.0, 2.98, 13.70), std::f32::consts::PI, 17.6),
            (vec3(-27.70, 2.98, -2.0), std::f32::consts::FRAC_PI_2, 9.8),
            (vec3(-18.0, 2.98, -7.70), 0.0, 17.6),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.detail_a.box_rot(
                center,
                vec3(width, 0.08, 0.08),
                rot,
                Color::new(0.20, 0.20, 0.18, 1.0),
            );
        }

        // Ceiling trusses over every room, plus the connecting halls.
        let truss = Color::new(0.10, 0.11, 0.11, 1.0);
        for (x, z, sx) in [
            (0.0, 15.0, 16.0),
            (0.0, 18.5, 16.0),
            (0.0, 21.5, 16.0),
            (-18.0, 7.5, 20.0),
            (-18.0, 11.5, 20.0),
            (-18.0, 15.5, 20.0),
            (-18.0, 19.0, 20.0),
            (0.0, 5.5, 16.0),
            (0.0, 8.5, 16.0),
            (0.0, 11.3, 16.0),
            (18.0, 4.0, 20.0),
            (18.0, 8.0, 20.0),
            (18.0, 12.0, 20.0),
            (-18.0, -6.0, 20.0),
            (-18.0, -2.0, 20.0),
            (-18.0, 2.0, 20.0),
            (0.0, -10.0, 16.0),
            (0.0, -6.0, 16.0),
            (0.0, -2.0, 16.0),
            (0.0, -18.5, 26.0),
            (0.0, -15.0, 26.0),
            (0.0, 13.0, 16.0),
            (0.0, 2.0, 16.0),
        ] {
            self.detail_a.box_full(
                vec3(x, DIESEL_CEILING - 0.16, z),
                vec3(sx, 0.20, 0.26),
                truss,
            );
        }
    }

    fn cargo_bay(&mut self, rng: &mut Rng) {
        let green = Color::new(0.20, 0.27, 0.15, 1.0);
        let green_dark = Color::new(0.10, 0.14, 0.08, 1.0);
        let amber = Color::new(0.95, 0.68, 0.16, 1.0);
        let cold = Color::new(0.52, 0.74, 0.82, 1.0);

        // Stacked cargo; the spawn lane down the centre stays clear.
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(-5.7, 0.0, 15.5),
            vec3(2.1, 1.35, 1.7),
            rng.usize(3) as u8,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(-5.7, 1.35, 15.5),
            vec3(1.1, 0.72, 1.0),
            rng.usize(3) as u8,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(5.6, 0.0, 15.5),
            vec3(1.7, 1.12, 1.6),
            rng.usize(3) as u8,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(5.6, 1.12, 15.5),
            vec3(0.9, 0.58, 0.9),
            rng.usize(3) as u8,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(-5.9, 0.0, 20.4),
            vec3(1.8, 1.22, 1.4),
            rng.usize(3) as u8,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(5.8, 0.0, 20.4),
            vec3(1.6, 1.8, 1.4),
            rng.usize(3) as u8,
        );

        self.starbug_nose(vec3(0.0, 0.0, 20.9), green, green_dark, amber, cold);

        // Cargo nets on the side walls.
        add_cargo_net(
            &mut self.detail_b,
            vec3(-7.82, 2.35, 18.6),
            std::f32::consts::FRAC_PI_2,
            4.6,
            2.5,
            Color::new(0.20, 0.20, 0.15, 1.0),
        );
        add_cargo_net(
            &mut self.detail_b,
            vec3(7.82, 2.25, 18.0),
            -std::f32::consts::FRAC_PI_2,
            3.8,
            2.2,
            Color::new(0.20, 0.20, 0.15, 1.0),
        );

        add_work_lamp(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(-6.6, 4.55, 16.6),
            cold,
            0.4,
        );
        add_work_lamp(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(6.6, 4.55, 16.6),
            cold,
            1.4,
        );
        add_work_lamp(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(-6.6, 4.55, 20.9),
            cold,
            2.2,
        );
        add_work_lamp(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(6.6, 4.55, 20.9),
            cold,
            3.1,
        );
        // Crate-stack work lamp on a tripod.
        self.detail_b.cylinder_between(
            vec3(6.4, 0.0, 17.2),
            vec3(6.4, 1.55, 17.2),
            0.035,
            5,
            steel(),
            false,
        );
        add_work_lamp(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(6.4, 1.55, 17.2),
            amber,
            0.9,
        );

        // Tucked beside the south-west crate stack, clear of the x=-8
        // doorway lane into the Bunk Room.
        add_barrel(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(-7.15, 0.0, 15.15),
            0.32,
            1.06,
            Color::new(0.25, 0.27, 0.18, 1.0),
            amber,
        );
        add_tool_cart(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(6.5, 0.0, 18.6),
            0.3,
            steel(),
            Color::new(0.09, 0.10, 0.10, 1.0),
            amber,
        );

        add_diesel_sign(&mut self.signs, vec3(0.0, 3.55, 14.20), 0.0, 4.2, 1.1, 0);
        add_diesel_sign(
            &mut self.signs,
            vec3(0.0, 4.05, 21.82),
            std::f32::consts::PI,
            7.6,
            1.2,
            7,
        );
        add_decal(
            &mut self.decals,
            vec3(-2.4, 2.15, 21.80),
            std::f32::consts::PI,
            1.5,
            0.75,
            1,
        );
        add_decal(
            &mut self.decals,
            vec3(2.6, 2.05, 21.80),
            std::f32::consts::PI,
            1.0,
            0.55,
            0,
        );
        add_wall_vent(
            &mut self.detail_b,
            vec3(-7.10, 3.30, 21.82),
            std::f32::consts::PI,
            1.5,
            0.9,
            steel(),
            Color::new(0.08, 0.09, 0.09, 1.0),
        );
        add_junction_box(
            &mut self.detail_b,
            &mut self.emissive,
            vec3(7.82, 1.90, 15.0),
            -std::f32::consts::FRAC_PI_2,
            0.46,
            0.62,
            0.16,
            steel(),
            Color::new(0.08, 0.09, 0.09, 1.0),
            amber,
        );
        add_extinguisher(
            &mut self.detail_b,
            vec3(-7.82, 0.0, 16.4),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
        self.vents.push(vec3(-3.5, 0.0, 17.3));
        self.vents.push(vec3(5.0, 0.0, 19.7));
        self.floor_vent(vec3(-3.5, 0.0, 17.3));
        self.floor_vent(vec3(5.0, 0.0, 19.7));
    }

    fn bunk_room(&mut self) {
        let frame = Color::new(0.22, 0.23, 0.20, 1.0);
        let mattress = Color::new(0.36, 0.38, 0.29, 1.0);
        let blanket = Color::new(0.33, 0.22, 0.15, 1.0);
        let locker = Color::new(0.25, 0.28, 0.24, 1.0);
        let dark = Color::new(0.09, 0.10, 0.09, 1.0);
        let sodium = Color::new(1.0, 0.58, 0.18, 1.0);

        // Three two-tier bunks down the west wall, one against the north wall.
        for z in [6.5f32, 10.7, 14.9] {
            self.bunk_bed(
                vec3(-26.75, 0.0, z),
                std::f32::consts::FRAC_PI_2,
                frame,
                mattress,
                blanket,
            );
        }
        self.bunk_bed(
            vec3(-23.0, 0.0, 18.95),
            0.0,
            frame,
            mattress,
            Color::new(0.24, 0.29, 0.20, 1.0),
        );

        // Lockers and footlockers.
        for (x, z, yaw) in [
            (-26.2, 19.35, std::f32::consts::PI),
            (-24.2, 19.35, std::f32::consts::PI),
            (-12.0, 19.35, std::f32::consts::PI),
            (-9.9, 19.35, std::f32::consts::PI),
            (-8.42, 5.4, -std::f32::consts::FRAC_PI_2),
            (-8.42, 12.2, -std::f32::consts::FRAC_PI_2),
        ] {
            add_locker(
                &mut self.detail_b,
                &mut self.obstacles,
                vec3(x, 0.0, z),
                yaw,
                1.0,
                0.48,
                1.95,
                locker,
                dark,
            );
        }
        for (x, z, yaw) in [(-24.8, 4.35, 0.0), (-22.6, 4.35, 0.0), (-15.5, 4.35, 0.0)] {
            add_locker(
                &mut self.detail_b,
                &mut self.obstacles,
                vec3(x, 0.0, z),
                yaw,
                1.1,
                0.5,
                1.3,
                Color::new(0.22, 0.24, 0.20, 1.0),
                dark,
            );
        }

        // Faded posters in the gaps between bunks.
        for (z, cell) in [(8.7f32, 0u8), (12.9, 1), (17.1, 5)] {
            add_poster_frame(
                &mut self.detail_b,
                &mut self.decals,
                vec3(-27.72, 2.55, z),
                std::f32::consts::FRAC_PI_2,
                0.95,
                0.72,
                cell,
                dark,
            );
        }
        // Bunk-room note and a saucy laundry reminder.
        add_poster_frame(
            &mut self.detail_b,
            &mut self.decals,
            vec3(-8.18, 2.55, 13.2),
            -std::f32::consts::FRAC_PI_2,
            1.15,
            0.62,
            12,
            dark,
        );

        // Warm sodium strip lights and a hanging work lamp over the aisle.
        for z in [6.8f32, 11.0, 15.2, 18.6] {
            self.emissive.box_full(
                vec3(-26.0, DIESEL_CEILING - 0.10, z),
                vec3(3.0, 0.05, 0.18),
                sodium,
            );
            self.glows.push(Glow {
                pos: vec3(-26.0, DIESEL_CEILING - 0.22, z),
                size: 1.1,
                color: Color::new(1.0, 0.48, 0.12, 0.10),
                phase: z,
                pulse: 0.12,
            });
        }
        let lamp_pos = vec3(-18.0, 3.65, 12.0);
        self.detail_b
            .box_full(vec3(-18.0, 4.55, 12.0), vec3(0.06, 0.22, 0.06), dark);
        self.detail_b.cylinder_between(
            lamp_pos + Vec3::Y * 0.18,
            lamp_pos + Vec3::Y * 0.92,
            0.05,
            5,
            dark,
            false,
        );
        self.detail_b.frustum_smooth(
            lamp_pos + Vec3::Y * 0.18,
            0.42,
            0.10,
            0.18,
            12,
            Color::new(0.28, 0.26, 0.18, 1.0),
            false,
            false,
        );
        self.emissive.box_full(
            lamp_pos + Vec3::Y * 0.03,
            vec3(0.44, 0.03, 0.44),
            Color::new(1.0, 0.72, 0.32, 1.0),
        );
        self.glows.push(Glow {
            pos: lamp_pos - Vec3::Y * 0.10,
            size: 1.35,
            color: Color::new(1.0, 0.48, 0.14, 0.12),
            phase: 0.5,
            pulse: 0.10,
        });

        add_fuse_pedestal(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(-18.0, 0.0, 12.0),
            Color::new(1.0, 0.78, 0.28, 1.0),
            0.4,
        );
        add_decal(
            &mut self.decals,
            vec3(-15.8, 2.20, 19.80),
            std::f32::consts::PI,
            1.35,
            0.62,
            13,
        );
        add_diesel_sign(
            &mut self.signs,
            vec3(-18.0, 3.55, 19.82),
            std::f32::consts::PI,
            4.2,
            1.1,
            1,
        );
        add_decal(
            &mut self.decals,
            vec3(-17.5, 3.25, 4.20),
            0.0,
            1.25,
            0.55,
            8,
        );
        add_wall_vent(
            &mut self.detail_b,
            vec3(-18.0, 3.30, 4.18),
            0.0,
            1.4,
            0.8,
            steel(),
            Color::new(0.08, 0.09, 0.09, 1.0),
        );
        add_junction_box(
            &mut self.detail_b,
            &mut self.emissive,
            vec3(-8.18, 1.90, 17.7),
            -std::f32::consts::FRAC_PI_2,
            0.42,
            0.56,
            0.15,
            steel(),
            dark,
            sodium,
        );
        self.vents.push(vec3(-22.0, 0.0, 12.0));
        self.floor_vent(vec3(-22.0, 0.0, 12.0));
    }

    fn observation_lounge(&mut self) {
        let steel = steel();
        let dark = Color::new(0.08, 0.10, 0.12, 1.0);
        let blue = Color::new(0.18, 0.52, 0.78, 1.0);
        let holly = Color::new(0.24, 0.68, 0.98, 1.0);
        let bench_blue = Color::new(0.13, 0.24, 0.33, 1.0);

        // Panoramic starfield window flanking the cargo vestibule arch.
        for (cx, cz, yaw, w) in [
            (-5.15f32, 11.80f32, std::f32::consts::PI, 4.7f32),
            (5.15, 11.80, std::f32::consts::PI, 4.7),
        ] {
            textured_panel(
                &mut self.obs_starfield,
                vec3(cx, 2.35, cz),
                yaw,
                w,
                2.3,
                1.8,
                0.9,
                pal::WHITE,
                false,
            );
        }
        textured_panel(
            &mut self.obs_starfield,
            vec3(0.0, 3.62, 11.80),
            std::f32::consts::PI,
            5.0,
            1.15,
            2.0,
            0.5,
            pal::WHITE,
            false,
        );
        // Angled corner lights wrap the gallery window into a shallow curve.
        for (center, yaw) in [
            (vec3(-7.05, 2.35, 10.85), std::f32::consts::PI * 0.75),
            (vec3(7.05, 2.35, 10.85), std::f32::consts::PI * 1.25),
        ] {
            textured_panel(
                &mut self.obs_starfield,
                center,
                yaw,
                2.35,
                2.3,
                0.9,
                0.9,
                pal::WHITE,
                false,
            );
        }
        // Window frame: sill, mullions and header.
        self.detail_b
            .box_full(vec3(0.0, 1.12, 11.78), vec3(15.2, 0.15, 0.16), dark);
        self.detail_b
            .box_full(vec3(0.0, 3.55, 11.78), vec3(15.2, 0.12, 0.14), steel);
        for x in [-7.5f32, -2.55, 2.55, 7.5] {
            self.detail_b
                .box_full(vec3(x, 2.35, 11.77), vec3(0.12, 2.35, 0.14), dark);
        }
        for x in [-6.2f32, -4.0, 4.0, 6.2] {
            self.detail_b
                .box_full(vec3(x, 2.35, 11.76), vec3(0.06, 2.20, 0.07), steel);
        }

        // Viewing benches facing the window.
        for x in [-4.1f32, 4.1] {
            add_bench(
                &mut self.detail_b,
                &mut self.obstacles,
                vec3(x, 0.0, 9.65),
                std::f32::consts::PI,
                3.1,
                0.60,
                bench_blue,
                steel,
            );
        }
        // Keep the z=4 doorway lane clear: the south-wall bench sits against
        // the east stretch of wall rather than across the door centre.
        add_bench(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(4.6, 0.0, 4.75),
            0.0,
            3.8,
            0.58,
            Color::new(0.15, 0.27, 0.34, 1.0),
            steel,
        );

        // Low lounge table with a gazpacho bowl and a mug.
        let table = vec3(-2.6, 0.0, 7.0);
        self.detail_b.cylinder_between(
            table + Vec3::Y * 0.42,
            table + Vec3::Y * 0.49,
            0.78,
            16,
            steel,
            false,
        );
        self.detail_b.cylinder_between(
            table + Vec3::Y * 0.49,
            table + Vec3::Y * 0.52,
            0.74,
            16,
            Color::new(0.16, 0.20, 0.20, 1.0),
            false,
        );
        self.detail_b
            .cylinder_between(table, table + Vec3::Y * 0.42, 0.10, 8, dark, false);
        self.detail_b.cylinder_between(
            table + Vec3::Y * 0.52,
            table + Vec3::Y * 0.62,
            0.16,
            12,
            Color::new(0.55, 0.50, 0.42, 1.0),
            false,
        );
        self.emissive.box_full(
            table + vec3(0.0, 0.63, 0.0),
            vec3(0.25, 0.02, 0.25),
            Color::new(0.92, 0.38, 0.12, 1.0),
        );
        self.detail_b.cylinder_between(
            table + vec3(0.30, 0.52, -0.18),
            table + vec3(0.30, 0.72, -0.18),
            0.055,
            8,
            Color::new(0.72, 0.68, 0.60, 1.0),
            false,
        );
        self.obstacles.push(Aabb::from_center_size(
            table + Vec3::Y * 0.4,
            vec3(1.55, 1.0, 1.55),
        ));

        // Holly terminal in the south-west corner.
        add_console(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(-5.55, 0.0, 4.90),
            0.0,
            1.85,
            0.68,
            holly,
            blue,
            steel,
            dark,
            1.7,
        );
        self.holly_hologram(vec3(-5.55, 1.60, 4.90), vec3(0.0, 0.0, 0.0), holly);

        // Gallery light cove.
        for (x, z) in [(-5.8f32, 5.5f32), (5.8, 5.5), (-5.8, 10.7), (5.8, 10.7)] {
            self.emissive.box_full(
                vec3(x, DIESEL_CEILING - 0.08, z),
                vec3(2.4, 0.05, 0.16),
                Color::new(0.32, 0.66, 0.92, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(x, DIESEL_CEILING - 0.22, z),
                size: 1.0,
                color: Color::new(0.18, 0.52, 0.82, 0.09),
                phase: x + z,
                pulse: 0.08,
            });
        }
        // Cool window spill.
        self.glows.push(Glow {
            pos: vec3(0.0, 2.4, 11.2),
            size: 3.4,
            color: Color::new(0.16, 0.40, 0.62, 0.08),
            phase: 0.2,
            pulse: 0.04,
        });

        add_diesel_sign(&mut self.signs, vec3(0.0, 3.55, 4.18), 0.0, 4.4, 1.1, 2);
        add_decal(
            &mut self.decals,
            vec3(5.9, 1.85, 11.80),
            std::f32::consts::PI,
            1.15,
            0.55,
            4,
        );
        add_decal(&mut self.decals, vec3(-6.0, 2.02, 4.18), 0.0, 1.05, 0.55, 2);
        add_wall_vent(
            &mut self.detail_b,
            vec3(7.82, 3.30, 5.0),
            -std::f32::consts::FRAC_PI_2,
            1.35,
            0.8,
            steel,
            dark,
        );
        self.vents.push(vec3(3.6, 0.0, 7.2));
        self.floor_vent(vec3(3.6, 0.0, 7.2));
    }

    fn laundry_service(&mut self) {
        let steel = steel();
        let dark = Color::new(0.07, 0.09, 0.10, 1.0);
        let blue = Color::new(0.24, 0.62, 0.98, 1.0);
        let machine = Color::new(0.48, 0.50, 0.47, 1.0);

        // Front-loading drums along the east and north walls.
        for z in [3.8f32, 6.0, 9.9, 12.1] {
            self.washer(
                vec3(27.22, 0.0, z),
                -std::f32::consts::FRAC_PI_2,
                machine,
                steel,
                dark,
                blue,
                0.4 + z,
            );
        }
        for x in [10.6f32, 13.2] {
            self.washer(
                vec3(x, 0.0, 13.22),
                std::f32::consts::PI,
                machine,
                steel,
                dark,
                blue,
                x,
            );
        }

        // Exposed steam pipes and drops.
        let pipe_red = Color::new(0.40, 0.12, 0.08, 1.0);
        for (y, z, c) in [(4.20f32, 2.85f32, pipe_red), (4.32, 13.00, blue)] {
            self.pipe_b
                .cylinder_between(vec3(8.2, y, z), vec3(27.8, y, z), 0.11, 8, c, false);
            self.detail_b.cylinder_between(
                vec3(8.2, y, z),
                vec3(27.8, y, z),
                0.13,
                6,
                Color::new(0.16, 0.16, 0.15, 1.0),
                false,
            );
        }
        for x in [9.6f32, 18.0, 26.4] {
            self.pipe_b.cylinder_between(
                vec3(x, 4.20, 2.85),
                vec3(x, 3.10, 2.85),
                0.09,
                8,
                pipe_red,
                false,
            );
            self.detail_b.cylinder_between(
                vec3(x, 3.18, 2.85),
                vec3(x, 3.35, 2.85),
                0.20,
                8,
                steel,
                false,
            );
            // Valve wheel.
            self.detail_b.cylinder_between(
                vec3(x - 0.24, 3.26, 2.85),
                vec3(x + 0.24, 3.26, 2.85),
                0.035,
                6,
                blue,
                false,
            );
            self.detail_b.cylinder_between(
                vec3(x, 3.26, 3.05),
                vec3(x, 3.26, 2.65),
                0.035,
                6,
                blue,
                false,
            );
        }
        for x in [11.0f32, 22.0] {
            self.glows.push(Glow {
                pos: vec3(x, 3.55, 2.75),
                size: 0.55,
                color: Color::new(0.65, 0.82, 0.88, 0.06),
                phase: x,
                pulse: 0.20,
            });
        }

        // Blue emergency beacons.
        for (pos, yaw) in [
            (vec3(8.18, 3.30, 4.8), std::f32::consts::FRAC_PI_2),
            (vec3(27.82, 3.30, 7.2), -std::f32::consts::FRAC_PI_2),
            (vec3(18.0, 3.30, 2.18), 0.0),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.detail_b.box_rot(
                pos,
                vec3(0.55, 0.24, 0.16),
                rot,
                Color::new(0.12, 0.13, 0.13, 1.0),
            );
            self.emissive.box_rot(
                pos + vec3(yaw.sin(), 0.0, yaw.cos()) * 0.10,
                vec3(0.40, 0.12, 0.04),
                rot,
                blue,
            );
            self.glows.push(Glow {
                pos: pos + vec3(yaw.sin(), 0.0, yaw.cos()) * 0.25,
                size: 0.8,
                color: Color::new(0.18, 0.48, 0.95, 0.12),
                phase: pos.x,
                pulse: 0.35,
            });
        }

        // Laundry baskets and a mop bucket.
        self.laundry_basket(vec3(11.3, 0.0, 5.0), vec3(1.2, 0.55, 0.72));
        self.laundry_basket(vec3(24.2, 0.0, 6.1), vec3(1.0, 0.50, 0.65));
        add_barrel(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(9.4, 0.0, 10.9),
            0.28,
            0.68,
            Color::new(0.20, 0.28, 0.30, 1.0),
            blue,
        );

        add_fuse_pedestal(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(18.0, 0.0, 8.0),
            Color::new(1.0, 0.78, 0.28, 1.0),
            1.9,
        );
        add_decal(
            &mut self.decals,
            vec3(20.2, 2.15, 13.80),
            std::f32::consts::PI,
            1.30,
            0.62,
            14,
        );
        add_decal(
            &mut self.decals,
            vec3(26.55, 1.46, 9.9),
            -std::f32::consts::FRAC_PI_2,
            0.9,
            0.45,
            12,
        );
        add_diesel_sign(
            &mut self.signs,
            vec3(8.18, 3.55, 8.5),
            std::f32::consts::FRAC_PI_2,
            4.0,
            1.1,
            3,
        );
        add_decal(&mut self.decals, vec3(18.0, 2.45, 2.18), 0.0, 1.10, 0.52, 7);
        add_junction_box(
            &mut self.detail_b,
            &mut self.emissive,
            vec3(8.18, 1.85, 6.4),
            std::f32::consts::FRAC_PI_2,
            0.44,
            0.60,
            0.16,
            steel,
            dark,
            blue,
        );
        self.vents.push(vec3(15.0, 0.0, 10.6));
        self.floor_vent(vec3(15.0, 0.0, 10.6));
        self.vents.push(vec3(23.0, 0.0, 4.0));
        self.floor_vent(vec3(23.0, 0.0, 4.0));
    }

    fn galley_kitchen(&mut self) {
        let steel = steel();
        let dark = Color::new(0.08, 0.08, 0.07, 1.0);
        let fire = Color::new(1.0, 0.34, 0.06, 1.0);
        let amber = Color::new(1.0, 0.52, 0.10, 1.0);

        self.galley_counter(
            vec3(-27.10, 0.0, -2.0),
            std::f32::consts::FRAC_PI_2,
            9.0,
            steel,
            dark,
        );
        for (z, phase) in [(-5.4f32, 0.3f32), (-2.9, 1.2), (-0.4, 2.1), (2.0, 2.9)] {
            self.vat(vec3(-27.05, 0.95, z), 0.43, 0.52, fire, phase);
        }
        // Extractor hood and hot underside.
        self.detail_b.box_full(
            vec3(-27.0, 3.10, -2.0),
            vec3(1.65, 0.55, 9.2),
            Color::new(0.20, 0.21, 0.19, 1.0),
        );
        self.emissive.box_full(
            vec3(-27.0, 2.80, -2.0),
            vec3(1.10, 0.05, 8.6),
            Color::new(1.0, 0.26, 0.04, 1.0),
        );
        self.detail_b.box_full(
            vec3(-27.0, 4.10, -2.0),
            vec3(0.85, 1.50, 1.10),
            Color::new(0.15, 0.16, 0.15, 1.0),
        );
        for z in [-5.4f32, -2.9, -0.4, 2.0] {
            self.glows.push(Glow {
                pos: vec3(-26.8, 2.55, z),
                size: 1.35,
                color: Color::new(1.0, 0.22, 0.03, 0.13),
                phase: z,
                pulse: 0.28,
            });
        }

        // Preparation island, offset from the fuse anchor so the room centre
        // stays walkable. Fuse 3 stands on its own cradle on the pass.
        let island = vec3(-13.8, 0.0, -2.2);
        self.detail_b.box_full(
            island + Vec3::Y * 0.46,
            vec3(2.05, 0.92, 0.92),
            Color::new(0.28, 0.29, 0.27, 1.0),
        );
        self.detail_b
            .box_full(island + Vec3::Y * 0.95, vec3(2.20, 0.08, 1.04), steel);
        self.detail_b
            .box_full(island + Vec3::Y * 0.12, vec3(2.10, 0.18, 0.98), dark);
        for x in [-0.6f32, 0.0, 0.6] {
            self.detail_b
                .box_full(island + vec3(x, 0.53, 0.475), vec3(0.42, 0.05, 0.03), dark);
        }
        self.obstacles.push(Aabb::from_center_size(
            island + Vec3::Y * 0.5,
            vec3(2.20, 1.0, 1.04),
        ));
        self.glows.push(Glow {
            pos: island + Vec3::Y * 1.05,
            size: 0.85,
            color: Color::new(1.0, 0.54, 0.12, 0.13),
            phase: 2.4,
            pulse: 0.24,
        });
        add_fuse_pedestal(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            vec3(-18.0, 0.0, -2.0),
            Color::new(1.0, 0.78, 0.28, 1.0),
            2.4,
        );

        // Hanging pot rack.
        self.detail_b
            .box_full(vec3(-18.0, 3.35, -2.0), vec3(4.6, 0.08, 0.10), steel);
        for (x, r) in [
            (-20.0f32, 0.22f32),
            (-19.0, 0.17),
            (-17.0, 0.25),
            (-16.0, 0.18),
        ] {
            self.detail_b.cylinder_between(
                vec3(x, 3.30, -2.0),
                vec3(x, 3.08, -2.0),
                0.025,
                4,
                dark,
                false,
            );
            self.detail_b.cylinder_between(
                vec3(x, 2.84, -2.0),
                vec3(x, 3.08, -2.0),
                r,
                10,
                Color::new(0.25, 0.26, 0.24, 1.0),
                false,
            );
        }

        // Spice shelf and serving hatch on the south wall.
        self.detail_b
            .box_full(vec3(-21.0, 2.15, -7.72), vec3(7.0, 0.09, 0.32), steel);
        for i in 0..8 {
            let x = -24.0 + i as f32 * 0.85;
            let c = if i % 3 == 0 {
                Color::new(0.62, 0.26, 0.10, 1.0)
            } else {
                Color::new(0.34, 0.32, 0.20, 1.0)
            };
            self.detail_b.cylinder_between(
                vec3(x, 2.20, -7.72),
                vec3(x, 2.48, -7.72),
                0.10,
                7,
                c,
                false,
            );
        }
        add_wall_vent(
            &mut self.detail_b,
            vec3(-18.0, 3.30, -7.82),
            0.0,
            1.5,
            0.9,
            steel,
            dark,
        );

        // Firelight under the pass.
        self.glows.push(Glow {
            pos: island + Vec3::Y * 1.25,
            size: 1.5,
            color: Color::new(1.0, 0.24, 0.03, 0.10),
            phase: 0.8,
            pulse: 0.30,
        });
        add_decal(
            &mut self.decals,
            vec3(-15.6, 2.30, -7.80),
            0.0,
            1.3,
            0.62,
            3,
        );
        add_decal(
            &mut self.decals,
            vec3(-20.8, 2.36, -7.80),
            0.0,
            1.2,
            0.55,
            4,
        );
        add_decal(
            &mut self.decals,
            vec3(-11.8, 2.05, 3.80),
            std::f32::consts::PI,
            1.25,
            0.60,
            15,
        );
        add_decal(
            &mut self.decals,
            vec3(-17.5, 3.25, 3.80),
            std::f32::consts::PI,
            1.25,
            0.55,
            6,
        );
        add_diesel_sign(
            &mut self.signs,
            vec3(-8.18, 3.55, 0.2),
            -std::f32::consts::FRAC_PI_2,
            4.0,
            1.1,
            4,
        );
        add_extinguisher(
            &mut self.detail_b,
            vec3(-8.18, 0.0, -7.2),
            -std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
        self.vents.push(vec3(-14.0, 0.0, 1.5));
        self.floor_vent(vec3(-14.0, 0.0, 1.5));
    }

    fn drive_room(&mut self) {
        let steel = steel();
        let dark = Color::new(0.06, 0.08, 0.11, 1.0);
        let holly = Color::new(0.24, 0.68, 0.98, 1.0);
        let blue = Color::new(0.14, 0.40, 0.72, 1.0);

        // Main navigation console at the canonical anchor.
        add_console(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(0.0, 0.0, -6.0),
            0.0,
            2.90,
            1.10,
            holly,
            Color::new(0.22, 0.54, 0.58, 1.0),
            steel,
            dark,
            0.2,
        );
        self.holly_hologram(vec3(0.0, 1.74, -6.0), Vec3::ZERO, holly);

        // Side stations.
        for x in [-5.65f32, 5.65] {
            add_console(
                &mut self.detail_b,
                &mut self.emissive,
                &mut self.obstacles,
                &mut self.glows,
                vec3(x, 0.0, -9.10),
                0.0,
                1.70,
                0.66,
                Color::new(0.16, 0.48, 0.72, 1.0),
                Color::new(0.28, 0.68, 0.70, 1.0),
                steel,
                dark,
                1.0 + x,
            );
        }

        // Blue tech panels and screens on the side walls.
        for (x, z, w, yaw) in [
            (-7.82f32, -4.2f32, 4.2f32, std::f32::consts::FRAC_PI_2),
            (7.82, -6.2, 4.6, -std::f32::consts::FRAC_PI_2),
            (-7.82, -9.4, 3.4, std::f32::consts::FRAC_PI_2),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.detail_a.box_rot(
                vec3(x, 1.55, z),
                vec3(w, 2.6, 0.10),
                rot,
                Color::new(0.09, 0.14, 0.19, 1.0),
            );
            let facing = vec3(yaw.sin(), 0.0, yaw.cos());
            for i in 0..4 {
                let off = (i as f32 - 1.5) * (w / 4.4);
                self.emissive.box_rot(
                    vec3(x, 0.80, z) + rot.mul_vec3(vec3(off, 0.0, 0.0)) + facing * 0.06,
                    vec3(w / 6.0, 0.035, 0.02),
                    rot,
                    blue,
                );
            }
        }
        // Main wall display.
        let screen_center = vec3(7.82, 2.65, -6.2);
        self.detail_a.box_full(
            screen_center,
            vec3(0.12, 1.55, 3.4),
            Color::new(0.07, 0.11, 0.15, 1.0),
        );
        emissive_panel(
            &mut self.emissive,
            screen_center - vec3(0.07, 0.0, 0.0),
            -std::f32::consts::FRAC_PI_2,
            3.1,
            1.25,
            Color::new(0.12, 0.34, 0.62, 1.0),
        );

        // Cable runs and a floor halo around the nav plinth.
        for (z, sag) in [(-2.6f32, 0.22f32), (-7.5, 0.30), (-10.8, 0.18)] {
            add_cable_run(
                &mut self.detail_b,
                vec3(-7.4, 4.28, z),
                vec3(7.4, 4.28, z),
                sag,
                0.035,
                Color::new(0.10, 0.13, 0.16, 1.0),
            );
        }
        add_ring(
            &mut self.emissive,
            vec3(0.0, 0.025, -6.0),
            3.15,
            0.035,
            28,
            Color::new(0.20, 0.60, 0.92, 1.0),
            true,
        );
        add_ring(
            &mut self.detail_a,
            vec3(0.0, 0.02, -6.0),
            3.35,
            0.06,
            28,
            Color::new(0.08, 0.11, 0.14, 1.0),
            false,
        );

        // Ceiling light strips in Holly blue.
        for z in [-3.0f32, -6.0, -9.0] {
            self.emissive.box_full(
                vec3(0.0, DIESEL_CEILING - 0.08, z),
                vec3(7.0, 0.05, 0.16),
                Color::new(0.20, 0.50, 0.78, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(0.0, DIESEL_CEILING - 0.22, z),
                size: 1.8,
                color: Color::new(0.12, 0.40, 0.68, 0.08),
                phase: z,
                pulse: 0.10,
            });
        }
        self.glows.push(Glow {
            pos: vec3(0.0, 2.8, -6.0),
            size: 2.4,
            color: Color::new(0.20, 0.60, 0.95, 0.10),
            phase: 0.4,
            pulse: 0.18,
        });

        add_diesel_sign(
            &mut self.signs,
            vec3(-8.18, 3.55, -6.0),
            -std::f32::consts::FRAC_PI_2,
            4.2,
            1.1,
            5,
        );
        add_decal(
            &mut self.decals,
            vec3(-7.82, 2.25, -7.0),
            std::f32::consts::FRAC_PI_2,
            1.20,
            0.55,
            2,
        );
        add_junction_box(
            &mut self.detail_b,
            &mut self.emissive,
            vec3(-7.82, 1.95, -2.1),
            std::f32::consts::FRAC_PI_2,
            0.46,
            0.64,
            0.16,
            steel,
            dark,
            holly,
        );
        add_wall_vent(
            &mut self.detail_b,
            vec3(7.82, 3.35, -2.4),
            -std::f32::consts::FRAC_PI_2,
            1.4,
            0.8,
            steel,
            dark,
        );
        self.vents.push(vec3(-3.0, 0.0, -9.2));
        self.floor_vent(vec3(-3.0, 0.0, -9.2));
    }

    fn engine_room(&mut self) {
        let steel = steel();
        let dark = Color::new(0.06, 0.07, 0.08, 1.0);
        let orange = Color::new(1.0, 0.30, 0.05, 1.0);
        let amber = Color::new(1.0, 0.56, 0.10, 1.0);
        let blue = Color::new(0.28, 0.70, 0.92, 1.0);

        self.reactor(vec3(8.0, 0.0, -16.5), orange, amber);

        // Maintenance lift / reality door at z=-20.
        self.reality_door(vec3(0.0, 0.0, -20.0), steel, dark, orange, blue, amber);

        // Maintenance clutter.
        add_tool_cart(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(-8.6, 0.0, -14.0),
            -0.2,
            steel,
            dark,
            amber,
        );
        add_cable_spool(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(-10.2, 0.0, -16.6),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.28, 0.27, 0.23, 1.0),
            Color::new(0.24, 0.13, 0.07, 1.0),
        );
        add_barrel(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(-9.5, 0.0, -18.2),
            0.34,
            1.1,
            Color::new(0.24, 0.28, 0.22, 1.0),
            amber,
        );
        add_barrel(
            &mut self.detail_b,
            &mut self.obstacles,
            vec3(-10.2, 0.0, -17.2),
            0.28,
            0.9,
            Color::new(0.30, 0.22, 0.15, 1.0),
            steel,
        );
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(11.1, 0.0, -13.4),
            vec3(1.7, 1.4, 1.5),
            2,
        );
        add_console(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(-4.9, 0.0, -13.1),
            0.0,
            1.75,
            0.66,
            Color::new(0.20, 0.52, 0.64, 1.0),
            orange,
            steel,
            dark,
            1.3,
        );

        // Reactor and door warning beacons.
        for (pos, yaw, c) in [
            (
                vec3(-12.82, 3.30, -15.0),
                std::f32::consts::FRAC_PI_2,
                orange,
            ),
            (
                vec3(12.82, 3.30, -17.0),
                -std::f32::consts::FRAC_PI_2,
                amber,
            ),
            (vec3(-2.9, 3.30, -12.18), std::f32::consts::PI, orange),
            (vec3(2.9, 3.30, -12.18), std::f32::consts::PI, amber),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.detail_b
                .box_rot(pos, vec3(0.55, 0.24, 0.16), rot, dark);
            let facing = vec3(yaw.sin(), 0.0, yaw.cos());
            self.emissive
                .box_rot(pos + facing * 0.10, vec3(0.40, 0.12, 0.04), rot, c);
            self.glows.push(Glow {
                pos: pos + facing * 0.25,
                size: 0.75,
                color: Color::new(c.r, c.g, c.b, 0.12),
                phase: pos.x + pos.z,
                pulse: 0.32,
            });
        }

        add_diesel_sign(
            &mut self.signs,
            vec3(0.0, 3.55, -12.20),
            std::f32::consts::PI,
            4.4,
            1.1,
            6,
        );
        add_decal(
            &mut self.decals,
            vec3(-5.5, 2.20, -12.20),
            std::f32::consts::PI,
            1.3,
            0.6,
            10,
        );
        add_wall_vent(
            &mut self.detail_b,
            vec3(12.82, 3.10, -15.5),
            -std::f32::consts::FRAC_PI_2,
            1.6,
            0.9,
            steel,
            dark,
        );
        add_extinguisher(
            &mut self.detail_b,
            vec3(-12.82, 0.0, -19.2),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
        self.vents.push(vec3(-4.0, 0.0, -16.0));
        self.floor_vent(vec3(-4.0, 0.0, -16.0));
    }

    fn common_details(&mut self) {
        // Pipe runs and cable trays that stitch the whole deck together.
        let pipe = Color::new(0.32, 0.18, 0.10, 1.0);
        let dark = Color::new(0.08, 0.09, 0.09, 1.0);
        for (a, b, r, c) in [
            (vec3(-27.5, 4.25, 3.6), vec3(-8.5, 4.25, 3.6), 0.10, pipe),
            (
                vec3(-27.5, 4.38, 3.9),
                vec3(-8.5, 4.38, 3.9),
                0.06,
                Color::new(0.20, 0.32, 0.18, 1.0),
            ),
            (vec3(8.5, 4.25, 0.5), vec3(27.5, 4.25, 0.5), 0.10, pipe),
            (
                vec3(-7.4, 4.30, -0.4),
                vec3(7.4, 4.30, -0.4),
                0.07,
                Color::new(0.18, 0.30, 0.38, 1.0),
            ),
        ] {
            self.pipe_b.cylinder_between(a, b, r, 8, c, false);
            for p in [a, b] {
                self.detail_b
                    .box_full(p, vec3(r * 5.0, 0.12, r * 5.0), dark);
            }
        }

        // Small wall stencils for the connecting halls.
        add_decal(
            &mut self.decals,
            vec3(-7.82, 2.20, 12.9),
            std::f32::consts::FRAC_PI_2,
            1.0,
            0.48,
            0,
        );
        add_decal(
            &mut self.decals,
            vec3(7.82, 2.20, 12.9),
            -std::f32::consts::FRAC_PI_2,
            1.0,
            0.48,
            2,
        );
    }

    fn starbug_nose(
        &mut self,
        base: Vec3,
        green: Color,
        green_dark: Color,
        amber: Color,
        cold: Color,
    ) {
        // Rounded green nose built from scaled spheres, then a dark canopy.
        let mut hull = MeshBuilder::new();
        hull.sphere_smooth(Vec3::ZERO, 1.0, 18, 12, green, false);
        let mat = Mat4::from_translation(base + vec3(0.0, 2.05, 0.0))
            * Mat4::from_scale(vec3(2.35, 1.35, 1.85));
        self.detail_b.append(&hull, mat);
        let mut canopy = MeshBuilder::new();
        canopy.sphere_sector_smooth(
            Vec3::ZERO,
            1.0,
            16,
            5,
            0.35,
            1.55,
            Color::new(0.08, 0.20, 0.18, 1.0),
            false,
        );
        let canopy_mat = Mat4::from_translation(base + vec3(0.0, 2.30, -1.42))
            * Mat4::from_scale(vec3(1.55, 0.72, 0.58));
        self.detail_b.append(&canopy, canopy_mat);

        // Canopy glazing, angled inward around the nose.
        for (x, yaw, w) in [
            (0.0f32, std::f32::consts::PI, 1.55f32),
            (-1.10, std::f32::consts::PI - 0.38, 0.75),
            (1.10, std::f32::consts::PI + 0.38, 0.75),
        ] {
            let facing = vec3(yaw.sin(), 0.0, yaw.cos());
            emissive_panel(
                &mut self.emissive,
                base + vec3(x, 2.33, -1.85) + facing * 0.14,
                yaw,
                w,
                0.46,
                Color::new(0.10, 0.34, 0.34, 1.0),
            );
        }
        // Brow and side trim.
        self.detail_b
            .box_full(base + vec3(0.0, 2.62, -1.30), vec3(2.70, 0.14, 0.18), amber);
        for x in [-1.7f32, 1.7] {
            self.detail_b.box_full(
                base + vec3(x, 1.90, -0.45),
                vec3(0.12, 0.50, 2.3),
                green_dark,
            );
        }
        // Sturdy loading cradle.
        for z in [-1.25f32, 0.95] {
            self.detail_b.box_full(
                base + vec3(0.0, 0.34, z),
                vec3(4.9, 0.22, 0.28),
                Color::new(0.18, 0.19, 0.17, 1.0),
            );
            for x in [-2.05f32, 2.05] {
                self.detail_b
                    .box_full(base + vec3(x, 0.18, z), vec3(0.32, 0.36, 0.42), amber);
            }
        }
        for x in [-1.25f32, 1.25] {
            self.detail_b.box_full(
                base + vec3(x, 0.58, -0.15),
                vec3(0.18, 1.05, 3.1),
                green_dark,
            );
        }
        add_decal(
            &mut self.decals,
            base + vec3(2.28, 1.90, -0.55),
            std::f32::consts::FRAC_PI_2,
            1.65,
            0.68,
            1,
        );
        add_decal(
            &mut self.decals,
            base + vec3(-2.28, 1.90, -0.55),
            -std::f32::consts::FRAC_PI_2,
            1.10,
            0.50,
            0,
        );
        // Cold landing lamp under the nose.
        self.emissive
            .box_full(base + vec3(0.0, 0.72, -1.78), vec3(0.62, 0.06, 0.14), cold);
        self.glows.push(Glow {
            pos: base + vec3(0.0, 0.55, -1.95),
            size: 0.9,
            color: Color::new(0.30, 0.62, 0.72, 0.10),
            phase: 0.8,
            pulse: 0.20,
        });
        self.obstacles.push(Aabb::from_center_size(
            base + vec3(0.0, 1.6, 0.0),
            vec3(4.9, 3.2, 3.8),
        ));
    }

    fn bunk_bed(&mut self, center: Vec3, yaw: f32, frame: Color, mattress: Color, blanket: Color) {
        add_bunk_bed(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            &mut self.obstacles,
            center,
            yaw,
            frame,
            mattress,
            blanket,
        );
    }

    fn washer(
        &mut self,
        center: Vec3,
        yaw: f32,
        body: Color,
        steel: Color,
        dark: Color,
        glow: Color,
        phase: f32,
    ) {
        add_washer(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            &mut self.obstacles,
            center,
            yaw,
            body,
            steel,
            dark,
            glow,
            phase,
        );
    }

    fn galley_counter(&mut self, center: Vec3, yaw: f32, length: f32, steel: Color, dark: Color) {
        add_galley_counter(
            &mut self.detail_b,
            &mut self.obstacles,
            center,
            yaw,
            length,
            steel,
            dark,
        );
    }

    fn vat(&mut self, center: Vec3, radius: f32, height: f32, fire: Color, phase: f32) {
        add_vat(
            &mut self.detail_b,
            &mut self.emissive,
            &mut self.glows,
            center,
            radius,
            height,
            fire,
            phase,
        );
    }

    fn laundry_basket(&mut self, center: Vec3, size: Vec3) {
        let dark = Color::new(0.12, 0.15, 0.16, 1.0);
        self.detail_b.box_full(
            center + Vec3::Y * (size.y * 0.5),
            vec3(size.x, size.y * 0.12, size.z),
            dark,
        );
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.detail_b.box_full(
                center + vec3(sx * size.x * 0.44, size.y * 0.5, sz * size.z * 0.44),
                vec3(0.07, size.y, 0.07),
                Color::new(0.32, 0.34, 0.31, 1.0),
            );
        }
        for i in 0..4 {
            let p = center
                + vec3(
                    (i as f32 - 1.5) * 0.18,
                    size.y * 0.62,
                    (i % 2) as f32 * 0.12 - 0.06,
                );
            let c = if i % 2 == 0 {
                Color::new(0.48, 0.18, 0.14, 1.0)
            } else {
                Color::new(0.22, 0.30, 0.34, 1.0)
            };
            self.detail_b.sphere(p, 0.15, 8, 5, c, false);
        }
        self.obstacles.push(Aabb::from_center_size(
            center + Vec3::Y * (size.y * 0.5),
            vec3(size.x, size.y, size.z),
        ));
    }

    fn floor_vent(&mut self, p: Vec3) {
        self.detail_b.box_full(
            p + Vec3::Y * 0.02,
            vec3(1.1, 0.025, 1.1),
            Color::new(0.05, 0.06, 0.06, 1.0),
        );
        for i in 0..4 {
            self.detail_b.box_full(
                p + vec3(-0.4 + i as f32 * 0.26, 0.02, 0.0),
                vec3(0.08, 0.02, 1.0),
                Color::new(0.20, 0.22, 0.22, 1.0),
            );
        }
    }

    fn holly_hologram(&mut self, base: Vec3, offset: Vec3, color: Color) {
        let center = base + offset + Vec3::Y * 1.32;
        self.detail_b.cylinder_between(
            base,
            base + Vec3::Y * 0.12,
            0.28,
            10,
            Color::new(0.09, 0.12, 0.15, 1.0),
            false,
        );
        self.emissive.cylinder_between(
            base + Vec3::Y * 0.12,
            center - Vec3::Y * 0.52,
            0.045,
            8,
            Color::new(color.r, color.g, color.b, 1.0),
            true,
        );
        for (y, r) in [(0.18f32, 0.58f32), (0.36, 0.42), (0.54, 0.62)] {
            add_ring(
                &mut self.emissive,
                base + Vec3::Y * (0.62 + y),
                r,
                0.018,
                18,
                color,
                true,
            );
        }
        self.emissive
            .sphere_smooth(center + vec3(0.0, 0.10, 0.0), 0.22, 12, 8, color, true);
        self.emissive.sphere_smooth(
            center + vec3(0.0, 0.10, 0.0),
            0.10,
            8,
            6,
            Color::new(0.85, 0.96, 1.0, 1.0),
            true,
        );
        self.glows.push(Glow {
            pos: center,
            size: 1.6,
            color: Color::new(color.r, color.g, color.b, 0.13),
            phase: base.x * 0.7 + base.z,
            pulse: 0.24,
        });
    }

    fn reactor(&mut self, base: Vec3, orange: Color, amber: Color) {
        let dark = Color::new(0.07, 0.08, 0.09, 1.0);
        let steel = steel();
        self.detail_b
            .cylinder_between(base, base + Vec3::Y * 0.35, 1.55, 20, dark, false);
        self.detail_b.cylinder_between(
            base + Vec3::Y * 0.35,
            base + Vec3::Y * 0.55,
            1.35,
            20,
            steel,
            false,
        );
        self.emissive.cylinder_between(
            base + Vec3::Y * 0.56,
            base + Vec3::Y * 3.45,
            0.58,
            18,
            orange,
            true,
        );
        for y in [0.72f32, 1.42, 2.12, 2.82, 3.38] {
            self.detail_b.cylinder_between(
                base + Vec3::Y * y,
                base + Vec3::Y * (y + 0.16),
                1.14,
                18,
                steel,
                false,
            );
            self.emissive.cylinder_between(
                base + Vec3::Y * (y + 0.02),
                base + Vec3::Y * (y + 0.06),
                1.16,
                18,
                amber,
                true,
            );
        }
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.4;
            let p = base + vec3(a.cos() * 1.10, 0.0, a.sin() * 1.10);
            self.detail_b
                .cylinder_between(p, p + Vec3::Y * 3.60, 0.16, 8, dark, false);
        }
        self.detail_b.cylinder_between(
            base + Vec3::Y * 3.55,
            base + Vec3::Y * 3.85,
            1.25,
            18,
            steel,
            false,
        );
        self.pipe_b.cylinder_between(
            base + vec3(1.2, 3.2, 0.0),
            base + vec3(4.6, 3.2, 0.0),
            0.22,
            10,
            Color::new(0.40, 0.16, 0.08, 1.0),
            false,
        );
        self.pipe_b.cylinder_between(
            base + vec3(-1.2, 2.7, 0.0),
            base + vec3(-4.9, 2.7, 0.0),
            0.18,
            10,
            Color::new(0.24, 0.30, 0.20, 1.0),
            false,
        );
        for y in [0.9f32, 1.8, 2.7] {
            self.glows.push(Glow {
                pos: base + Vec3::Y * y,
                size: 2.3,
                color: Color::new(1.0, 0.26, 0.04, 0.11),
                phase: y * 1.7,
                pulse: 0.30,
            });
        }
        self.obstacles.push(Aabb::from_center_size(
            base + Vec3::Y * 1.7,
            vec3(3.4, 3.4, 3.4),
        ));
    }

    fn reality_door(
        &mut self,
        base: Vec3,
        steel: Color,
        dark: Color,
        red: Color,
        blue: Color,
        amber: Color,
    ) {
        let z = base.z;
        let frame = Color::new(0.18, 0.19, 0.18, 1.0);
        // Heavy lift frame.
        for x in [-2.95f32, 2.95] {
            self.detail_b
                .box_full(vec3(x, 2.25, z + 0.08), vec3(0.45, 4.5, 0.55), frame);
            self.detail_a.cylinder_between(
                vec3(x, 0.15, z + 0.20),
                vec3(x, 4.30, z + 0.20),
                0.07,
                6,
                steel,
                false,
            );
        }
        self.detail_b
            .box_full(vec3(0.0, 4.05, z + 0.08), vec3(6.35, 0.55, 0.60), frame);
        self.detail_b
            .box_full(vec3(0.0, 3.55, z + 0.08), vec3(5.85, 0.18, 0.62), steel);
        // Two lift leaves with a hot seam.
        for side in [-1.0f32, 1.0] {
            let cx = side * 1.18;
            self.detail_b.box_full(
                vec3(cx, 1.68, z + 0.12),
                vec3(2.30, 3.35, 0.18),
                Color::new(0.15, 0.17, 0.19, 1.0),
            );
            self.detail_a
                .box_full(vec3(cx, 0.28, z + 0.22), vec3(2.30, 0.30, 0.06), amber);
            for y in [0.75f32, 1.65, 2.55] {
                self.detail_b.box_full(
                    vec3(cx, y, z + 0.23),
                    vec3(2.05, 0.06, 0.03),
                    Color::new(0.30, 0.31, 0.30, 1.0),
                );
            }
            self.obstacles.push(Aabb::from_center_size(
                vec3(cx, 1.68, z + 0.12),
                vec3(2.30, 3.35, 0.30),
            ));
        }
        self.emissive.box_full(
            vec3(0.0, 1.70, z + 0.23),
            vec3(0.035, 3.30, 0.03),
            Color::new(0.40, 0.80, 0.92, 1.0),
        );
        // Holo-screen above the lift.
        let screen = vec3(0.0, 4.08, z + 0.39);
        self.detail_b
            .box_full(vec3(0.0, 4.08, z + 0.34), vec3(4.80, 1.24, 0.10), dark);
        textured_panel(
            &mut self.reality,
            screen,
            0.0,
            4.45,
            0.98,
            1.0,
            1.0,
            pal::WHITE,
            true,
        );
        // Locked state hardware; the game beacon can brighten the release lamp.
        self.detail_b.box_full(
            vec3(0.0, 2.95, z + 0.26),
            vec3(4.35, 0.26, 0.14),
            Color::new(0.34, 0.07, 0.05, 1.0),
        );
        for x in [-1.35f32, 0.0, 1.35] {
            self.emissive
                .box_full(vec3(x, 2.95, z + 0.34), vec3(0.22, 0.12, 0.03), red);
        }
        self.emissive.box_full(
            vec3(2.42, 1.25, z + 0.35),
            vec3(0.34, 0.55, 0.04),
            Color::new(0.10, 0.62, 0.24, 1.0),
        );
        self.emissive
            .box_full(vec3(-2.42, 1.25, z + 0.35), vec3(0.26, 0.16, 0.04), blue);
        // Central lock wheel.
        self.detail_b.cylinder_between(
            vec3(0.0, 1.55, z + 0.28),
            vec3(0.0, 1.55, z + 0.44),
            0.42,
            16,
            steel,
            false,
        );
        for i in 0..4 {
            let a = i as f32 * std::f32::consts::FRAC_PI_2 + 0.45;
            self.detail_b.box_full(
                vec3(a.cos() * 0.20, 1.55 + a.sin() * 0.20, z + 0.45),
                vec3(0.22, 0.06, 0.05),
                steel,
            );
        }
        // Lift cage rails and top machinery.
        for x in [-2.35f32, 2.35] {
            self.detail_a
                .box_full(vec3(x, 4.30, z - 1.05), vec3(0.10, 0.16, 2.4), steel);
        }
        self.detail_a.cylinder_between(
            vec3(-2.9, 4.42, z - 0.4),
            vec3(2.9, 4.42, z - 0.4),
            0.055,
            6,
            steel,
            false,
        );
        self.detail_a.box_full(
            vec3(0.0, 4.45, z - 0.45),
            vec3(1.1, 0.36, 0.55),
            Color::new(0.12, 0.13, 0.13, 1.0),
        );
        // Floor guide strips and threshold glow.
        for x in [-2.45f32, 2.45] {
            self.emissive.box_full(
                vec3(x, 0.03, z + 0.35),
                vec3(0.08, 0.03, 1.2),
                Color::new(0.24, 0.58, 0.82, 1.0),
            );
        }
        self.emissive.box_full(
            vec3(0.0, 0.025, z + 0.48),
            vec3(4.4, 0.02, 0.10),
            Color::new(0.26, 0.62, 0.88, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(0.0, 4.05, z + 0.60),
            size: 2.0,
            color: Color::new(0.20, 0.62, 0.86, 0.14),
            phase: 1.4,
            pulse: 0.34,
        });
        self.glows.push(Glow {
            pos: vec3(0.0, 2.95, z + 0.55),
            size: 1.1,
            color: Color::new(0.95, 0.10, 0.05, 0.12),
            phase: 0.7,
            pulse: 0.26,
        });
        add_decal(
            &mut self.decals,
            vec3(-4.20, 2.40, z + 0.20),
            0.0,
            1.15,
            0.58,
            11,
        );
    }
}

/// Slab ray/AABB test. Returns the nearest forward hit distance.
pub fn ray_aabb(origin: Vec3, dir: Vec3, aabb: &Aabb) -> Option<f32> {
    let mut tmin = 0.0f32;
    let mut tmax = f32::INFINITY;
    for axis in 0..3 {
        let o = match axis {
            0 => origin.x,
            1 => origin.y,
            _ => origin.z,
        };
        let d = match axis {
            0 => dir.x,
            1 => dir.y,
            _ => dir.z,
        };
        let (mn, mx) = match axis {
            0 => (aabb.min.x, aabb.max.x),
            1 => (aabb.min.y, aabb.max.y),
            _ => (aabb.min.z, aabb.max.z),
        };
        if d.abs() < 1e-8 {
            if o < mn || o > mx {
                return None;
            }
        } else {
            let mut t1 = (mn - o) / d;
            let mut t2 = (mx - o) / d;
            if t1 > t2 {
                std::mem::swap(&mut t1, &mut t2);
            }
            tmin = tmin.max(t1);
            tmax = tmax.min(t2);
            if tmin > tmax {
                return None;
            }
        }
    }
    if tmax < 0.0 {
        None
    } else {
        Some(tmin.max(0.0))
    }
}

fn steel() -> Color {
    Color::new(0.30, 0.31, 0.29, 1.0)
}

/// A horizontal floor quad with world-space UVs, used for the Diesel Decks
/// room-specific floor materials.
fn floor_rect(
    builder: &mut MeshBuilder,
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    y: f32,
    uv_scale: f32,
    color: Color,
) {
    let u = (x1 - x0).abs() * uv_scale;
    let v = (z1 - z0).abs() * uv_scale;
    builder.quad(
        [
            vec3(x0, y, z0),
            vec3(x0, y, z1),
            vec3(x1, y, z1),
            vec3(x1, y, z0),
        ],
        [vec2(0.0, 0.0), vec2(0.0, v), vec2(u, v), vec2(u, 0.0)],
        color,
        false,
    );
}

/// A downward-facing ceiling quad with world-space UVs.
fn ceiling_rect(
    builder: &mut MeshBuilder,
    x0: f32,
    z0: f32,
    x1: f32,
    z1: f32,
    y: f32,
    uv_scale: f32,
    color: Color,
) {
    let u = (x1 - x0).abs() * uv_scale;
    let v = (z1 - z0).abs() * uv_scale;
    builder.quad(
        [
            vec3(x0, y, z0),
            vec3(x1, y, z0),
            vec3(x1, y, z1),
            vec3(x0, y, z1),
        ],
        [vec2(0.0, 0.0), vec2(u, 0.0), vec2(u, v), vec2(0.0, v)],
        color,
        false,
    );
}

/// A wall-facing quad using a dedicated texture and repeat counts.
#[allow(clippy::too_many_arguments)]
fn textured_panel(
    builder: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    uv_x: f32,
    uv_y: f32,
    color: Color,
    emissive: bool,
) {
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    let half_w = right * (width * 0.5);
    let half_h = Vec3::Y * (height * 0.5);
    builder.quad(
        [
            center - half_w - half_h,
            center + half_w - half_h,
            center + half_w + half_h,
            center - half_w + half_h,
        ],
        [
            vec2(0.0, uv_y),
            vec2(uv_x, uv_y),
            vec2(uv_x, 0.0),
            vec2(0.0, 0.0),
        ],
        color,
        emissive,
    );
}

/// The Diesel Decks sign sheet is a 4x2 grid of 512x256 room banners.
fn diesel_sign_uv(cell: u8) -> [Vec2; 4] {
    let cell = cell.min(7) as f32;
    let u0 = (cell % 4.0) * 0.25;
    let v0 = (cell / 4.0).floor() * 0.5;
    let u1 = u0 + 0.25;
    let v1 = v0 + 0.5;
    [vec2(u0, v1), vec2(u1, v1), vec2(u1, v0), vec2(u0, v0)]
}

fn add_diesel_sign(
    builder: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    cell: u8,
) {
    panel_quad(
        builder,
        center,
        yaw,
        width,
        height,
        diesel_sign_uv(cell),
        pal::WHITE,
        false,
    );
}

/// Build a wall run along X with explicit door gaps. Wall segments collide;
/// lintels above the doorways do not, so a 2.9 m clear opening is preserved.
#[allow(clippy::too_many_arguments)]
fn wall_run_x(
    builder: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    x: f32,
    z0: f32,
    z1: f32,
    doors: &[(f32, f32)],
    height: f32,
    thickness: f32,
    color: Color,
) {
    let mut cursor = z0;
    for &(d0, d1) in doors {
        let d0 = d0.clamp(z0, z1);
        let d1 = d1.clamp(d0, z1);
        if d0 > cursor + 0.01 {
            solid_box(
                builder,
                obstacles,
                vec3(x, height * 0.5, (cursor + d0) * 0.5),
                vec3(thickness, height, d0 - cursor),
                color,
            );
        }
        if d1 > d0 + 0.01 && height > DIESEL_DOOR_H {
            builder.box_full(
                vec3(x, (DIESEL_DOOR_H + height) * 0.5, (d0 + d1) * 0.5),
                vec3(thickness, height - DIESEL_DOOR_H, d1 - d0),
                color,
            );
        }
        cursor = cursor.max(d1);
    }
    if z1 > cursor + 0.01 {
        solid_box(
            builder,
            obstacles,
            vec3(x, height * 0.5, (cursor + z1) * 0.5),
            vec3(thickness, height, z1 - cursor),
            color,
        );
    }
}

/// Build a wall run along Z with explicit door gaps.
#[allow(clippy::too_many_arguments)]
fn wall_run_z(
    builder: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    z: f32,
    x0: f32,
    x1: f32,
    doors: &[(f32, f32)],
    height: f32,
    thickness: f32,
    color: Color,
) {
    let mut cursor = x0;
    for &(d0, d1) in doors {
        let d0 = d0.clamp(x0, x1);
        let d1 = d1.clamp(d0, x1);
        if d0 > cursor + 0.01 {
            solid_box(
                builder,
                obstacles,
                vec3((cursor + d0) * 0.5, height * 0.5, z),
                vec3(d0 - cursor, height, thickness),
                color,
            );
        }
        if d1 > d0 + 0.01 && height > DIESEL_DOOR_H {
            builder.box_full(
                vec3((d0 + d1) * 0.5, (DIESEL_DOOR_H + height) * 0.5, z),
                vec3(d1 - d0, height - DIESEL_DOOR_H, thickness),
                color,
            );
        }
        cursor = cursor.max(d1);
    }
    if x1 > cursor + 0.01 {
        solid_box(
            builder,
            obstacles,
            vec3((cursor + x1) * 0.5, height * 0.5, z),
            vec3(x1 - cursor, height, thickness),
            color,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn door_trim_x(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    hazard_b: &mut MeshBuilder,
    x: f32,
    z0: f32,
    z1: f32,
    clear: f32,
    accent: Color,
) {
    for z in [z0, z1] {
        detail_b.box_full(
            vec3(x, clear * 0.5, z),
            vec3(0.46, clear, 0.12),
            Color::new(0.10, 0.11, 0.11, 1.0),
        );
        emissive_b.box_full(
            vec3(x, clear * 0.5 + 0.10, z),
            vec3(0.40, 0.04, 0.05),
            accent,
        );
    }
    emissive_b.box_full(
        vec3(x, clear - 0.06, (z0 + z1) * 0.5),
        vec3(0.42, 0.035, 0.035),
        accent,
    );
    floor_rect(hazard_b, x - 0.24, z0, x + 0.24, z1, 0.016, 1.7, pal::WHITE);
}

#[allow(clippy::too_many_arguments)]
fn door_trim_z(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    hazard_b: &mut MeshBuilder,
    z: f32,
    x0: f32,
    x1: f32,
    clear: f32,
    accent: Color,
) {
    for x in [x0, x1] {
        detail_b.box_full(
            vec3(x, clear * 0.5, z),
            vec3(0.12, clear, 0.46),
            Color::new(0.10, 0.11, 0.11, 1.0),
        );
        emissive_b.box_full(
            vec3(x, clear * 0.5 + 0.10, z),
            vec3(0.05, 0.04, 0.40),
            accent,
        );
    }
    emissive_b.box_full(
        vec3((x0 + x1) * 0.5, clear - 0.06, z),
        vec3(0.035, 0.035, 0.42),
        accent,
    );
    floor_rect(hazard_b, x0, z - 0.24, x1, z + 0.24, 0.016, 1.7, pal::WHITE);
}

fn place_crate(
    crates: &mut Vec<CrateInstance>,
    obstacles: &mut Vec<Aabb>,
    pos: Vec3,
    size: Vec3,
    model: u8,
) {
    obstacles.push(Aabb {
        min: vec3(pos.x - size.x * 0.5, 0.0, pos.z - size.z * 0.5),
        max: vec3(pos.x + size.x * 0.5, pos.y + size.y, pos.z + size.z * 0.5),
    });
    crates.push(CrateInstance { model, pos, size });
}

fn add_fuse_pedestal(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    glows: &mut Vec<Glow>,
    base: Vec3,
    accent: Color,
    phase: f32,
) {
    let dark = Color::new(0.08, 0.09, 0.09, 1.0);
    detail_b.cylinder_between(
        base + Vec3::Y * 0.01,
        base + Vec3::Y * 0.12,
        0.30,
        12,
        dark,
        false,
    );
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::TAU / 3.0;
        let p = base + vec3(a.cos() * 0.18, 0.0, a.sin() * 0.18);
        detail_b.cylinder_between(
            p + Vec3::Y * 0.10,
            base + Vec3::Y * 0.80,
            0.025,
            5,
            steel(),
            false,
        );
    }
    detail_b.cylinder_between(
        base + Vec3::Y * 0.78,
        base + Vec3::Y * 0.86,
        0.27,
        14,
        Color::new(0.16, 0.17, 0.16, 1.0),
        false,
    );
    emissive_b.cylinder_between(
        base + Vec3::Y * 0.86,
        base + Vec3::Y * 1.30,
        0.11,
        12,
        accent,
        true,
    );
    emissive_b.cylinder_between(
        base + Vec3::Y * 1.02,
        base + Vec3::Y * 1.07,
        0.145,
        12,
        Color::new(1.0, 0.96, 0.76, 1.0),
        true,
    );
    detail_b.cylinder_between(
        base + Vec3::Y * 1.30,
        base + Vec3::Y * 1.38,
        0.17,
        12,
        dark,
        false,
    );
    emissive_b.cylinder_between(
        base + Vec3::Y * 0.014,
        base + Vec3::Y * 0.032,
        0.44,
        24,
        accent,
        true,
    );
    glows.push(Glow {
        pos: base + Vec3::Y * 1.10,
        size: 0.95,
        color: Color::new(accent.r, accent.g, accent.b, 0.12),
        phase,
        pulse: 0.24,
    });
}

#[allow(clippy::too_many_arguments)]
fn add_poster_frame(
    detail_b: &mut MeshBuilder,
    decal_b: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    cell: u8,
    frame: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(center, vec3(width + 0.12, height + 0.12, 0.05), rot, frame);
    add_decal(decal_b, center + facing * 0.035, yaw, width, height, cell);
}

/// A strapped cargo net panel.
fn add_cargo_net(
    detail_b: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    rope: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    for y in [-height * 0.5, height * 0.5] {
        detail_b.box_rot(center + Vec3::Y * y, vec3(width, 0.07, 0.05), rot, rope);
    }
    for x in [-width * 0.5, width * 0.5] {
        detail_b.box_rot(center + right * x, vec3(0.07, height, 0.05), rot, rope);
    }
    for i in 0..5 {
        let u = (i as f32 / 4.0 - 0.5) * width * 0.92;
        detail_b.box_rot(
            center + right * u,
            vec3(0.028, height * 0.94, 0.025),
            rot,
            rope,
        );
    }
    for i in 0..4 {
        let v = (i as f32 / 3.0 - 0.5) * height * 0.90;
        detail_b.box_rot(
            center + Vec3::Y * v,
            vec3(width * 0.94, 0.028, 0.025),
            rot,
            rope,
        );
    }
}

fn add_work_lamp(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    glows: &mut Vec<Glow>,
    pos: Vec3,
    color: Color,
    phase: f32,
) {
    detail_b.cylinder_between(pos, pos + Vec3::Y * 0.22, 0.035, 5, steel(), false);
    detail_b.box_full(
        pos + Vec3::Y * 0.04,
        vec3(0.36, 0.10, 0.36),
        Color::new(0.14, 0.15, 0.14, 1.0),
    );
    emissive_b.box_full(pos - Vec3::Y * 0.025, vec3(0.46, 0.025, 0.46), color);
    glows.push(Glow {
        pos: pos - Vec3::Y * 0.20,
        size: 1.0,
        color: Color::new(color.r, color.g, color.b, 0.11),
        phase,
        pulse: 0.14,
    });
}

#[allow(clippy::too_many_arguments)]
fn add_bench(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    width: f32,
    depth: f32,
    seat: Color,
    frame: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    detail_b.box_rot(center + Vec3::Y * 0.45, vec3(width, 0.14, depth), rot, seat);
    detail_b.box_rot(
        center - facing * (depth * 0.46) + Vec3::Y * 0.79,
        vec3(width, 0.55, 0.10),
        rot,
        seat,
    );
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            detail_b.box_rot(
                center
                    + right * (sx * (width * 0.5 - 0.10))
                    + facing * (sz * (depth * 0.5 - 0.10))
                    + Vec3::Y * 0.22,
                vec3(0.08, 0.44, 0.08),
                rot,
                frame,
            );
        }
    }
    let ex = width * 0.5 * yaw.cos().abs() + depth * 0.5 * yaw.sin().abs() + 0.04;
    let ez = width * 0.5 * yaw.sin().abs() + depth * 0.5 * yaw.cos().abs() + 0.04;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, 0.86, center.z + ez),
    });
}

#[allow(clippy::too_many_arguments)]
fn add_bunk_bed(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    glows: &mut Vec<Glow>,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    frame: Color,
    mattress: Color,
    blanket: Color,
) {
    let width = 2.20f32;
    let depth = 0.98f32;
    let height = 2.24f32;
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    let p = |x: f32, y: f32, z: f32| center + right * x + Vec3::Y * y + facing * z;
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            detail_b.box_rot(
                p(
                    sx * (width * 0.5 - 0.05),
                    height * 0.5,
                    sz * (depth * 0.5 - 0.05),
                ),
                vec3(0.09, height, 0.09),
                rot,
                frame,
            );
        }
    }
    for sz in [-1.0f32, 1.0] {
        for y in [0.40f32, 0.58, 1.54, 1.72] {
            detail_b.box_rot(
                p(0.0, y, sz * (depth * 0.5 - 0.05)),
                vec3(width - 0.12, 0.10, 0.08),
                rot,
                frame,
            );
        }
    }
    for (y, b) in [(0.64f32, 0.70f32), (1.78, 1.84)] {
        detail_b.box_rot(
            p(0.0, y, 0.0),
            vec3(width - 0.20, 0.16, depth - 0.14),
            rot,
            mattress,
        );
        detail_b.box_rot(
            p(0.10, b, 0.02),
            vec3(width - 0.42, 0.07, depth - 0.20),
            rot,
            blanket,
        );
        for hx in [-0.62f32, 0.38] {
            detail_b.box_rot(
                p(hx, y + 0.10, -0.10),
                vec3(0.58, 0.10, depth - 0.34),
                rot,
                Color::new(0.55, 0.55, 0.47, 1.0),
            );
        }
    }
    // Guard rail above the top bunk.
    detail_b.box_rot(
        p(0.0, 2.03, depth * 0.5 - 0.05),
        vec3(width - 0.30, 0.05, 0.05),
        rot,
        frame,
    );
    // Ladder at the head end.
    for z in [-0.22f32, 0.22] {
        detail_b.box_rot(
            p(width * 0.5 + 0.02, 1.05, z),
            vec3(0.055, 1.95, 0.055),
            rot,
            frame,
        );
    }
    for i in 0..4 {
        detail_b.box_rot(
            p(width * 0.5 + 0.02, 0.28 + i as f32 * 0.46, 0.0),
            vec3(0.05, 0.045, 0.48),
            rot,
            frame,
        );
    }
    emissive_b.box_rot(
        p(-width * 0.5 + 0.22, 2.04, 0.0),
        vec3(0.20, 0.035, 0.10),
        rot,
        Color::new(1.0, 0.60, 0.22, 1.0),
    );
    glows.push(Glow {
        pos: p(-width * 0.5 + 0.22, 1.92, 0.0),
        size: 0.55,
        color: Color::new(1.0, 0.46, 0.12, 0.08),
        phase: center.z,
        pulse: 0.12,
    });
    let ex = width * 0.5 * yaw.cos().abs() + depth * 0.5 * yaw.sin().abs() + 0.05;
    let ez = width * 0.5 * yaw.sin().abs() + depth * 0.5 * yaw.cos().abs() + 0.05;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, height, center.z + ez),
    });
}

#[allow(clippy::too_many_arguments)]
fn add_washer(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    glows: &mut Vec<Glow>,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    body: Color,
    steel: Color,
    dark: Color,
    glow: Color,
    phase: f32,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(center + Vec3::Y * 0.68, vec3(1.05, 1.25, 0.95), rot, body);
    detail_b.box_rot(center + Vec3::Y * 1.34, vec3(1.12, 0.08, 1.02), rot, dark);
    detail_b.box_rot(center + Vec3::Y * 0.09, vec3(1.00, 0.16, 0.90), rot, dark);
    let face = center + facing * 0.49 + Vec3::Y * 0.80;
    detail_b.cylinder_between(
        face - facing * 0.02,
        face + facing * 0.05,
        0.39,
        16,
        dark,
        false,
    );
    emissive_b.cylinder_between(
        face + facing * 0.051,
        face + facing * 0.065,
        0.325,
        16,
        glow,
        true,
    );
    detail_b.cylinder_between(
        face + facing * 0.066,
        face + facing * 0.075,
        0.275,
        16,
        Color::new(0.04, 0.09, 0.11, 1.0),
        false,
    );
    for i in 0..3 {
        let a = i as f32 * std::f32::consts::TAU / 3.0 + phase;
        let off = vec3(a.cos() * 0.18, a.sin() * 0.18, 0.0);
        let off = rot * off;
        detail_b.box_rot(
            face + facing * 0.080 + off,
            vec3(0.36, 0.035, 0.025),
            rot * Quat::from_rotation_z(a),
            body,
        );
    }
    // Control panel.
    detail_b.box_rot(
        center + facing * 0.50 + Vec3::Y * 1.20,
        vec3(0.44, 0.20, 0.05),
        rot,
        dark,
    );
    for i in 0..3 {
        emissive_b.box_rot(
            center
                + facing * 0.53
                + Vec3::Y * 1.20
                + rot.mul_vec3(vec3((i as f32 - 1.0) * 0.12, 0.0, 0.0)),
            vec3(0.045, 0.045, 0.02),
            rot,
            if i == 1 {
                glow
            } else {
                Color::new(0.35, 0.32, 0.22, 1.0)
            },
        );
    }
    detail_b.box_rot(
        center + facing * 0.52 + Vec3::Y * 1.39,
        vec3(0.50, 0.06, 0.28),
        rot,
        Color::new(0.24, 0.26, 0.24, 1.0),
    );
    glows.push(Glow {
        pos: face + facing * 0.16,
        size: 0.55,
        color: Color::new(glow.r, glow.g, glow.b, 0.10),
        phase,
        pulse: 0.22,
    });
    let ex = 1.05 * 0.5 * yaw.cos().abs() + 0.95 * 0.5 * yaw.sin().abs() + 0.04;
    let ez = 1.05 * 0.5 * yaw.sin().abs() + 0.95 * 0.5 * yaw.cos().abs() + 0.04;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, 1.42, center.z + ez),
    });
    let _ = steel;
}

#[allow(clippy::too_many_arguments)]
fn add_galley_counter(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    length: f32,
    steel: Color,
    dark: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    detail_b.box_rot(
        center + Vec3::Y * 0.46,
        vec3(length, 0.88, 0.90),
        rot,
        Color::new(0.18, 0.19, 0.18, 1.0),
    );
    detail_b.box_rot(
        center + Vec3::Y * 0.94,
        vec3(length + 0.14, 0.08, 1.02),
        rot,
        steel,
    );
    detail_b.box_rot(center + Vec3::Y * 0.10, vec3(length, 0.18, 0.96), rot, dark);
    for i in 0..6 {
        let u = (i as f32 / 5.0 - 0.5) * length * 0.92;
        detail_b.box_rot(
            center + facing * 0.47 + right * u + Vec3::Y * 0.58,
            vec3(0.035, 0.50, 0.03),
            rot,
            dark,
        );
    }
    for i in 0..3 {
        detail_b.box_rot(
            center + facing * 0.455 + Vec3::Y * (0.42 + i as f32 * 0.20),
            vec3(length * 0.55, 0.035, 0.03),
            rot,
            Color::new(0.26, 0.27, 0.25, 1.0),
        );
    }
    let ex = length * 0.5 * yaw.cos().abs() + 0.51 * yaw.sin().abs() + 0.04;
    let ez = length * 0.5 * yaw.sin().abs() + 0.51 * yaw.cos().abs() + 0.04;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, 1.02, center.z + ez),
    });
}

fn add_vat(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    glows: &mut Vec<Glow>,
    center: Vec3,
    radius: f32,
    height: f32,
    fire: Color,
    phase: f32,
) {
    let dark = Color::new(0.10, 0.11, 0.10, 1.0);
    detail_b.cylinder_between(
        center,
        center + Vec3::Y * height,
        radius,
        14,
        Color::new(0.36, 0.37, 0.34, 1.0),
        false,
    );
    detail_b.cylinder_between(
        center + Vec3::Y * (height - 0.04),
        center + Vec3::Y * (height + 0.06),
        radius * 1.10,
        14,
        dark,
        false,
    );
    emissive_b.cylinder_between(
        center + Vec3::Y * (height + 0.005),
        center + Vec3::Y * (height + 0.02),
        radius * 0.86,
        14,
        fire,
        true,
    );
    for i in 0..5 {
        let a = i as f32 * 1.7 + phase;
        let p = center
            + vec3(
                a.cos() * radius * 0.42,
                height + 0.04,
                a.sin() * radius * 0.40,
            );
        emissive_b.sphere(p, 0.055 + (i % 2) as f32 * 0.02, 7, 5, fire, true);
    }
    glows.push(Glow {
        pos: center + Vec3::Y * (height + 0.20),
        size: 0.85,
        color: Color::new(fire.r, fire.g, fire.b, 0.10),
        phase,
        pulse: 0.30,
    });
}

fn add_ring(
    builder: &mut MeshBuilder,
    center: Vec3,
    radius: f32,
    tube: f32,
    segments: usize,
    color: Color,
    emissive: bool,
) {
    let segments = segments.max(6);
    for i in 0..segments {
        let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
        let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
        let p0 = center + vec3(a0.cos() * radius, 0.0, a0.sin() * radius);
        let p1 = center + vec3(a1.cos() * radius, 0.0, a1.sin() * radius);
        builder.cylinder_between(p0, p1, tube, 4, color, emissive);
    }
}

/// Append a quad facing along `yaw` (0 = +Z, PI/2 = +X) with explicit UVs.
fn panel_quad(
    builder: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    uv: [Vec2; 4],
    color: Color,
    emissive: bool,
) {
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    let half_w = right * (width * 0.5);
    let half_h = Vec3::Y * (height * 0.5);
    builder.quad(
        [
            center - half_w - half_h,
            center + half_w - half_h,
            center + half_w + half_h,
            center - half_w + half_h,
        ],
        uv,
        color,
        emissive,
    );
}

/// A floor-anchored box that also registers a solid XZ collision box.
fn solid_box(
    builder: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    size: Vec3,
    color: Color,
) {
    builder.box_full(center, size, color);
    obstacles.push(Aabb {
        min: vec3(center.x - size.x * 0.5, 0.0, center.z - size.z * 0.5),
        max: vec3(
            center.x + size.x * 0.5,
            center.y + size.y * 0.5,
            center.z + size.z * 0.5,
        ),
    });
}

/// A small desk console with a raised emissive screen, desk lip and keyboard.
/// `yaw` is the direction the operator faces (0 = +Z, PI/2 = +X).
#[allow(clippy::too_many_arguments)]
fn add_console(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    glows: &mut Vec<Glow>,
    center: Vec3,
    yaw: f32,
    width: f32,
    depth: f32,
    screen: Color,
    accent: Color,
    steel: Color,
    dark: Color,
    phase: f32,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    let base_h = 0.82;
    // Plinth, body and desk top.
    detail_b.box_rot(
        center + Vec3::Y * 0.06,
        vec3(width + 0.12, 0.12, depth + 0.10),
        rot,
        dark,
    );
    detail_b.box_rot(
        center + Vec3::Y * (0.08 + base_h * 0.5),
        vec3(width, base_h, depth),
        rot,
        dark,
    );
    let desk_y = 0.08 + base_h + 0.045;
    detail_b.box_rot(
        center + Vec3::Y * desk_y,
        vec3(width + 0.16, 0.09, depth + 0.18),
        rot,
        steel,
    );
    // Side greebles and a front kick plate.
    for side in [-1.0f32, 1.0] {
        detail_b.box_rot(
            center + rot.mul_vec3(vec3(side * (width * 0.5 + 0.02), 0.36, -depth * 0.16)),
            vec3(0.10, 0.42, 0.28),
            rot,
            steel,
        );
    }
    detail_b.box_rot(
        center + facing * (depth * 0.5 + 0.055) + Vec3::Y * 0.24,
        vec3(width * 0.55, 0.20, 0.06),
        rot,
        dark,
    );
    // Screen housing at the rear, canted toward the operator.
    let rear = center - facing * (depth * 0.20);
    let screen_y = desk_y + 0.38;
    detail_b.box_rot(
        rear + Vec3::Y * screen_y + facing * 0.03,
        vec3(width * 0.88, 0.60, 0.13),
        rot,
        dark,
    );
    detail_b.box_rot(
        rear + Vec3::Y * (screen_y + 0.36),
        vec3(width * 0.94, 0.07, 0.20),
        rot,
        steel,
    );
    let face = rear + facing * 0.105 + Vec3::Y * (screen_y + 0.01);
    emissive_panel(emissive_b, face, yaw, width * 0.74, 0.38, screen);
    emissive_panel(
        emissive_b,
        face - Vec3::Y * 0.175,
        yaw,
        width * 0.48,
        0.035,
        accent,
    );
    // Keyboard slab with two rows of stubby keys.
    let kb_center = center + facing * (depth * 0.16) + Vec3::Y * (desk_y + 0.062);
    detail_b.box_rot(
        kb_center,
        vec3(width * 0.58, 0.035, depth * 0.38),
        rot,
        dark,
    );
    for row in 0..2 {
        for col in 0..6 {
            let local = vec3(
                (col as f32 - 2.5) * (width * 0.078),
                0.032,
                (row as f32 - 0.5) * depth * 0.15,
            );
            detail_b.box_rot(
                kb_center + rot.mul_vec3(local),
                vec3(0.045, 0.018, 0.036),
                rot,
                if (row + col) % 4 == 0 {
                    accent
                } else {
                    Color::new(0.30, 0.32, 0.30, 1.0)
                },
            );
        }
    }
    // Collision footprint, using the rotated XZ extents.
    let ex = width * 0.5 * yaw.cos().abs() + depth * 0.5 * yaw.sin().abs() + 0.08;
    let ez = width * 0.5 * yaw.sin().abs() + depth * 0.5 * yaw.cos().abs() + 0.08;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, 1.62, center.z + ez),
    });
    glows.push(Glow {
        pos: face + facing * 0.12,
        size: 0.44,
        color: Color::new(screen.r, screen.g, screen.b, 0.12),
        phase,
        pulse: 0.22,
    });
}

/// A two-door steel locker with seam, handles, vents and feet.
#[allow(clippy::too_many_arguments)]
fn add_locker(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    width: f32,
    depth: f32,
    height: f32,
    color: Color,
    dark: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(
        center + Vec3::Y * (height * 0.5),
        vec3(width, height, depth),
        rot,
        color,
    );
    let face = center + facing * (depth * 0.5 + 0.008) + Vec3::Y * (height * 0.5);
    detail_b.box_rot(face, vec3(width * 0.92, height * 0.90, 0.02), rot, dark);
    detail_b.box_rot(
        face + facing * 0.012,
        vec3(width * 0.78, height * 0.78, 0.012),
        rot,
        color,
    );
    detail_b.box_rot(
        face + facing * 0.022,
        vec3(0.028, height * 0.78, 0.012),
        rot,
        dark,
    );
    for side in [-1.0f32, 1.0] {
        detail_b.box_rot(
            face + facing * 0.035 + rot.mul_vec3(vec3(side * width * 0.17, -0.02, 0.0)),
            vec3(0.05, 0.16, 0.04),
            rot,
            dark,
        );
        detail_b.box_rot(
            center + rot.mul_vec3(vec3(side * width * 0.38, 0.05, 0.0)),
            vec3(0.12, 0.10, depth * 0.86),
            rot,
            dark,
        );
    }
    for i in 0..3 {
        detail_b.box_rot(
            face + facing * 0.03
                + Vec3::Y * (height * 0.34)
                + rot.mul_vec3(vec3((i as f32 - 1.0) * width * 0.20, 0.0, 0.0)),
            vec3(width * 0.10, 0.026, 0.02),
            rot,
            dark,
        );
    }
    let ex = width * 0.5 * yaw.cos().abs() + depth * 0.5 * yaw.sin().abs() + 0.04;
    let ez = width * 0.5 * yaw.sin().abs() + depth * 0.5 * yaw.cos().abs() + 0.04;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, height, center.z + ez),
    });
}

fn add_barrel(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    radius: f32,
    height: f32,
    body: Color,
    band: Color,
) {
    detail_b.cylinder_between(
        center + Vec3::Y * 0.03,
        center + Vec3::Y * (height - 0.03),
        radius,
        10,
        body,
        false,
    );
    for y in [0.16f32, height * 0.55, height - 0.16] {
        detail_b.cylinder_between(
            center + Vec3::Y * (y - 0.035),
            center + Vec3::Y * (y + 0.035),
            radius * 1.04,
            10,
            band,
            false,
        );
    }
    detail_b.cylinder_between(
        center + Vec3::Y * (height - 0.04),
        center + Vec3::Y * (height + 0.03),
        radius * 0.84,
        10,
        band,
        false,
    );
    obstacles.push(Aabb::from_center_size(
        center + Vec3::Y * (height * 0.5),
        vec3(radius * 2.0, height, radius * 2.0),
    ));
}

/// A wall-side cable spool on a steel A-frame.
fn add_cable_spool(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    steel: Color,
    cable: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let axis = rot.mul_vec3(Vec3::X);
    let hub = center + Vec3::Y * 0.64;
    detail_b.cylinder_between(hub - axis * 0.24, hub + axis * 0.24, 0.31, 10, cable, false);
    for side in [-1.0f32, 1.0] {
        let disc = hub + axis * (side * 0.31);
        detail_b.cylinder_between(
            disc - axis * 0.055,
            disc + axis * 0.055,
            0.52,
            12,
            steel,
            false,
        );
    }
    detail_b.cylinder_between(hub - axis * 0.43, hub + axis * 0.43, 0.06, 6, steel, false);
    for side in [-1.0f32, 1.0] {
        detail_b.box_rot(
            center + axis * (side * 0.36) + Vec3::Y * 0.32,
            vec3(0.12, 0.64, 0.12),
            rot,
            steel,
        );
    }
    obstacles.push(Aabb::from_center_size(
        center + Vec3::Y * 0.60,
        vec3(1.18, 1.20, 1.18),
    ));
}

/// A low tool cart with drawers, a top tray, a push handle and four castors.
fn add_tool_cart(
    detail_b: &mut MeshBuilder,
    obstacles: &mut Vec<Aabb>,
    center: Vec3,
    yaw: f32,
    steel: Color,
    dark: Color,
    accent: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(center + Vec3::Y * 0.62, vec3(1.05, 0.62, 0.60), rot, steel);
    detail_b.box_rot(center + Vec3::Y * 0.96, vec3(1.12, 0.06, 0.66), rot, dark);
    for i in 0..3 {
        detail_b.box_rot(
            center + facing * 0.315 + Vec3::Y * (0.42 + i as f32 * 0.18),
            vec3(0.86, 0.026, 0.02),
            rot,
            dark,
        );
    }
    detail_b.box_rot(
        center + facing * 0.335 + Vec3::Y * 0.80,
        vec3(0.22, 0.05, 0.04),
        rot,
        accent,
    );
    // Push handle.
    detail_b.cylinder_between(
        center - facing * 0.30 + Vec3::Y * 0.96,
        center - facing * 0.30 + Vec3::Y * 1.48,
        0.028,
        5,
        steel,
        false,
    );
    detail_b.cylinder_between(
        center - facing * 0.30 + Vec3::Y * 1.48,
        center - facing * 0.06 + Vec3::Y * 1.48,
        0.028,
        5,
        steel,
        false,
    );
    for sx in [-1.0f32, 1.0] {
        for sz in [-1.0f32, 1.0] {
            detail_b.box_rot(
                center + rot.mul_vec3(vec3(sx * 0.40, 0.20, sz * 0.22)),
                vec3(0.14, 0.32, 0.10),
                rot,
                dark,
            );
        }
    }
    let ex = 1.12 * 0.5 * yaw.cos().abs() + 0.70 * 0.5 * yaw.sin().abs() + 0.03;
    let ez = 1.12 * 0.5 * yaw.sin().abs() + 0.70 * 0.5 * yaw.cos().abs() + 0.03;
    obstacles.push(Aabb {
        min: vec3(center.x - ex, 0.0, center.z - ez),
        max: vec3(center.x + ex, 1.10, center.z + ez),
    });
}

/// A small wall-mounted extinguisher and bracket. Non-blocking.
fn add_extinguisher(detail_b: &mut MeshBuilder, center: Vec3, yaw: f32, body: Color, band: Color) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    let bottle = center + facing * 0.08;
    detail_b.box_rot(center + Vec3::Y * 1.30, vec3(0.24, 0.08, 0.14), rot, band);
    detail_b.cylinder_between(
        bottle + Vec3::Y * 0.68,
        bottle + Vec3::Y * 1.25,
        0.115,
        8,
        body,
        false,
    );
    detail_b.cylinder_between(
        bottle + Vec3::Y * 1.25,
        bottle + Vec3::Y * 1.36,
        0.055,
        6,
        band,
        false,
    );
    detail_b.cylinder_between(
        bottle + Vec3::Y * 1.30 + facing * 0.05,
        bottle + Vec3::Y * 1.05 + facing * 0.20,
        0.022,
        5,
        band,
        false,
    );
}

/// A recessed wall vent with louvre slats. Non-blocking.
fn add_wall_vent(
    detail_b: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    plate: Color,
    shadow: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(center, vec3(width, height, 0.05), rot, shadow);
    detail_b.box_rot(
        center + facing * 0.028,
        vec3(width * 0.92, height * 0.88, 0.02),
        rot,
        plate,
    );
    for i in 0..5 {
        detail_b.box_rot(
            center + facing * 0.045 + Vec3::Y * (-height * 0.34 + i as f32 * height * 0.17),
            vec3(width * 0.82, 0.035, 0.018),
            rot,
            shadow,
        );
    }
}

/// A wall junction box with a status lamp and short conduit stubs.
#[allow(clippy::too_many_arguments)]
fn add_junction_box(
    detail_b: &mut MeshBuilder,
    emissive_b: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    depth: f32,
    steel: Color,
    dark: Color,
    lamp: Color,
) {
    let rot = Quat::from_rotation_y(yaw);
    let facing = vec3(yaw.sin(), 0.0, yaw.cos());
    detail_b.box_rot(center, vec3(width, height, depth), rot, steel);
    detail_b.box_rot(
        center + facing * (depth * 0.5 + 0.008),
        vec3(width * 0.86, height * 0.80, 0.02),
        rot,
        dark,
    );
    detail_b.box_rot(
        center + facing * (depth * 0.5 + 0.02),
        vec3(0.035, height * 0.78, 0.015),
        rot,
        steel,
    );
    emissive_panel(
        emissive_b,
        center + facing * (depth * 0.5 + 0.035) + Vec3::Y * (height * 0.22),
        yaw,
        0.055,
        0.055,
        lamp,
    );
    detail_b.cylinder_between(
        center + Vec3::Y * (height * 0.5) - facing * 0.02,
        center + Vec3::Y * (height * 0.5 + 0.34) - facing * 0.02,
        0.035,
        5,
        dark,
        false,
    );
    detail_b.cylinder_between(
        center - Vec3::Y * (height * 0.5) - facing * 0.02,
        center - Vec3::Y * (height * 0.5 + 0.26) - facing * 0.02,
        0.035,
        5,
        dark,
        false,
    );
}

/// A sagging overhead cable bundle between two clamp points.
fn add_cable_run(
    detail_b: &mut MeshBuilder,
    a: Vec3,
    b: Vec3,
    sag: f32,
    radius: f32,
    color: Color,
) {
    let mid = (a + b) * 0.5 - Vec3::Y * sag;
    detail_b.cylinder_between(a, mid, radius, 6, color, false);
    detail_b.cylinder_between(mid, b, radius, 6, color, false);
    for p in [a, b] {
        detail_b.box_full(p, vec3(radius * 4.0, 0.10, radius * 4.0), color);
    }
}

/// Map a decal-sheet cell (0..16, row-major) to a UV quad for `panel_quad`.
fn decal_uv(cell: u8) -> [Vec2; 4] {
    let cell = cell.min(15) as f32;
    let u0 = (cell % 4.0) * 0.25;
    let v0 = (cell / 4.0).floor() * 0.25;
    let u1 = u0 + 0.25;
    let v1 = v0 + 0.25;
    [vec2(u0, v1), vec2(u1, v1), vec2(u1, v0), vec2(u0, v0)]
}

/// Stamp a decal-sheet label onto a surface, facing `yaw`.
fn add_decal(builder: &mut MeshBuilder, center: Vec3, yaw: f32, width: f32, height: f32, cell: u8) {
    panel_quad(
        builder,
        center,
        yaw,
        width,
        height,
        decal_uv(cell),
        pal::WHITE,
        false,
    );
}

/// Append an unlit quad whose outward normal points along `yaw` on the XZ
/// plane (0 = +Z, PI/2 = +X). Used for consoles and viewscreen screens.
fn emissive_panel(
    builder: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    color: Color,
) {
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    let half_w = right * (width * 0.5);
    let half_h = Vec3::Y * (height * 0.5);
    builder.quad(
        [
            center - half_w - half_h,
            center + half_w - half_h,
            center + half_w + half_h,
            center - half_w + half_h,
        ],
        [
            vec2(0.0, 1.0),
            vec2(1.0, 1.0),
            vec2(1.0, 0.0),
            vec2(0.0, 0.0),
        ],
        color,
        true,
    );
}

pub fn ray_sphere(origin: Vec3, dir: Vec3, center: Vec3, radius: f32) -> Option<f32> {
    let oc = origin - center;
    let b = oc.dot(dir);
    let c = oc.dot(oc) - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let sq = disc.sqrt();
    let t1 = -b - sq;
    let t2 = -b + sq;
    if t1 > 0.0 {
        Some(t1)
    } else if t2 > 0.0 {
        Some(t2)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solid_box_matches_geometry_and_collision() {
        let mut mesh = MeshBuilder::new();
        let mut obstacles = Vec::new();
        solid_box(
            &mut mesh,
            &mut obstacles,
            vec3(2.0, 1.5, -3.0),
            vec3(4.0, 3.0, 2.0),
            pal::WHITE,
        );
        assert_eq!(mesh.indices.len() / 3, 12);
        assert_eq!(obstacles.len(), 1);
        let aabb = obstacles[0];
        assert_eq!(aabb.min, vec3(0.0, 0.0, -4.0));
        assert_eq!(aabb.max, vec3(4.0, 3.0, -2.0));
        assert!(aabb.circle_overlap_xz(vec3(4.5, 0.0, -3.0), 0.6));
        assert!(!aabb.circle_overlap_xz(vec3(4.5, 0.0, -3.0), 0.4));
    }

    #[test]
    fn decal_cells_stay_inside_atlas() {
        for cell in 0..16u8 {
            let uv = decal_uv(cell);
            for p in uv {
                assert!((0.0..=1.0).contains(&p.x));
                assert!((0.0..=1.0).contains(&p.y));
            }
            assert!((uv[1].x - uv[0].x - 0.25).abs() < 1e-6);
            assert!((uv[0].y - uv[3].y - 0.25).abs() < 1e-6);
        }
        // Row-major: cell 0 is the top-left patch, cell 15 the bottom-right.
        assert_eq!(decal_uv(0)[3], vec2(0.0, 0.0));
        assert_eq!(decal_uv(15)[3], vec2(0.75, 0.75));
    }

    #[test]
    fn slab_raycast_hits_solid_partition() {
        let aabb = Aabb {
            min: vec3(-1.0, 0.0, 4.0),
            max: vec3(1.0, 3.0, 4.4),
        };
        let hit = ray_aabb(vec3(0.0, 1.0, 0.0), Vec3::Z, &aabb).unwrap();
        assert!((hit - 4.0).abs() < 1e-5);
        assert!(ray_aabb(vec3(0.0, 1.0, 0.0), Vec3::NEG_Z, &aabb).is_none());
    }

    #[test]
    fn diesel_decks_layout_has_seven_sections_and_anchors() {
        let layout = diesel_deck_channel_layout();
        assert_eq!(layout.sections.len(), 7);
        let expected = [
            ("Cargo Bay", vec3(0.0, 0.0, 18.0)),
            ("Bunk Room", vec3(-18.0, 0.0, 12.0)),
            ("Observation Lounge", vec3(0.0, 0.0, 8.0)),
            ("Laundry / Service Corridor", vec3(18.0, 0.0, 8.0)),
            ("Galley / Curry Kitchen", vec3(-18.0, 0.0, -2.0)),
            ("Drive Room / Holly Hub", vec3(0.0, 0.0, -6.0)),
            ("Engine Room / Reality Door", vec3(0.0, 0.0, -16.0)),
        ];
        for (section, (name, center)) in layout.sections.iter().zip(expected) {
            assert_eq!(section.name, name);
            assert_eq!(section.center, center);
            assert!(section.half.x > 0.0 && section.half.y > 0.0);
        }
        assert_eq!(
            layout.fuses,
            [
                vec3(-18.0, 0.0, 12.0),
                vec3(18.0, 0.0, 8.0),
                vec3(-18.0, 0.0, -2.0),
            ]
        );
        assert_eq!(layout.console, vec3(0.0, 0.0, -6.0));
        assert_eq!(layout.exit, vec3(0.0, 0.0, -20.0));
        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        for marker in &build.enemy_spawn_markers {
            assert!(
                !build
                    .obstacles
                    .iter()
                    .any(|a| a.circle_overlap_xz(*marker, 0.70)),
                "enemy marker is blocked: {marker:?}"
            );
        }
    }

    #[test]
    fn diesel_decks_geometry_budget_and_reachability() {
        use std::collections::VecDeque;

        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        let tris = build.triangles();
        println!("DIESEL DECKS: {tris} triangles");
        assert!(
            tris < 30_000,
            "Diesel Decks are over the triangle budget: {tris}"
        );

        let layout = diesel_deck_channel_layout();
        // The spawn must be clear; the Drive Room centre is deliberately the
        // nav-console footprint, so section centres are checked by the flood
        // fill below rather than by a stand-on-point test.
        let spawn = vec3(0.0, 0.0, 18.0);
        assert!(
            !build
                .obstacles
                .iter()
                .any(|a| a.circle_overlap_xz(spawn, 0.36)),
            "Cargo Bay spawn is blocked"
        );
        // Bunk <-> Galley is now a direct north-south doorway at x=-18, z=4.
        // Sample the straight line so a prop can never silently pinch it shut.
        for step in 0..=40 {
            let z = 8.5 - step as f32 * 0.25;
            let p = vec3(-18.0, 0.0, z);
            assert!(
                !build.obstacles.iter().any(|a| a.circle_overlap_xz(p, 0.36)),
                "Bunk-to-Galley straight route pinched at {p:?}"
            );
        }

        // Coarse 0.5 m flood fill through the collision footprint. This is
        // GPU-free and catches sealed doorways or props across a doorway.
        let step = 0.5f32;
        let x0 = -29.5f32;
        let z0 = -21.5f32;
        let nx = ((29.5 - x0) / step) as usize + 1;
        let nz = ((21.5 - z0) / step) as usize + 1;
        let idx = |ix: usize, iz: usize| iz * nx + ix;
        let pos = |ix: usize, iz: usize| vec3(x0 + ix as f32 * step, 0.0, z0 + iz as f32 * step);
        let mut free = vec![false; nx * nz];
        for iz in 0..nz {
            for ix in 0..nx {
                let p = pos(ix, iz);
                free[idx(ix, iz)] = !build.obstacles.iter().any(|a| a.circle_overlap_xz(p, 0.42));
            }
        }
        // Start from the free cell nearest the Cargo Bay spawn.
        let mut start = None;
        let mut best = f32::INFINITY;
        for iz in 0..nz {
            for ix in 0..nx {
                if !free[idx(ix, iz)] {
                    continue;
                }
                let d = (pos(ix, iz) - spawn).length_squared();
                if d < best {
                    best = d;
                    start = Some((ix, iz));
                }
            }
        }
        let start = start.expect("no free spawn cell");
        let mut reachable = vec![false; nx * nz];
        let mut queue = VecDeque::new();
        reachable[idx(start.0, start.1)] = true;
        queue.push_back(start);
        while let Some((ix, iz)) = queue.pop_front() {
            macro_rules! try_step {
                ($x:expr, $z:expr) => {{
                    let k = idx($x, $z);
                    if free[k] && !reachable[k] {
                        reachable[k] = true;
                        queue.push_back(($x, $z));
                    }
                }};
            }
            if ix > 0 {
                try_step!(ix - 1, iz);
            }
            if ix + 1 < nx {
                try_step!(ix + 1, iz);
            }
            if iz > 0 {
                try_step!(ix, iz - 1);
            }
            if iz + 1 < nz {
                try_step!(ix, iz + 1);
            }
        }

        let mut targets: Vec<(&str, Vec3)> =
            layout.sections.iter().map(|s| (s.name, s.center)).collect();
        targets.push(("fuse 1", layout.fuses[0]));
        targets.push(("fuse 2", layout.fuses[1]));
        targets.push(("fuse 3", layout.fuses[2]));
        targets.push(("console", layout.console));
        targets.push(("exit", layout.exit));
        for (name, target) in targets {
            let near = (0..nz).any(|iz| {
                (0..nx).any(|ix| reachable[idx(ix, iz)] && (pos(ix, iz) - target).length() <= 1.6)
            });
            assert!(near, "{name} is not reachable at {target:?}");
        }
    }

    #[test]
    fn diesel_decks_doorways_and_console_approach_are_clear() {
        // Measure each clear lane 0.35 m outside the wall centreline (the
        // wall/door-hardware threshold band) and 2 m further into the room.
        // That ignores partition AABBs and the closed reality-door leaves
        // while still flagging any prop standing in the approach.
        const LANE_HALF_WIDTH: f32 = 0.8;
        const APPROACH_START: f32 = 0.35;
        const APPROACH_END: f32 = 2.35;

        struct Door {
            label: &'static str,
            /// True for a wall at constant X, false for constant Z.
            vertical: bool,
            wall: f32,
            lo: f32,
            hi: f32,
        }

        let doors = [
            Door {
                label: "x=-8 z-6..-3",
                vertical: true,
                wall: -8.0,
                lo: -6.0,
                hi: -3.0,
            },
            Door {
                label: "x=-8 z2.2..3.8",
                vertical: true,
                wall: -8.0,
                lo: 2.2,
                hi: 3.8,
            },
            Door {
                label: "x=-8 z7..10",
                vertical: true,
                wall: -8.0,
                lo: 7.0,
                hi: 10.0,
            },
            Door {
                label: "x=-8 z16..19",
                vertical: true,
                wall: -8.0,
                lo: 16.0,
                hi: 19.0,
            },
            Door {
                label: "x=+8 z2.2..3.8",
                vertical: true,
                wall: 8.0,
                lo: 2.2,
                hi: 3.8,
            },
            Door {
                label: "x=+8 z7..10",
                vertical: true,
                wall: 8.0,
                lo: 7.0,
                hi: 10.0,
            },
            Door {
                label: "z=4 x-19..-16",
                vertical: false,
                wall: 4.0,
                lo: -19.0,
                hi: -16.0,
            },
            Door {
                label: "z=4 x-2.5..2.5",
                vertical: false,
                wall: 4.0,
                lo: -2.5,
                hi: 2.5,
            },
            Door {
                label: "z=0 x-2.5..2.5",
                vertical: false,
                wall: 0.0,
                lo: -2.5,
                hi: 2.5,
            },
            Door {
                label: "z=12 x-2.5..2.5",
                vertical: false,
                wall: 12.0,
                lo: -2.5,
                hi: 2.5,
            },
            Door {
                label: "z=14 x-2.5..2.5",
                vertical: false,
                wall: 14.0,
                lo: -2.5,
                hi: 2.5,
            },
            Door {
                label: "z=-12 x-8..8",
                vertical: false,
                wall: -12.0,
                lo: -8.0,
                hi: 8.0,
            },
            Door {
                label: "z=-20 lift x-2.7..2.7",
                vertical: false,
                wall: -20.0,
                lo: -2.7,
                hi: 2.7,
            },
        ];

        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        // Partition and lift-shaft wall runs are full wall height; props are not.
        let is_partition = |a: &Aabb| a.max.y >= DIESEL_WALL_H - 1e-3;

        for door in &doors {
            assert!(
                door.hi - door.lo >= LANE_HALF_WIDTH * 2.0 - 1e-3,
                "{} is too narrow for a 1.6 m lane",
                door.label
            );
            let lane_mid = (door.lo + door.hi) * 0.5;
            let lane_lo = lane_mid - LANE_HALF_WIDTH;
            let lane_hi = lane_mid + LANE_HALF_WIDTH;
            for side in [-1.0f32, 1.0] {
                let near = door.wall + side * APPROACH_START;
                let far = door.wall + side * APPROACH_END;
                let corridor = if door.vertical {
                    Aabb {
                        min: vec3(near.min(far), 0.0, lane_lo),
                        max: vec3(near.max(far), 0.0, lane_hi),
                    }
                } else {
                    Aabb {
                        min: vec3(lane_lo, 0.0, near.min(far)),
                        max: vec3(lane_hi, 0.0, near.max(far)),
                    }
                };
                for obstacle in build.obstacles.iter().filter(|a| !is_partition(a)) {
                    assert!(
                        !obstacle.intersects_xz(&corridor),
                        "{} side {side:+.0}: prop at ({:.2},{:.2}) size ({:.2},{:.2}) blocks the approach lane",
                        door.label,
                        (obstacle.min.x + obstacle.max.x) * 0.5,
                        (obstacle.min.z + obstacle.max.z) * 0.5,
                        obstacle.max.x - obstacle.min.x,
                        obstacle.max.z - obstacle.min.z,
                    );
                }
            }
        }

        // Props must also stay out of the actual door threshold band. The
        // lift is special-cased below because its closed leaves are hardware,
        // not a prop, and the exit uses a proximity trigger in front of them.
        for door in &doors {
            if door.label.contains("lift") {
                continue;
            }
            let lane_mid = (door.lo + door.hi) * 0.5;
            let lane_lo = lane_mid - LANE_HALF_WIDTH;
            let lane_hi = lane_mid + LANE_HALF_WIDTH;
            let threshold = if door.vertical {
                Aabb {
                    min: vec3(door.wall - 0.20, 0.0, lane_lo),
                    max: vec3(door.wall + 0.20, 0.0, lane_hi),
                }
            } else {
                Aabb {
                    min: vec3(lane_lo, 0.0, door.wall - 0.20),
                    max: vec3(lane_hi, 0.0, door.wall + 0.20),
                }
            };
            for obstacle in build.obstacles.iter().filter(|a| !is_partition(a)) {
                assert!(
                    !obstacle.intersects_xz(&threshold),
                    "{}: prop blocks the door threshold",
                    door.label
                );
            }
        }

        // The install pad is in front of the nav console, not its centre. A
        // 0.42 m-radius player must be able to stand on it, and each of the
        // Drive Room's three doors must have a straight, clear walking line
        // from the far room to the pad.
        let layout = diesel_deck_channel_layout();
        let console = layout.console;
        let install = console + vec3(0.0, 0.0, 1.8);
        assert!(
            build
                .obstacles
                .iter()
                .any(|a| a.circle_overlap_xz(console, 0.05)),
            "nav console collision footprint is missing from the anchor"
        );
        assert!(
            (install - console).length() <= 2.0,
            "install pad is outside the 2 m console ring"
        );
        assert!(
            !build
                .obstacles
                .iter()
                .any(|a| a.circle_overlap_xz(install, 0.42)),
            "install pad at {install:?} is blocked"
        );
        let approaches = [
            ("west door", vec3(-8.45, 0.0, -4.5), install),
            ("north door", vec3(0.0, 0.0, 0.45), install),
            (
                "engine door",
                vec3(0.0, 0.0, -12.45),
                console + vec3(0.0, 0.0, -1.5),
            ),
        ];
        for (label, from, to) in approaches {
            assert!(
                !build
                    .obstacles
                    .iter()
                    .any(|a| a.circle_overlap_xz(to, 0.42)),
                "{label}: install approach endpoint is blocked"
            );
            let steps = 60;
            for i in 0..=steps {
                let p = from.lerp(to, i as f32 / steps as f32);
                assert!(
                    !build.obstacles.iter().any(|a| a.circle_overlap_xz(p, 0.42)),
                    "{label}: console approach blocked at ({:.2},{:.2})",
                    p.x,
                    p.z
                );
            }
        }

        // The closed lift leaves sit inside the recess, so the exit is a
        // proximity trigger. Verify the player can stand inside its 3.2 m ring
        // on the Engine Room side without touching the leaves.
        let exit = layout.exit;
        let trigger_spot = vec3(exit.x, 0.0, exit.z + 2.8);
        assert!(
            (trigger_spot - exit).length() <= 3.2,
            "exit trigger spot is outside the 3.2 m ring"
        );
        assert!(
            !build
                .obstacles
                .iter()
                .any(|a| a.circle_overlap_xz(trigger_spot, 0.42)),
            "exit trigger spot is blocked by the lift leaves"
        );
        for i in 0..=30 {
            let p = vec3(0.0, 0.0, -16.5).lerp(trigger_spot, i as f32 / 30.0);
            assert!(
                !build.obstacles.iter().any(|a| a.circle_overlap_xz(p, 0.42)),
                "exit approach blocked at ({:.2},{:.2})",
                p.x,
                p.z
            );
        }
    }

    #[test]
    fn deck_styles_parse_and_keep_collision_identical() {
        assert_eq!(DeckStyle::parse("doom"), Some(DeckStyle::Doom));
        assert_eq!(DeckStyle::parse("PORTAL"), Some(DeckStyle::Portal));
        assert_eq!(DeckStyle::parse("original"), Some(DeckStyle::Original));
        assert_eq!(DeckStyle::parse("nonsense"), None);
        assert_eq!(DeckStyle::default(), DeckStyle::Original);

        let mut base_rng = Rng::new(0xD1E5_E1);
        let base = DieselDeckBuild::build(&mut base_rng);
        let base_tris = base.triangles();
        let base_glows = base.glows.len();
        for style in [DeckStyle::Doom, DeckStyle::Portal] {
            let mut rng = Rng::new(0xD1E5_E1);
            let styled = DieselDeckBuild::build_styled(&mut rng, style);
            assert_eq!(
                styled.obstacles.len(),
                base.obstacles.len(),
                "{style:?} added collision"
            );
            for (a, b) in styled.obstacles.iter().zip(&base.obstacles) {
                assert_eq!(a.min, b.min, "{style:?} moved collision");
                assert_eq!(a.max, b.max, "{style:?} moved collision");
            }
            assert!(
                styled.triangles() > base_tris,
                "{style:?} has no extra accent geometry"
            );
            assert!(
                styled.triangles() <= base_tris + 4000,
                "{style:?} accent geometry budget exceeded"
            );
            assert!(
                styled.glows.len() > base_glows,
                "{style:?} has no extra glows"
            );
            assert!(
                styled.glows.len() <= base_glows + 48,
                "{style:?} accent glow budget exceeded"
            );
            assert_eq!(styled.enemy_spawn_markers, base.enemy_spawn_markers);
            assert_eq!(diesel_deck_channel_layout().sections.len(), 7);
        }
    }
}
