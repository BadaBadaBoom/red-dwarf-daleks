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

/// Semantic surface roles. Geometry is authored into these roles, so a style
/// pass can replace materials by meaning instead of by mesh index. Rooms keep
/// their own floor/wall families inside the Floor and Wall roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum SurfaceRole {
    Floor,
    Wall,
    Ceiling,
    Trim,
    Hazard,
    Prop,
    Glass,
    Emissive,
    Sign,
    Decal,
    Reactor,
    Service,
}

#[allow(dead_code)]
impl SurfaceRole {
    pub const ALL: [SurfaceRole; 12] = [
        SurfaceRole::Floor,
        SurfaceRole::Wall,
        SurfaceRole::Ceiling,
        SurfaceRole::Trim,
        SurfaceRole::Hazard,
        SurfaceRole::Prop,
        SurfaceRole::Glass,
        SurfaceRole::Emissive,
        SurfaceRole::Sign,
        SurfaceRole::Decal,
        SurfaceRole::Reactor,
        SurfaceRole::Service,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn label(self) -> &'static str {
        match self {
            SurfaceRole::Floor => "Floor",
            SurfaceRole::Wall => "Wall",
            SurfaceRole::Ceiling => "Ceiling",
            SurfaceRole::Trim => "Trim",
            SurfaceRole::Hazard => "Hazard",
            SurfaceRole::Prop => "Prop",
            SurfaceRole::Glass => "Glass",
            SurfaceRole::Emissive => "Emissive",
            SurfaceRole::Sign => "Sign",
            SurfaceRole::Decal => "Decal",
            SurfaceRole::Reactor => "Reactor",
            SurfaceRole::Service => "Service",
        }
    }
}

/// The seven playable rooms plus the connecting back-of-house spaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ChannelRoom {
    Cargo,
    Bunk,
    Observation,
    Laundry,
    Galley,
    Drive,
    Engine,
    Common,
}

#[allow(dead_code)]
impl ChannelRoom {
    pub const PLAYABLE: [ChannelRoom; 7] = [
        ChannelRoom::Cargo,
        ChannelRoom::Bunk,
        ChannelRoom::Observation,
        ChannelRoom::Laundry,
        ChannelRoom::Galley,
        ChannelRoom::Drive,
        ChannelRoom::Engine,
    ];
    pub const ALL: [ChannelRoom; 8] = [
        ChannelRoom::Cargo,
        ChannelRoom::Bunk,
        ChannelRoom::Observation,
        ChannelRoom::Laundry,
        ChannelRoom::Galley,
        ChannelRoom::Drive,
        ChannelRoom::Engine,
        ChannelRoom::Common,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn name(self) -> &'static str {
        match self {
            ChannelRoom::Cargo => "Cargo Bay 3",
            ChannelRoom::Bunk => "Bunk Room",
            ChannelRoom::Observation => "Observation Deck",
            ChannelRoom::Laundry => "Laundry",
            ChannelRoom::Galley => "Galley",
            ChannelRoom::Drive => "Drive Room",
            ChannelRoom::Engine => "Engine Room",
            ChannelRoom::Common => "Service Deck",
        }
    }

    /// Dominant room light. Used by original-style glow dressing and by the
    /// style passes to keep a screenshot recognisable without the HUD.
    pub fn key_light(self) -> Color {
        match self {
            ChannelRoom::Cargo => Color::new(1.0, 0.62, 0.16, 1.0),
            ChannelRoom::Bunk => Color::new(1.0, 0.50, 0.14, 1.0),
            ChannelRoom::Observation => Color::new(0.20, 0.52, 0.92, 1.0),
            ChannelRoom::Laundry => Color::new(0.54, 0.92, 0.58, 1.0),
            ChannelRoom::Galley => Color::new(1.0, 0.42, 0.08, 1.0),
            ChannelRoom::Drive => Color::new(0.22, 0.72, 0.98, 1.0),
            ChannelRoom::Engine => Color::new(1.0, 0.24, 0.06, 1.0),
            ChannelRoom::Common => Color::new(0.42, 0.56, 0.64, 1.0),
        }
    }
}

/// A landmark the player can navigate by. Tests verify it is visible from the
/// room's authored approach with the real collision world.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct Landmark {
    pub room: ChannelRoom,
    pub name: &'static str,
    pub pos: Vec3,
    pub approach: Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretReward {
    Health,
    Score,
    WeaponMod,
    Lore,
}

#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct SecretSpot {
    pub room: ChannelRoom,
    pub name: &'static str,
    pub hint: &'static str,
    pub pos: Vec3,
    pub reward: SecretReward,
    /// Horizontal pickup radius. Vertical distance is checked separately so a
    /// catwalk cache cannot be grabbed from the floor below.
    pub radius: f32,
}

/// Channel-only vertical movement support. Other arenas keep the original
/// flat-plane collision exactly as shipped.
pub const STEP_UP_HEIGHT: f32 = 0.46;
pub const PLAYER_BODY_HEIGHT: f32 = 1.68;

/// Gameplay anchors for a multi-room channel arena. The renderer and enemy
/// director can use these without knowing the specific level layout.
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub struct ChannelLayout {
    pub sections: Vec<SectionInfo>,
    pub fuses: [Vec3; 3],
    pub console: Vec3,
    /// Authored Inquisitor entrance, clear of the reactor and the lift.
    pub boss_spawn: Vec3,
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
    /// Room landmarks used for orientation and by the visibility test.
    #[allow(dead_code)]
    pub landmarks: Vec<Landmark>,
    /// Authored secrets. Empty for non-channel arenas.
    pub secrets: Vec<SecretSpot>,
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
            landmarks: Vec::new(),
            secrets: Vec::new(),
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
            landmarks: Vec::new(),
            secrets: Vec::new(),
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
            landmarks: Vec::new(),
            secrets: Vec::new(),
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
            landmarks: Vec::new(),
            secrets: Vec::new(),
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
        let layered = self.channel.is_some();
        for _ in 0..3 {
            for aabb in &self.obstacles {
                if layered {
                    // A step/kerb at or below foot height is walkable; a slab
                    // entirely above the head is an overhead structure. Both
                    // are excluded from horizontal blocking so the authored
                    // stairs and catwalks work with the capsule.
                    if aabb.max.y <= p.y + STEP_UP_HEIGHT + 0.02 {
                        continue;
                    }
                    if aabb.min.y >= p.y + PLAYER_BODY_HEIGHT {
                        continue;
                    }
                }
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
        self.obstacles.iter().any(|a| {
            // Ground-level point tests should not be blocked by catwalk
            // soffits, overhead ducts or ceiling beams.
            a.min.y < 2.2 && a.circle_overlap_xz(p, radius)
        })
    }

    /// Highest walkable top under the player's feet. Only steps at or below
    /// the allowed rise are considered, so a catwalk overhead never snaps a
    /// ground-level player upward. Channel-only; other arenas are flat.
    pub fn ground_height(&self, p: Vec3, radius: f32) -> f32 {
        if self.channel.is_none() {
            return 0.0;
        }
        let mut best = 0.0f32;
        for a in &self.obstacles {
            if a.max.y <= p.y + STEP_UP_HEIGHT + 0.02
                && a.max.y > best
                && a.max.y < DIESEL_WALL_H - 0.1
                && a.circle_overlap_xz(p, radius * 0.75)
            {
                best = a.max.y;
            }
        }
        best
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

    /// Coarse A* path over the walkable ground plane, used by the developer
    /// autoplay harness. The authored layout stays the source of truth: this
    /// only reads collision. Overhead catwalks are ignored by `point_blocked`,
    /// so the harness deliberately walks the floor route.
    pub fn find_path(&self, start: Vec3, goal: Vec3, radius: f32) -> Vec<Vec3> {
        use std::cmp::Reverse;
        use std::collections::BinaryHeap;
        const STEP: f32 = 0.5;
        let x0 = -self.half_x + 0.7;
        let z0 = -self.half_z + 0.7;
        let nx = ((self.half_x * 2.0 - 1.4) / STEP).floor() as i32 + 1;
        let nz = ((self.half_z * 2.0 - 1.4) / STEP).floor() as i32 + 1;
        let to_cell = |p: Vec3| {
            (
                ((p.x - x0) / STEP).round().clamp(0.0, (nx - 1) as f32) as i32,
                ((p.z - z0) / STEP).round().clamp(0.0, (nz - 1) as f32) as i32,
            )
        };
        let pos = |ix: i32, iz: i32| vec3(x0 + ix as f32 * STEP, 0.0, z0 + iz as f32 * STEP);
        let walkable = |ix: i32, iz: i32| {
            ix >= 0 && iz >= 0 && ix < nx && iz < nz && !self.point_blocked(pos(ix, iz), radius)
        };
        let nearest_free = |target: Vec3, max_rings: i32| {
            let (cx, cz) = to_cell(target);
            let mut best = None;
            let mut best_d = f32::INFINITY;
            for ring in 0..=max_rings {
                for dx in -ring..=ring {
                    for dz in -ring..=ring {
                        if dx.abs() != ring && dz.abs() != ring {
                            continue;
                        }
                        let ix = cx + dx;
                        let iz = cz + dz;
                        if !walkable(ix, iz) {
                            continue;
                        }
                        let d = (pos(ix, iz) - target).length_squared();
                        if d < best_d {
                            best_d = d;
                            best = Some((ix, iz));
                        }
                    }
                }
                if best.is_some() {
                    break;
                }
            }
            best
        };
        let start_cell = nearest_free(start, 5);
        if start_cell.is_none() {
            return vec![goal];
        }
        let goal_cell = nearest_free(goal, 6);
        let Some(goal_cell) = goal_cell else {
            return vec![goal];
        };
        let start_ix = start_cell.unwrap();
        let idx = |ix: i32, iz: i32| (iz * nx + ix) as usize;
        let mut g = vec![f32::INFINITY; (nx * nz) as usize];
        let mut parent = vec![i32::MIN; (nx * nz) as usize];
        let mut open: BinaryHeap<Reverse<(u32, i32, i32)>> = BinaryHeap::new();
        let h = |ix: i32, iz: i32| {
            let dx = (ix - goal_cell.0).abs() as f32;
            let dz = (iz - goal_cell.1).abs() as f32;
            (dx.max(dz) + 0.414 * dx.min(dz)) * 10.0
        };
        let si = idx(start_ix.0, start_ix.1);
        g[si] = 0.0;
        open.push(Reverse((
            h(start_ix.0, start_ix.1) as u32,
            start_ix.0,
            start_ix.1,
        )));
        let mut found = false;
        let mut steps = 0;
        while let Some(Reverse((_, ix, iz))) = open.pop() {
            steps += 1;
            if steps > 30_000 {
                break;
            }
            if (ix, iz) == goal_cell {
                found = true;
                break;
            }
            let base = idx(ix, iz);
            for (dx, dz) in [
                (1i32, 0i32),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (1, -1),
                (-1, 1),
                (-1, -1),
            ] {
                let nx_i = ix + dx;
                let nz_i = iz + dz;
                if !walkable(nx_i, nz_i) {
                    continue;
                }
                if dx != 0 && dz != 0 && (!walkable(ix + dx, iz) || !walkable(ix, iz + dz)) {
                    continue;
                }
                let cost = if dx != 0 && dz != 0 { 1.414 } else { 1.0 };
                let ni = idx(nx_i, nz_i);
                let ng = g[base] + cost;
                if ng + 1e-6 < g[ni] {
                    g[ni] = ng;
                    parent[ni] = base as i32;
                    open.push(Reverse((((ng + h(nx_i, nz_i)) * 10.0) as u32, nx_i, nz_i)));
                }
            }
        }
        if !found {
            return vec![goal];
        }
        let mut cells = Vec::new();
        let mut cur = idx(goal_cell.0, goal_cell.1);
        while cur != si && parent[cur] != i32::MIN {
            let ix = (cur as i32 % nx) as i32;
            let iz = (cur as i32 / nx) as i32;
            cells.push((ix, iz));
            cur = parent[cur] as usize;
        }
        cells.reverse();
        // String-pull: skip ahead when the straight line is clear.
        let mut route: Vec<Vec3> = Vec::new();
        let mut i = 0;
        while i < cells.len() {
            let mut j = cells.len() - 1;
            let from = route.last().copied().unwrap_or(start);
            while j > i {
                let a = pos(cells[i].0, cells[i].1);
                let b = pos(cells[j].0, cells[j].1);
                if self.walk_line_clear(from, b, radius) {
                    let _ = a;
                    break;
                }
                j -= 1;
            }
            route.push(pos(cells[j].0, cells[j].1));
            i = j + 1;
        }
        route.push(goal);
        route
    }

    fn walk_line_clear(&self, a: Vec3, b: Vec3, radius: f32) -> bool {
        let d = b - a;
        let dist = (d.x * d.x + d.z * d.z).sqrt();
        if dist < 0.01 {
            return true;
        }
        let steps = (dist / 0.3).ceil() as usize;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let p = vec3(a.x + d.x * t, 0.0, a.z + d.z * t);
            if self.point_blocked(p, radius) {
                return false;
            }
        }
        true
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

/// Diesel Decks outer bounds, shell height and doorway clear height. The
/// rebuild lifts the shell to nearly nine metres so Cargo, Drive and Engine can
/// carry catwalks; the low rooms hang their own suspended ceilings beneath it.
const DIESEL_HALF_X: f32 = 30.0;
const DIESEL_HALF_Z: f32 = 22.0;
const DIESEL_WALL_H: f32 = 9.2;
const DIESEL_CEILING: f32 = 8.95;
const DIESEL_DOOR_H: f32 = 3.15;

const CARGO_CEIL: f32 = 8.85;
const BUNK_CEIL: f32 = 3.65;
const OBS_CEIL: f32 = 5.2;
const LAUNDRY_CEIL: f32 = 4.8;
const GALLEY_CEIL: f32 = 4.25;
const DRIVE_CEIL: f32 = 7.65;
const ENGINE_CEIL: f32 = 8.85;
const SERVICE_CEIL: f32 = 3.35;

/// Canonical seven-section layout for Channel 01. Kept GPU-free so tests and
/// gameplay code can inspect it without constructing textures.
fn diesel_deck_channel_layout() -> ChannelLayout {
    ChannelLayout {
        sections: vec![
            SectionInfo {
                name: "Cargo Bay 3",
                center: vec3(0.0, 0.0, 18.0),
                half: vec2(8.0, 4.0),
            },
            SectionInfo {
                name: "Bunk Room",
                center: vec3(-18.0, 0.0, 12.0),
                half: vec2(10.0, 8.0),
            },
            SectionInfo {
                name: "Observation Deck",
                center: vec3(0.0, 0.0, 8.0),
                half: vec2(8.0, 4.0),
            },
            SectionInfo {
                name: "Laundry",
                center: vec3(18.0, 0.0, 8.0),
                half: vec2(10.0, 6.0),
            },
            SectionInfo {
                name: "Galley",
                center: vec3(-18.0, 0.0, -2.0),
                half: vec2(10.0, 6.0),
            },
            SectionInfo {
                name: "Drive Room",
                center: vec3(0.0, 0.0, -6.0),
                half: vec2(8.0, 6.0),
            },
            SectionInfo {
                name: "Engine Room",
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
        boss_spawn: vec3(0.0, 0.0, -18.4),
        exit: vec3(0.0, 0.0, -20.0),
    }
}

/// Material groups used to batch the authored deck. Roles choose the family;
/// the room chooses the original-pass surface. Doom and Portal collapse the
/// room variants but bake a per-room tint, so each room keeps its colour key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TexSlot {
    DieselFloor,
    BunkFloor,
    ObsFloor,
    LaundryFloor,
    GalleyFloor,
    DriveFloor,
    EngineFloor,
    BaseWall,
    BunkWall,
    LaundryWall,
    GalleyWall,
    Ceiling,
    Hazard,
    Starfield,
    Signs,
    Decals,
    Reactor,
    Service,
    DoomFloor,
    DoomWall,
    DoomCeiling,
    DoomHazard,
    PortalFloor,
    PortalWall,
    PortalCeiling,
    PortalHazard,
}

fn tint_mesh(mesh: &mut Mesh, tint: Color) {
    for v in &mut mesh.vertices {
        let c = col8(v.color);
        v.color = c8(Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a));
    }
}

fn tint_builder(mesh: &mut MeshBuilder, tint: Color) {
    for v in &mut mesh.vertices {
        let c = col8(v.color);
        v.color = c8(Color::new(c.r * tint.r, c.g * tint.g, c.b * tint.b, c.a));
    }
}

fn merge_builder(dst: &mut MeshBuilder, src: MeshBuilder) {
    if src.vertices.is_empty() {
        return;
    }
    let offset = dst.vertices.len() as u16;
    dst.vertices.extend_from_slice(&src.vertices);
    dst.indices
        .extend(src.indices.iter().map(|i| i.saturating_add(offset)));
}

fn push_slot(
    slots: &mut Vec<(TexSlot, MeshBuilder)>,
    slot: TexSlot,
    mut piece: MeshBuilder,
    tint: Color,
) {
    if piece.vertices.is_empty() {
        return;
    }
    if tint != WHITE {
        tint_builder(&mut piece, tint);
    }
    if let Some((_, dst)) = slots.iter_mut().find(|(s, _)| *s == slot) {
        merge_builder(dst, piece);
    } else {
        slots.push((slot, piece));
    }
}

fn room_surface_lift(style: DeckStyle, room: ChannelRoom) -> Color {
    let lift = match room {
        ChannelRoom::Cargo => Color::new(1.22, 1.12, 0.98, 1.0),
        ChannelRoom::Bunk => Color::new(1.32, 1.12, 0.92, 1.0),
        ChannelRoom::Observation => Color::new(1.00, 1.08, 1.22, 1.0),
        ChannelRoom::Laundry => Color::new(1.08, 1.20, 1.08, 1.0),
        ChannelRoom::Galley => Color::new(1.24, 1.06, 0.92, 1.0),
        ChannelRoom::Drive => Color::new(1.00, 1.14, 1.28, 1.0),
        ChannelRoom::Engine => Color::new(1.22, 0.98, 0.90, 1.0),
        ChannelRoom::Common => Color::new(1.12, 1.14, 1.12, 1.0),
    };
    // Style passes keep their palette but receive the same readable exposure.
    let exposure = match style {
        DeckStyle::Original => Color::new(1.0, 1.0, 1.0, 1.0),
        DeckStyle::Doom => Color::new(1.08, 1.02, 0.96, 1.0),
        DeckStyle::Portal => Color::new(1.04, 1.08, 1.10, 1.0),
    };
    Color::new(
        lift.r * exposure.r,
        lift.g * exposure.g,
        lift.b * exposure.b,
        1.0,
    )
}

fn style_room_tint(style: DeckStyle, room: ChannelRoom) -> Color {
    let c = match style {
        DeckStyle::Original => WHITE,
        DeckStyle::Doom => match room {
            ChannelRoom::Cargo => Color::new(1.0, 0.86, 0.70, 1.0),
            ChannelRoom::Bunk => Color::new(0.94, 0.80, 0.66, 1.0),
            ChannelRoom::Observation => Color::new(0.76, 0.78, 0.86, 1.0),
            ChannelRoom::Laundry => Color::new(0.78, 0.90, 0.76, 1.0),
            ChannelRoom::Galley => Color::new(1.0, 0.78, 0.60, 1.0),
            ChannelRoom::Drive => Color::new(0.74, 0.80, 0.88, 1.0),
            ChannelRoom::Engine => Color::new(1.0, 0.64, 0.52, 1.0),
            ChannelRoom::Common => Color::new(0.78, 0.74, 0.68, 1.0),
        },
        DeckStyle::Portal => match room {
            ChannelRoom::Cargo => Color::new(0.94, 0.98, 1.0, 1.0),
            ChannelRoom::Bunk => Color::new(1.0, 0.96, 0.88, 1.0),
            ChannelRoom::Observation => Color::new(0.84, 0.95, 1.0, 1.0),
            ChannelRoom::Laundry => Color::new(0.90, 1.0, 0.95, 1.0),
            ChannelRoom::Galley => Color::new(1.0, 0.92, 0.80, 1.0),
            ChannelRoom::Drive => Color::new(0.84, 0.97, 1.0, 1.0),
            ChannelRoom::Engine => Color::new(0.90, 0.96, 1.0, 1.0),
            ChannelRoom::Common => Color::new(0.94, 0.98, 1.0, 1.0),
        },
    };
    c
}

fn slot_for(role: SurfaceRole, room: ChannelRoom, style: DeckStyle) -> Option<TexSlot> {
    use ChannelRoom as R;
    use DeckStyle as S;
    use SurfaceRole as F;
    Some(match style {
        S::Original => match role {
            F::Floor => match room {
                R::Cargo | R::Common => TexSlot::DieselFloor,
                R::Bunk => TexSlot::BunkFloor,
                R::Observation => TexSlot::ObsFloor,
                R::Laundry => TexSlot::LaundryFloor,
                R::Galley => TexSlot::GalleyFloor,
                R::Drive => TexSlot::DriveFloor,
                R::Engine => TexSlot::EngineFloor,
            },
            F::Wall => match room {
                R::Cargo | R::Observation | R::Drive | R::Engine => TexSlot::BaseWall,
                R::Bunk => TexSlot::BunkWall,
                R::Laundry => TexSlot::LaundryWall,
                R::Galley => TexSlot::GalleyWall,
                R::Common => TexSlot::Service,
            },
            F::Ceiling => TexSlot::Ceiling,
            F::Hazard => TexSlot::Hazard,
            F::Glass => TexSlot::Starfield,
            F::Sign => TexSlot::Signs,
            F::Decal => TexSlot::Decals,
            F::Reactor => TexSlot::Reactor,
            F::Service => TexSlot::Service,
            F::Trim | F::Prop | F::Emissive => return None,
        },
        S::Doom => match role {
            F::Floor => TexSlot::DoomFloor,
            F::Wall => TexSlot::DoomWall,
            F::Ceiling => TexSlot::DoomCeiling,
            F::Hazard => TexSlot::DoomHazard,
            F::Glass => TexSlot::Starfield,
            F::Sign => TexSlot::Signs,
            F::Decal => TexSlot::Decals,
            F::Reactor => TexSlot::DoomHazard,
            F::Service => TexSlot::DoomWall,
            F::Trim | F::Prop | F::Emissive => return None,
        },
        S::Portal => match role {
            F::Floor => TexSlot::PortalFloor,
            F::Wall => TexSlot::PortalWall,
            F::Ceiling => TexSlot::PortalCeiling,
            F::Hazard => TexSlot::PortalHazard,
            F::Glass => TexSlot::Starfield,
            F::Sign => TexSlot::Signs,
            F::Decal => return None,
            F::Reactor => TexSlot::PortalHazard,
            F::Service => TexSlot::PortalWall,
            F::Trim | F::Prop | F::Emissive => return None,
        },
    })
}

fn slot_texture(slot: TexSlot, textures: &Textures) -> Option<Texture2D> {
    Some(match slot {
        TexSlot::DieselFloor => textures.diesel_floor.clone(),
        TexSlot::BunkFloor => textures.bunk_floor.clone(),
        TexSlot::ObsFloor => textures.obs_floor.clone(),
        TexSlot::LaundryFloor => textures.laundry_floor.clone(),
        TexSlot::GalleyFloor => textures.galley_floor.clone(),
        TexSlot::DriveFloor => textures.drive_floor.clone(),
        TexSlot::EngineFloor => textures.engine_floor.clone(),
        TexSlot::BaseWall => textures.wall.clone(),
        TexSlot::BunkWall => textures.bunk_wall.clone(),
        TexSlot::LaundryWall => textures.laundry_wall.clone(),
        TexSlot::GalleyWall => textures.galley_wall.clone(),
        TexSlot::Ceiling => textures.ceiling.clone(),
        TexSlot::Hazard => textures.hazard.clone(),
        TexSlot::Starfield => textures.obs_starfield.clone(),
        TexSlot::Signs => textures.diesel_signs.clone(),
        TexSlot::Decals => textures.diesel_decals.clone(),
        TexSlot::Reactor => textures.engine_pipe.clone(),
        TexSlot::Service => textures.wall.clone(),
        TexSlot::DoomFloor => textures.doom_floor.clone(),
        TexSlot::DoomWall => textures.doom_wall.clone(),
        TexSlot::DoomCeiling => textures.doom_ceiling.clone(),
        TexSlot::DoomHazard => textures.doom_hazard.clone(),
        TexSlot::PortalFloor => textures.portal_floor.clone(),
        TexSlot::PortalWall => textures.portal_wall.clone(),
        TexSlot::PortalCeiling => textures.portal_ceiling.clone(),
        TexSlot::PortalHazard => textures.portal_hazard.clone(),
    })
}

struct DieselDeckBuild {
    floor: [MeshBuilder; 8],
    wall: [MeshBuilder; 8],
    ceiling: MeshBuilder,
    trim: MeshBuilder,
    hazard: MeshBuilder,
    prop: MeshBuilder,
    glass: MeshBuilder,
    emissive: MeshBuilder,
    sign: MeshBuilder,
    decal: MeshBuilder,
    reactor: MeshBuilder,
    service: MeshBuilder,
    reality: MeshBuilder,
    obstacles: Vec<Aabb>,
    glows: Vec<Glow>,
    vents: Vec<Vec3>,
    crates: Vec<CrateInstance>,
    enemy_spawn_markers: Vec<Vec3>,
    landmarks: Vec<Landmark>,
    secrets: Vec<SecretSpot>,
}

impl DieselDeckBuild {
    #[cfg(test)]
    fn build(rng: &mut Rng) -> Self {
        Self::build_styled(rng, DeckStyle::Original)
    }

    fn build_styled(rng: &mut Rng, style: DeckStyle) -> Self {
        let mut d = Self {
            floor: std::array::from_fn(|_| MeshBuilder::new()),
            wall: std::array::from_fn(|_| MeshBuilder::new()),
            ceiling: MeshBuilder::new(),
            trim: MeshBuilder::new(),
            hazard: MeshBuilder::new(),
            prop: MeshBuilder::new(),
            glass: MeshBuilder::new(),
            emissive: MeshBuilder::new(),
            sign: MeshBuilder::new(),
            decal: MeshBuilder::new(),
            reactor: MeshBuilder::new(),
            service: MeshBuilder::new(),
            reality: MeshBuilder::new(),
            obstacles: Vec::new(),
            glows: Vec::new(),
            vents: Vec::new(),
            crates: Vec::new(),
            enemy_spawn_markers: vec![
                // Cargo Bay 3
                vec3(-5.8, 0.0, 15.8),
                vec3(4.6, 0.0, 15.4),
                vec3(0.8, 0.0, 20.4),
                vec3(3.6, 0.0, 20.4),
                // Bunk Room
                vec3(-22.6, 0.0, 7.2),
                vec3(-12.8, 0.0, 9.0),
                vec3(-23.0, 0.0, 16.8),
                vec3(-13.4, 0.0, 18.6),
                // Observation Deck
                vec3(-5.6, 0.0, 6.4),
                vec3(5.3, 0.0, 10.7),
                vec3(-4.8, 0.0, 10.7),
                // Laundry
                vec3(11.0, 0.0, 6.2),
                vec3(19.5, 0.0, 10.3),
                vec3(20.6, 0.0, 2.9),
                vec3(23.0, 0.0, 11.2),
                // Galley
                vec3(-21.0, 0.0, 2.8),
                vec3(-15.8, 0.0, -6.8),
                vec3(-21.6, 0.0, -6.8),
                // Drive Room
                vec3(-6.2, 0.0, -2.0),
                vec3(1.0, 0.0, -10.2),
                vec3(2.0, 0.0, -3.2),
                // Engine Room
                vec3(-11.2, 0.0, -14.8),
                vec3(11.2, 0.0, -14.5),
                vec3(-7.2, 0.0, -18.2),
                vec3(0.0, 0.0, -15.5),
                // Service loops
                vec3(24.2, 0.0, 16.0),
                vec3(23.4, 0.0, -8.0),
                vec3(15.0, 0.0, -8.0),
            ],
            landmarks: Vec::new(),
            secrets: Vec::new(),
        };
        d.assemble(rng);
        d.apply_style(style);
        d
    }

    fn assemble(&mut self, rng: &mut Rng) {
        self.shell();
        self.partitions();
        self.floors_and_ceilings();
        self.door_frames();
        self.cargo_bay(rng);
        self.bunk_room();
        self.observation_deck();
        self.laundry();
        self.galley();
        self.drive_room();
        self.engine_room();
        self.service_spaces();
        self.common_dressing();
        self.lighting_pass();
    }

    fn lighting_pass(&mut self) {
        // Authored practicals. These are bright emissive panels, not extra
        // collision, so every room reads at a glance without raising the
        // directional light for other arenas.
        let rooms: [(ChannelRoom, f32, f32, f32); 7] = [
            (ChannelRoom::Cargo, 8.55, 0.0, 18.0),
            (ChannelRoom::Bunk, 3.50, -18.0, 12.0),
            (ChannelRoom::Observation, 5.05, 0.0, 8.0),
            (ChannelRoom::Laundry, 4.62, 18.0, 8.0),
            (ChannelRoom::Galley, 4.05, -18.0, -2.0),
            (ChannelRoom::Drive, 7.45, 0.0, -6.0),
            (ChannelRoom::Engine, 8.65, 0.0, -16.0),
        ];
        for (room, y, cx, cz) in rooms {
            let strips = match room {
                ChannelRoom::Cargo => 4,
                ChannelRoom::Bunk => 4,
                ChannelRoom::Observation => 3,
                ChannelRoom::Laundry => 4,
                ChannelRoom::Galley => 3,
                ChannelRoom::Drive => 4,
                ChannelRoom::Engine => 4,
                ChannelRoom::Common => 2,
            };
            let half_x = match room {
                ChannelRoom::Cargo => 5.2,
                ChannelRoom::Bunk => 7.2,
                ChannelRoom::Observation => 5.0,
                ChannelRoom::Laundry => 7.0,
                ChannelRoom::Galley => 7.0,
                ChannelRoom::Drive => 5.0,
                ChannelRoom::Engine => 8.0,
                ChannelRoom::Common => 5.0,
            };
            // Big high-bay panels and a pair of visible wall practicals make
            // the room legible even when the camera faces away from the key
            // direction of the baked light.
            for i in 0..3 {
                let t = if strips > 1 { i as f32 / 2.0 } else { 0.5 };
                let x = cx + (t - 0.5) * half_x * 1.7;
                self.emissive.box_full(
                    vec3(x, y - 0.10, cz + 0.45),
                    vec3(1.55, 0.035, 0.40),
                    Color::new(0.90, 0.92, 0.84, 1.0),
                );
            }
            let wall_x = match room {
                ChannelRoom::Cargo => 7.82,
                ChannelRoom::Bunk => 9.82,
                ChannelRoom::Observation => 7.82,
                ChannelRoom::Laundry => 9.82,
                ChannelRoom::Galley => 9.82,
                ChannelRoom::Drive => 7.82,
                ChannelRoom::Engine => 12.82,
                ChannelRoom::Common => 5.0,
            };
            for side in [-1.0f32, 1.0] {
                let wx = cx + side * wall_x;
                for k in [-1.0f32, 1.0] {
                    self.emissive.box_full(
                        vec3(wx, y * 0.46, cz + k * 2.2),
                        vec3(0.05, 0.30, 0.62),
                        match room {
                            ChannelRoom::Cargo => Color::new(0.90, 0.72, 0.34, 1.0),
                            ChannelRoom::Bunk => Color::new(1.0, 0.54, 0.16, 1.0),
                            ChannelRoom::Observation => Color::new(0.34, 0.72, 0.96, 1.0),
                            ChannelRoom::Laundry => Color::new(0.58, 0.96, 0.66, 1.0),
                            ChannelRoom::Galley => Color::new(1.0, 0.48, 0.12, 1.0),
                            ChannelRoom::Drive => Color::new(0.34, 0.78, 1.0, 1.0),
                            ChannelRoom::Engine => Color::new(1.0, 0.26, 0.06, 1.0),
                            ChannelRoom::Common => Color::new(0.62, 0.78, 0.74, 1.0),
                        },
                    );
                }
            }
            for i in 0..strips {
                let t = if strips > 1 {
                    i as f32 / (strips - 1) as f32
                } else {
                    0.5
                };
                let x = cx + (t - 0.5) * half_x * 1.55;
                self.emissive.box_full(
                    vec3(x, y, cz),
                    vec3(1.05, 0.045, 0.16),
                    match room {
                        ChannelRoom::Cargo => Color::new(0.86, 0.92, 0.86, 1.0),
                        ChannelRoom::Bunk => Color::new(1.0, 0.62, 0.24, 1.0),
                        ChannelRoom::Observation => Color::new(0.40, 0.72, 0.96, 1.0),
                        ChannelRoom::Laundry => Color::new(0.62, 0.96, 0.70, 1.0),
                        ChannelRoom::Galley => Color::new(1.0, 0.48, 0.14, 1.0),
                        ChannelRoom::Drive => Color::new(0.34, 0.74, 0.98, 1.0),
                        ChannelRoom::Engine => Color::new(1.0, 0.32, 0.08, 1.0),
                        ChannelRoom::Common => Color::new(0.62, 0.74, 0.72, 1.0),
                    },
                );
            }
        }
    }

    // ------------------------------------------------------------- structure

    fn shell(&mut self) {
        // Base deck and structural ceiling. Room floors and suspended ceilings
        // sit on top of this shell.
        floor_rect(
            &mut self.service,
            -DIESEL_HALF_X,
            -DIESEL_HALF_Z,
            DIESEL_HALF_X,
            DIESEL_HALF_Z,
            -0.03,
            0.34,
            Color::new(0.42, 0.42, 0.38, 1.0),
        );
        ceiling_rect(
            &mut self.service,
            -DIESEL_HALF_X,
            -DIESEL_HALF_Z,
            DIESEL_HALF_X,
            DIESEL_HALF_Z,
            DIESEL_CEILING,
            0.28,
            Color::new(0.28, 0.28, 0.26, 1.0),
        );

        // Outer hull is a real obstacle box, not just a quad.
        let hull = Color::new(0.24, 0.25, 0.23, 1.0);
        for (center, size) in [
            (
                vec3(0.0, DIESEL_WALL_H * 0.5, -DIESEL_HALF_Z + 0.3),
                vec3(DIESEL_HALF_X * 2.0, DIESEL_WALL_H, 0.6),
            ),
            (
                vec3(0.0, DIESEL_WALL_H * 0.5, DIESEL_HALF_Z - 0.3),
                vec3(DIESEL_HALF_X * 2.0, DIESEL_WALL_H, 0.6),
            ),
            (
                vec3(-DIESEL_HALF_X + 0.3, DIESEL_WALL_H * 0.5, 0.0),
                vec3(0.6, DIESEL_WALL_H, DIESEL_HALF_Z * 2.0),
            ),
            (
                vec3(DIESEL_HALF_X - 0.3, DIESEL_WALL_H * 0.5, 0.0),
                vec3(0.6, DIESEL_WALL_H, DIESEL_HALF_Z * 2.0),
            ),
        ] {
            solid_box(&mut self.service, &mut self.obstacles, center, size, hull);
        }
        // Heavy hull ribs visible in the open plenums and behind service glass.
        for z in (-20..=20).step_by(4) {
            for x in [-29.55f32, 29.55] {
                self.service.box_full(
                    vec3(x, 4.5, z as f32),
                    vec3(0.22, 8.8, 0.34),
                    Color::new(0.16, 0.17, 0.17, 1.0),
                );
            }
        }
        // Overhead crane rail and spine beams in the open cargo volume.
        self.trim.box_full(
            vec3(0.0, 8.30, 18.0),
            vec3(15.4, 0.20, 0.30),
            Color::new(0.12, 0.13, 0.13, 1.0),
        );
        self.trim.box_full(
            vec3(0.0, 8.48, 18.0),
            vec3(0.30, 0.20, 7.6),
            Color::new(0.12, 0.13, 0.13, 1.0),
        );
    }

    fn partitions(&mut self) {
        let white = pal::WHITE;
        let w = 0.34;

        // Cargo Bay 3. West door to Bunk, east door to the docking spine,
        // south arch to the Observation vestibule.
        wall_run_x(
            &mut self.wall[ChannelRoom::Cargo.index()],
            &mut self.obstacles,
            -8.0,
            14.0,
            22.0,
            &[(15.5, 17.5)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Cargo.index()],
            &mut self.obstacles,
            8.0,
            14.0,
            22.0,
            &[(16.0, 18.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Cargo.index()],
            &mut self.obstacles,
            14.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Bunk Room: east wall shared with Cargo and Observation; south door
        // to Galley; west wall has the loose-panel niche.
        wall_run_x(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            -8.0,
            4.0,
            20.0,
            &[(5.2, 6.8), (15.5, 17.5)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            4.0,
            -28.0,
            -8.0,
            &[(-19.0, -16.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            20.0,
            -28.0,
            -8.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            -28.0,
            4.0,
            20.0,
            &[(11.4, 12.4)],
            DIESEL_WALL_H,
            w,
            white,
        );
        // Rimmer's secret crawl niche beyond the west wall.
        for z in [11.0f32, 12.6] {
            solid_box(
                &mut self.wall[ChannelRoom::Bunk.index()],
                &mut self.obstacles,
                vec3(-29.15, 1.25, z),
                vec3(1.7, 2.5, 0.12),
                Color::new(0.16, 0.15, 0.13, 1.0),
            );
        }
        solid_box(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            vec3(-29.95, 1.25, 11.8),
            vec3(0.12, 2.5, 1.0),
            Color::new(0.16, 0.15, 0.13, 1.0),
        );
        floor_rect(
            &mut self.service,
            -29.95,
            11.0,
            -28.0,
            12.6,
            0.015,
            0.7,
            Color::new(0.22, 0.21, 0.18, 1.0),
        );

        // Observation Deck: north window wall with the cargo vestibule door,
        // south door to the Drive vestibule, east door to Laundry. The west
        // wall is the shared Bunk wall above.
        wall_run_z(
            &mut self.wall[ChannelRoom::Observation.index()],
            &mut self.obstacles,
            12.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Observation.index()],
            &mut self.obstacles,
            4.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Observation.index()],
            &mut self.obstacles,
            8.0,
            4.0,
            12.0,
            &[(7.0, 10.0)],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Cargo / Observation vestibule cheeks.
        for x in [-2.5f32, 2.5] {
            solid_box(
                &mut self.wall[ChannelRoom::Cargo.index()],
                &mut self.obstacles,
                vec3(x, DIESEL_WALL_H * 0.5, 13.0),
                vec3(0.24, DIESEL_WALL_H, 2.0),
                white,
            );
        }
        // Observation / Drive vestibule cheeks.
        for x in [-2.5f32, 2.5] {
            solid_box(
                &mut self.wall[ChannelRoom::Observation.index()],
                &mut self.obstacles,
                vec3(x, DIESEL_WALL_H * 0.5, 2.0),
                vec3(0.24, DIESEL_WALL_H, 4.0),
                white,
            );
        }

        // Laundry: west wall shared with Observation, north door to docking
        // spine, south door to the service gallery.
        wall_run_x(
            &mut self.wall[ChannelRoom::Laundry.index()],
            &mut self.obstacles,
            8.0,
            2.0,
            14.0,
            &[(7.0, 10.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Laundry.index()],
            &mut self.obstacles,
            14.0,
            8.0,
            28.0,
            &[(22.0, 25.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Laundry.index()],
            &mut self.obstacles,
            2.0,
            8.0,
            28.0,
            &[(22.0, 25.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Laundry.index()],
            &mut self.obstacles,
            28.0,
            2.0,
            14.0,
            &[(11.0, 12.6)],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Docking spine shell.
        wall_run_z(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            18.0,
            8.0,
            26.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            26.0,
            14.0,
            18.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Galley: west, south and shared east wall to Drive.
        wall_run_x(
            &mut self.wall[ChannelRoom::Galley.index()],
            &mut self.obstacles,
            -8.0,
            -8.0,
            4.0,
            &[(-6.0, -3.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Galley.index()],
            &mut self.obstacles,
            -8.0,
            -28.0,
            -8.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Galley.index()],
            &mut self.obstacles,
            -28.0,
            -8.0,
            4.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Drive Room: north and south walls, east service door.
        wall_run_z(
            &mut self.wall[ChannelRoom::Drive.index()],
            &mut self.obstacles,
            0.0,
            -8.0,
            8.0,
            &[(-2.5, 2.5)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Drive.index()],
            &mut self.obstacles,
            -12.0,
            -8.0,
            8.0,
            &[(-2.7, 2.7)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Drive.index()],
            &mut self.obstacles,
            8.0,
            -12.0,
            0.0,
            &[(-9.0, -6.0)],
            DIESEL_WALL_H,
            w,
            white,
        );

        // South service gallery and pump room.
        wall_run_x(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            26.0,
            -10.0,
            2.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            -10.0,
            8.0,
            26.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            -6.0,
            8.0,
            26.0,
            &[(11.0, 14.0)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Common.index()],
            &mut self.obstacles,
            22.0,
            -6.0,
            2.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Engine shell.
        wall_run_z(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            -12.0,
            -13.0,
            13.0,
            &[(-2.7, 2.7)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            -20.0,
            -13.0,
            13.0,
            &[(-2.7, 2.7)],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            -13.0,
            -20.0,
            -12.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            13.0,
            -20.0,
            -12.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );

        // Engine control room (west nook).
        wall_run_z(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            -16.0,
            -13.0,
            -9.0,
            &[],
            DIESEL_WALL_H,
            w,
            white,
        );
        wall_run_x(
            &mut self.wall[ChannelRoom::Engine.index()],
            &mut self.obstacles,
            -9.0,
            -20.0,
            -16.0,
            &[(-19.0, -17.2)],
            DIESEL_WALL_H,
            w,
            white,
        );
        // Control-room ceiling ledge.
        self.service.box_full(
            vec3(-11.0, 3.05, -18.0),
            vec3(4.0, 0.16, 4.0),
            Color::new(0.20, 0.21, 0.20, 1.0),
        );
    }

    fn floors_and_ceilings(&mut self) {
        // Room floors.
        for (room, x0, z0, x1, z1, uv) in [
            (ChannelRoom::Cargo, -7.9f32, 14.1, 7.9, 21.9, 0.56),
            (ChannelRoom::Bunk, -27.9, 4.1, -8.1, 19.9, 0.62),
            (ChannelRoom::Observation, -7.9, 4.1, 7.9, 11.9, 0.52),
            (ChannelRoom::Laundry, 8.1, 2.1, 27.9, 13.9, 0.62),
            (ChannelRoom::Galley, -27.9, -7.9, -8.1, 3.9, 0.66),
            (ChannelRoom::Drive, -7.9, -11.9, 7.9, -0.1, 0.52),
            (ChannelRoom::Engine, -12.9, -19.9, 12.9, -12.1, 0.52),
        ] {
            floor_rect(
                &mut self.floor[room.index()],
                x0,
                z0,
                x1,
                z1,
                0.0,
                uv,
                pal::WHITE,
            );
        }
        // Vestibules and service floors.
        for (x0, z0, x1, z1) in [
            (-2.4f32, 12.1f32, 2.4, 13.9),
            (-2.4, 0.1, 2.4, 3.9),
            (8.1, 14.1, 25.9, 17.9),
            (8.1, -9.9, 25.9, 1.9),
            (-12.9, -19.9, -9.1, -16.1),
        ] {
            floor_rect(
                &mut self.service,
                x0,
                z0,
                x1,
                z1,
                0.008,
                0.72,
                Color::new(0.48, 0.48, 0.44, 1.0),
            );
        }
        // Galley raised kitchen platform and freezer/pantry shelves sit on top.

        // Suspended ceilings. Each room gets its own height and trim.
        let dark = Color::new(0.12, 0.13, 0.12, 1.0);
        for (room, x0, z0, x1, z1, y) in [
            (ChannelRoom::Cargo, -7.9f32, 14.1, 7.9, 21.9, CARGO_CEIL),
            (ChannelRoom::Bunk, -27.9, 4.1, -8.1, 19.9, BUNK_CEIL),
            (ChannelRoom::Observation, -7.9, 4.1, 7.9, 11.9, OBS_CEIL),
            (ChannelRoom::Laundry, 8.1, 2.1, 27.9, 13.9, LAUNDRY_CEIL),
            (ChannelRoom::Galley, -27.9, -7.9, -8.1, 3.9, GALLEY_CEIL),
            (ChannelRoom::Drive, -7.9, -11.9, 7.9, -0.1, DRIVE_CEIL),
            (ChannelRoom::Engine, -12.9, -19.9, 12.9, -12.1, ENGINE_CEIL),
        ] {
            let _ = room;
            ceiling_rect(&mut self.ceiling, x0, z0, x1, z1, y, 0.34, pal::WHITE);
            // Coffer ribs so the ceiling reads in silhouette.
            let spacing = if y > 7.0 { 3.0 } else { 2.2 };
            let mut z = z0 + 1.2;
            while z < z1 - 0.5 {
                self.trim.box_full(
                    vec3((x0 + x1) * 0.5, y - 0.15, z),
                    vec3(x1 - x0 - 0.6, 0.22, 0.20),
                    dark,
                );
                z += spacing;
            }
        }
        for (x0, z0, x1, z1) in [
            (-2.4f32, 12.0f32, 2.4, 14.0),
            (-2.4, 0.0, 2.4, 4.0),
            (8.0, 14.0, 26.0, 18.0),
            (8.0, -10.0, 26.0, 2.0),
        ] {
            ceiling_rect(
                &mut self.ceiling,
                x0,
                z0,
                x1,
                z1,
                SERVICE_CEIL,
                0.55,
                pal::WHITE,
            );
        }
        ceiling_rect(
            &mut self.ceiling,
            -13.0,
            -20.0,
            -9.0,
            -16.0,
            3.1,
            0.8,
            pal::WHITE,
        );

        // Hazard borders identify thresholds and machine footprints.
        for (x0, z0, x1, z1) in [
            (-7.8f32, 14.2f32, 7.8, 14.7),
            (-7.8, 21.2, 7.8, 21.7),
            (-7.7, 15.6, -7.2, 17.4),
            (7.2, 16.1, 7.7, 17.9),
            (14.2, 1.9, 21.8, 2.25),
            (22.3, 1.9, 24.7, 2.25),
            (-7.8, -5.9, -7.3, -3.1),
            (-2.6, -12.1, 2.6, -11.75),
            (-2.6, -20.0, 2.6, -19.55),
        ] {
            floor_rect(&mut self.hazard, x0, z0, x1, z1, 0.018, 1.7, pal::WHITE);
        }
    }

    fn door_frames(&mut self) {
        let steel = Color::new(0.13, 0.14, 0.14, 1.0);
        let amber = Color::new(0.95, 0.56, 0.12, 1.0);
        let blue = Color::new(0.22, 0.64, 0.90, 1.0);
        let sodium = Color::new(0.95, 0.52, 0.18, 1.0);
        let yellow = Color::new(0.96, 0.78, 0.16, 1.0);
        let orange = Color::new(0.96, 0.30, 0.08, 1.0);
        for (x, z0, z1, accent) in [
            (-8.0, 15.5, 17.5, sodium),
            (-8.0, 8.0, 9.6, amber),
            (-8.0, 5.4, 6.6, blue),
            (8.0, 16.0, 18.0, yellow),
            (8.0, 7.0, 10.0, blue),
            (-8.0, -6.0, -3.0, orange),
            (8.0, -9.0, -6.0, blue),
            (-24.4, -6.7, -5.1, blue),
            (-9.0, -19.0, -17.2, orange),
        ] {
            door_trim_x(
                &mut self.trim,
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
            (4.0, -19.0, -16.0, sodium),
            (2.0, 22.0, 25.0, blue),
            (14.0, -2.5, 2.5, blue),
            (14.0, 22.0, 25.0, yellow),
            (12.0, -2.5, 2.5, blue),
            (4.0, -2.5, 2.5, blue),
            (0.0, -2.5, 2.5, blue),
            (-6.0, 11.0, 14.0, blue),
            (-12.0, -2.7, 2.7, orange),
            (-20.0, -2.7, 2.7, orange),
        ] {
            if x1 <= x0 {
                continue;
            }
            door_trim_z(
                &mut self.trim,
                &mut self.emissive,
                &mut self.hazard,
                z,
                x0,
                x1,
                DIESEL_DOOR_H,
                accent,
            );
        }
        // Blast-door surrounds.
        for (center, size) in [
            (vec3(0.0, 2.0, -11.82), vec3(6.8, 0.35, 0.30)),
            (vec3(0.0, 2.0, -19.82), vec3(6.8, 0.35, 0.30)),
        ] {
            self.trim.box_full(center, size, steel);
        }
    }

    // -------------------------------------------------------------- cargo bay

    fn cargo_bay(&mut self, rng: &mut Rng) {
        let amber = Color::new(0.95, 0.68, 0.16, 1.0);
        let cold = Color::new(0.52, 0.74, 0.82, 1.0);
        let rail = Color::new(0.22, 0.23, 0.20, 1.0);

        // The Stargbug-like nose from the original bay is gone: this is a
        // working container yard now. Two container canyons frame the aisle.
        // One tall container stack on the east side and a low, wide container
        // on the west. The Cargo↔Bunk and Cargo↔spine door lanes stay clear.
        for (x, z, sx, sz, sy) in [
            (5.65f32, 20.35f32, 2.35f32, 1.7f32, 2.2f32),
            (5.65, 20.35, 1.85, 1.35, 3.05),
        ] {
            place_crate(
                &mut self.crates,
                &mut self.obstacles,
                vec3(x, if sy > 2.5 { 2.2 } else { 0.0 }, z),
                vec3(sx, if sy > 2.5 { 0.85 } else { sy }, sz),
                rng.usize(3) as u8,
            );
        }
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(-5.7, 0.0, 18.25),
            vec3(2.4, 1.1, 1.0),
            rng.usize(3) as u8,
        );
        // A central pallet breaks the old straight spawn-to-arch lane.
        place_crate(
            &mut self.crates,
            &mut self.obstacles,
            vec3(0.0, 0.0, 17.0),
            vec3(1.8, 1.0, 1.0),
            rng.usize(3) as u8,
        );
        // Low cover in the aisle; the central spawn-to-door lane stays clear.
        for (x, z, sx, sz, sy) in [
            (-3.4f32, 18.5f32, 1.15f32, 0.9f32, 0.85f32),
            (2.9, 15.1, 1.35, 0.95, 1.0),
            (3.3, 19.2, 1.2, 0.9, 0.9),
            (-2.4, 20.4, 1.0, 0.8, 0.7),
        ] {
            place_crate(
                &mut self.crates,
                &mut self.obstacles,
                vec3(x, 0.0, z),
                vec3(sx, sy, sz),
                rng.usize(3) as u8,
            );
        }

        // Compact loading-office mezzanine on the north-west wall. The first
        // flight runs east-to-west along z=19.8; a second flight climbs to the
        // 4.4 m gantry along the wall. Both leave the Bunk door lane clear.
        self.platform(
            vec3(-5.9, 0.0, 20.9),
            vec2(2.0, 0.85),
            2.2,
            Color::new(0.20, 0.21, 0.18, 1.0),
        );
        self.stairs(
            vec3(-3.8, 0.0, 19.8),
            Vec3::NEG_X,
            1.05,
            8,
            0.275,
            0.43,
            rail,
        );
        self.railing(vec3(-7.8, 0.0, 20.05), vec3(-7.8, 0.0, 21.8), 2.2, rail);
        self.railing(vec3(-7.8, 0.0, 20.05), vec3(-4.0, 0.0, 20.05), 2.2, rail);
        // Warm lit office window facing the bay.
        self.emissive.box_full(
            vec3(-5.9, 2.92, 20.00),
            vec3(3.0, 1.1, 0.05),
            Color::new(1.0, 0.66, 0.26, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-5.9, 2.8, 19.7),
            size: 1.6,
            color: Color::new(1.0, 0.52, 0.14, 0.12),
            phase: 0.7,
            pulse: 0.1,
        });
        add_diesel_sign(
            &mut self.sign,
            vec3(-7.84, 4.35, 18.2),
            std::f32::consts::FRAC_PI_2,
            4.6,
            1.1,
            0,
        );
        // Office window frame and desk.
        self.trim.box_full(
            vec3(-5.9, 2.95, 20.02),
            vec3(3.9, 1.5, 0.10),
            Color::new(0.10, 0.11, 0.11, 1.0),
        );
        for x in [-7.6f32, -5.9, -4.2] {
            self.trim.box_full(
                vec3(x, 2.95, 19.95),
                vec3(0.07, 1.5, 0.07),
                Color::new(0.20, 0.22, 0.20, 1.0),
            );
        }
        self.prop.box_full(
            vec3(-5.4, 2.70, 21.2),
            vec3(2.2, 0.10, 0.6),
            Color::new(0.24, 0.22, 0.18, 1.0),
        );
        for x in [-6.3f32, -4.5] {
            self.prop.box_full(
                vec3(x, 2.48, 21.2),
                vec3(0.12, 0.5, 0.5),
                Color::new(0.16, 0.16, 0.14, 1.0),
            );
        }
        self.prop.box_full(
            vec3(-5.0, 2.86, 21.3),
            vec3(0.45, 0.24, 0.30),
            Color::new(0.55, 0.50, 0.40, 1.0),
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(-5.9, 3.72, 21.82),
            std::f32::consts::PI,
            2.9,
            0.8,
            7,
        );
        // Office clutter: manifest papers, a dropped glove and a mug.
        for i in 0..6 {
            self.decal.box_full(
                vec3(-6.4 + i as f32 * 0.32, 2.78 + (i % 2) as f32 * 0.02, 20.8),
                vec3(0.24, 0.01, 0.18),
                Color::new(0.72, 0.68, 0.56, 1.0),
            );
        }
        self.prop.box_full(
            vec3(-5.1, 2.80, 20.9),
            vec3(0.16, 0.10, 0.12),
            Color::new(0.22, 0.24, 0.20, 1.0),
        );
        self.emissive.box_full(
            vec3(-4.6, 2.86, 21.3),
            vec3(0.16, 0.04, 0.16),
            Color::new(0.92, 0.54, 0.16, 1.0),
        );

        // Second flight from the office roof to the gantry.
        self.stairs_at(
            vec3(-4.0, 0.0, 21.0),
            Vec3::X,
            1.0,
            8,
            0.275,
            0.58,
            2.2,
            rail,
        );
        self.catwalk(
            vec3(4.4, 0.0, 21.1),
            vec2(3.5, 0.62),
            4.4,
            Color::new(0.20, 0.21, 0.18, 1.0),
        );
        self.railing(vec3(1.4, 0.0, 20.5), vec3(7.4, 0.0, 20.5), 4.4, rail);
        for x in [1.4f32, 7.4] {
            self.trim
                .box_full(vec3(x, 2.2, 21.1), vec3(0.12, 4.4, 0.12), rail);
        }
        // Gantry overlook lamp and a maintenance box.
        self.emissive
            .box_full(vec3(4.4, 5.25, 21.1), vec3(1.2, 0.08, 0.18), amber);
        self.glows.push(Glow {
            pos: vec3(4.4, 5.05, 21.0),
            size: 1.7,
            color: Color::new(1.0, 0.58, 0.18, 0.16),
            phase: 0.3,
            pulse: 0.2,
        });

        // North-wall wash and a high-bay skylight strip the darkest part of
        // the loading cathedral without another room-load of geometry.
        for x in [-3.0f32, 3.0] {
            self.trim.cylinder_between(
                vec3(x, 8.85, 21.4),
                vec3(x, 5.8, 21.4),
                0.03,
                5,
                Color::new(0.10, 0.11, 0.11, 1.0),
                false,
            );
            self.emissive.box_full(
                vec3(x, 5.72, 21.4),
                vec3(0.6, 0.10, 0.4),
                Color::new(0.94, 0.82, 0.56, 1.0),
            );
            add_work_lamp(
                &mut self.prop,
                &mut self.emissive,
                &mut self.glows,
                vec3(x, 5.1, 21.4),
                Color::new(0.94, 0.74, 0.40, 1.0),
                x + 4.0,
            );
        }
        self.emissive.box_full(
            vec3(0.0, 8.80, 18.0),
            vec3(5.6, 0.04, 1.4),
            Color::new(0.86, 0.90, 0.84, 1.0),
        );
        for x in [-3.8f32, 0.0, 3.8] {
            self.emissive.box_full(
                vec3(x, 7.95, 21.70),
                vec3(1.4, 0.06, 0.20),
                Color::new(0.96, 0.72, 0.34, 1.0),
            );
        }
        self.glows.push(Glow {
            pos: vec3(0.0, 6.55, 21.1),
            size: 2.2,
            color: Color::new(1.0, 0.68, 0.26, 0.12),
            phase: 1.0,
            pulse: 0.08,
        });

        // Overhead crane and the hanging claw: the room's signature landmark.
        self.trim.box_full(
            vec3(0.0, 8.05, 18.0),
            vec3(1.5, 0.42, 1.4),
            Color::new(0.18, 0.19, 0.17, 1.0),
        );
        for (x, z) in [
            (-0.55f32, -0.45f32),
            (0.55, -0.45),
            (-0.55, 0.45),
            (0.55, 0.45),
        ] {
            self.trim.cylinder_between(
                vec3(x, 7.85, 18.0 + z),
                vec3(x * 0.55, 5.20, 18.0 + z * 0.55),
                0.035,
                5,
                steel(),
                false,
            );
        }
        self.prop.box_full(
            vec3(0.0, 5.10, 18.0),
            vec3(1.25, 0.45, 0.95),
            Color::new(0.86, 0.56, 0.12, 1.0),
        );
        for (x, z) in [(-0.5f32, -0.35f32), (0.5, -0.35), (-0.5, 0.35), (0.5, 0.35)] {
            self.prop.cylinder_between(
                vec3(x, 4.95, 18.0 + z),
                vec3(x * 1.55, 4.10, 18.0 + z * 1.3),
                0.11,
                7,
                Color::new(0.92, 0.62, 0.14, 1.0),
                false,
            );
        }
        self.hazard
            .box_full(vec3(0.0, 5.01, 17.50), vec3(1.05, 0.14, 0.04), pal::WHITE);
        self.emissive.box_full(
            vec3(0.0, 4.87, 18.0),
            vec3(0.36, 0.08, 0.26),
            Color::new(1.0, 0.24, 0.06, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(0.0, 4.70, 18.0),
            size: 2.2,
            color: Color::new(1.0, 0.36, 0.08, 0.20),
            phase: 1.2,
            pulse: 0.45,
        });
        // High Cargo Bay 3 sign, visible over the office and gantry, plus a
        // second reading on the east wall for players looking across the bay.
        add_diesel_sign(
            &mut self.sign,
            vec3(0.0, 6.65, 21.82),
            std::f32::consts::PI,
            7.4,
            1.3,
            0,
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(7.82, 4.55, 18.6),
            -std::f32::consts::FRAC_PI_2,
            4.8,
            1.15,
            0,
        );

        // Work lights, beacons and the cold dock lamps.
        for (pos, phase) in [
            (vec3(-6.6, 8.55, 15.2), 0.4f32),
            (vec3(6.6, 8.55, 15.2), 1.4),
            (vec3(-6.6, 8.55, 20.6), 2.2),
            (vec3(6.6, 8.55, 20.6), 3.1),
        ] {
            let pos = vec3(pos.x, 5.35, pos.z);
            self.trim.cylinder_between(
                vec3(pos.x, 8.85, pos.z),
                pos + Vec3::Y * 0.35,
                0.035,
                5,
                Color::new(0.10, 0.11, 0.11, 1.0),
                false,
            );
            add_work_lamp(
                &mut self.prop,
                &mut self.emissive,
                &mut self.glows,
                pos,
                cold,
                phase,
            );
        }
        for (pos, phase) in [(vec3(-7.2, 3.1, 19.8), 0.9f32), (vec3(7.2, 4.9, 18.8), 2.1)] {
            self.emissive.box_full(pos, vec3(0.45, 0.12, 0.18), amber);
            self.glows.push(Glow {
                pos: pos - Vec3::Y * 0.18,
                size: 1.1,
                color: Color::new(1.0, 0.58, 0.16, 0.14),
                phase,
                pulse: 0.3,
            });
        }

        // Mid-air work lamps over the aisle give the bay a human-scale layer
        // of light between the floor and the gantry.
        for (x, z, phase, c) in [(-0.2f32, 16.4f32, 0.2f32, cold), (0.4, 19.7, 1.7, amber)] {
            self.trim.cylinder_between(
                vec3(x, 8.85, z),
                vec3(x, 4.55, z),
                0.028,
                5,
                Color::new(0.10, 0.11, 0.11, 1.0),
                false,
            );
            add_work_lamp(
                &mut self.prop,
                &mut self.emissive,
                &mut self.glows,
                vec3(x, 4.55, z),
                c,
                phase,
            );
        }
        // Long sodium wall strips break up the tall side walls.
        for side in [-1.0f32, 1.0] {
            for y in [2.9f32, 5.3] {
                self.emissive.box_full(
                    vec3(side * 7.82, y, 18.0),
                    vec3(0.06, 0.16, 6.2),
                    Color::new(0.96, 0.62, 0.20, 1.0),
                );
            }
        }

        // Smuggler's den: a false container face on the east stack, with a
        // warm light spill and Lister's stash behind it.
        self.prop.box_full(
            vec3(7.28, 1.1, 19.1),
            vec3(0.22, 2.05, 1.25),
            Color::new(0.24, 0.28, 0.17, 1.0),
        );
        self.prop.box_full(
            vec3(6.55, 1.1, 19.75),
            vec3(1.4, 2.05, 0.18),
            Color::new(0.24, 0.28, 0.17, 1.0),
        );
        self.emissive.box_full(
            vec3(7.20, 0.16, 19.1),
            vec3(0.10, 0.04, 0.8),
            Color::new(1.0, 0.46, 0.12, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(7.15, 0.65, 19.1),
            size: 0.85,
            color: Color::new(1.0, 0.42, 0.10, 0.20),
            phase: 0.8,
            pulse: 0.22,
        });
        self.prop.box_full(
            vec3(7.18, 0.55, 19.15),
            vec3(0.38, 0.5, 0.62),
            Color::new(0.30, 0.22, 0.12, 1.0),
        );
        self.prop.box_full(
            vec3(7.16, 0.86, 18.78),
            vec3(0.16, 0.28, 0.16),
            Color::new(0.16, 0.30, 0.32, 1.0),
        );

        // Office maintenance hatch clue.
        for (x, z) in [
            (-7.4f32, 21.55f32),
            (-4.4, 21.55),
            (-7.4, 18.9),
            (-4.4, 18.9),
        ] {
            self.trim
                .box_full(vec3(x, 3.55, z), vec3(0.12, 0.12, 0.12), steel());
        }
        self.trim.box_full(
            vec3(-5.9, 3.55, 21.75),
            vec3(2.4, 0.50, 0.10),
            Color::new(0.22, 0.21, 0.17, 1.0),
        );
        self.emissive.box_full(
            vec3(-5.9, 3.62, 21.69),
            vec3(0.35, 0.05, 0.03),
            Color::new(0.30, 0.70, 0.85, 1.0),
        );

        // Wall and floor story dressing.
        add_cargo_net(
            &mut self.prop,
            vec3(-7.82, 2.35, 18.0),
            std::f32::consts::FRAC_PI_2,
            4.6,
            2.5,
            Color::new(0.20, 0.20, 0.15, 1.0),
        );
        add_decals_row(
            &mut self.decal,
            vec3(-7.8, 1.55, 18.8),
            std::f32::consts::FRAC_PI_2,
            &[1, 0, 5],
        );
        add_wall_vent(
            &mut self.prop,
            vec3(7.82, 3.30, 21.1),
            -std::f32::consts::FRAC_PI_2,
            1.4,
            0.8,
            steel(),
            Color::new(0.08, 0.09, 0.09, 1.0),
        );
        add_extinguisher(
            &mut self.prop,
            vec3(-7.82, 0.0, 14.9),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
        add_tool_cart(
            &mut self.prop,
            &mut self.obstacles,
            vec3(6.4, 0.0, 14.9),
            0.3,
            steel(),
            Color::new(0.09, 0.10, 0.10, 1.0),
            amber,
        );
        add_barrel(
            &mut self.prop,
            &mut self.obstacles,
            vec3(-7.2, 0.0, 14.7),
            0.26,
            0.9,
            Color::new(0.25, 0.27, 0.18, 1.0),
            amber,
        );
        add_decal(&mut self.decal, vec3(0.0, 2.2, 14.18), 0.0, 2.2, 0.9, 13);
        // “NO SMOKING” beside a scorched wall.
        add_decal(
            &mut self.decal,
            vec3(5.9, 2.4, 21.80),
            std::f32::consts::PI,
            1.25,
            0.56,
            12,
        );
        self.decal.box_full(
            vec3(5.9, 2.0, 21.78),
            vec3(1.4, 1.1, 0.015),
            Color::new(0.08, 0.07, 0.06, 1.0),
        );

        self.vents.push(vec3(-3.4, 0.0, 17.2));
        self.vents.push(vec3(4.8, 0.0, 19.8));
        self.floor_vent(vec3(-3.4, 0.0, 17.2));
        self.floor_vent(vec3(4.8, 0.0, 19.8));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Cargo,
            name: "cargo claw",
            pos: vec3(0.0, 5.10, 18.0),
            approach: vec3(0.0, 1.7, 15.2),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Cargo,
            name: "SMUGGLER'S DEN",
            hint: "The false container edge is warmer than the rest of the stack.",
            pos: vec3(7.12, 0.5, 19.1),
            reward: SecretReward::WeaponMod,
            radius: 1.15,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Cargo,
            name: "OFFICE HATCH",
            hint: "A cable run ends at the ceiling plate above the loading office.",
            pos: vec3(-5.9, 2.7, 21.0),
            reward: SecretReward::Score,
            radius: 1.6,
        });
    }

    // --------------------------------------------------------------- bunk room

    fn bunk_room(&mut self) {
        let frame = Color::new(0.22, 0.23, 0.20, 1.0);
        let mattress = Color::new(0.36, 0.38, 0.29, 1.0);
        let locker = Color::new(0.25, 0.28, 0.24, 1.0);
        let dark = Color::new(0.09, 0.10, 0.09, 1.0);
        let sodium = Color::new(1.0, 0.58, 0.18, 1.0);

        // Central structural column. The room wraps around it.
        solid_box(
            &mut self.wall[ChannelRoom::Bunk.index()],
            &mut self.obstacles,
            vec3(-18.0, 1.825, 11.0),
            vec3(2.2, 3.65, 2.2),
            Color::new(0.24, 0.23, 0.19, 1.0),
        );
        for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            self.trim.box_full(
                vec3(-18.0 + sx * 1.12, 0.35, 11.0 + sz * 1.12),
                vec3(0.20, 0.7, 0.20),
                dark,
            );
        }
        // Sign and hanging lamp on the column.
        add_diesel_sign(
            &mut self.sign,
            vec3(-16.88, 2.72, 11.0),
            std::f32::consts::FRAC_PI_2,
            2.0,
            0.64,
            1,
        );
        self.trim
            .box_full(vec3(-18.0, 3.55, 11.0), vec3(0.08, 0.22, 0.08), dark);
        let lamp = vec3(-18.0, 3.18, 11.0);
        self.trim.cylinder_between(
            vec3(lamp.x, BUNK_CEIL - 0.02, lamp.z),
            lamp + Vec3::Y * 0.24,
            0.035,
            5,
            dark,
            false,
        );
        self.prop.frustum_smooth(
            lamp + Vec3::Y * 0.06,
            0.40,
            0.10,
            0.22,
            12,
            Color::new(0.28, 0.26, 0.18, 1.0),
            false,
            false,
        );
        self.emissive.box_full(
            lamp,
            vec3(0.42, 0.03, 0.42),
            Color::new(1.0, 0.72, 0.32, 1.0),
        );
        self.glows.push(Glow {
            pos: lamp - Vec3::Y * 0.10,
            size: 2.1,
            color: Color::new(1.0, 0.48, 0.14, 0.16),
            phase: 0.5,
            pulse: 0.10,
        });

        // Four personalised bunks.
        self.bunk_bed(
            vec3(-26.75, 0.0, 6.4),
            std::f32::consts::FRAC_PI_2,
            frame,
            mattress,
            Color::new(0.34, 0.24, 0.14, 1.0),
        );
        // Lister's mess: clothes, cans, a poster.
        for (x, z, c) in [
            (-26.3f32, 5.6f32, Color::new(0.36, 0.28, 0.16, 1.0)),
            (-26.5, 7.2, Color::new(0.22, 0.26, 0.18, 1.0)),
            (-25.9, 6.9, Color::new(0.30, 0.16, 0.12, 1.0)),
        ] {
            self.prop
                .box_full(vec3(x, 0.22, z), vec3(0.4, 0.22, 0.32), c);
        }
        self.bunk_bed(
            vec3(-26.75, 0.0, 9.3),
            std::f32::consts::FRAC_PI_2,
            frame,
            mattress,
            Color::new(0.30, 0.32, 0.27, 1.0),
        );
        self.bunk_bed(
            vec3(-26.75, 0.0, 14.0),
            std::f32::consts::FRAC_PI_2,
            frame,
            mattress,
            Color::new(0.24, 0.20, 0.28, 1.0),
        );
        self.bunk_bed(
            vec3(-23.2, 0.0, 18.85),
            0.0,
            frame,
            mattress,
            Color::new(0.22, 0.30, 0.22, 1.0),
        );
        // Cat's mirror-and-wardrobe shrine.
        self.prop.box_full(
            vec3(-26.7, 0.9, 16.3),
            vec3(0.5, 1.8, 1.0),
            Color::new(0.30, 0.24, 0.30, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(-26.7, 0.9, 16.3),
            vec3(0.7, 1.8, 1.2),
        ));
        for y in [1.2f32, 1.8] {
            self.emissive.box_full(
                vec3(-26.42, y, 16.3),
                vec3(0.03, 0.5, 0.8),
                Color::new(0.70, 0.78, 0.86, 1.0),
            );
        }
        // Kryten charging alcove.
        for x in [-25.0f32, -21.6] {
            self.prop.box_full(
                vec3(x, 1.0, 19.75),
                vec3(0.16, 2.0, 0.28),
                Color::new(0.26, 0.28, 0.24, 1.0),
            );
        }
        self.emissive.box_full(
            vec3(-23.2, 1.35, 19.85),
            vec3(2.9, 0.06, 0.05),
            Color::new(0.30, 0.75, 0.82, 1.0),
        );

        // Lockers and footlockers.
        for (x, z, yaw) in [
            (-26.2, 19.35, std::f32::consts::PI),
            (-24.2, 19.35, std::f32::consts::PI),
            (-12.0, 19.35, std::f32::consts::PI),
            (-9.9, 19.35, std::f32::consts::PI),
            (-8.42, 12.2, -std::f32::consts::FRAC_PI_2),
            (-8.42, 18.4, -std::f32::consts::FRAC_PI_2),
        ] {
            add_locker(
                &mut self.prop,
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
        for (x, z) in [(-24.8f32, 4.35f32), (-22.6, 4.35), (-15.5, 4.35)] {
            add_locker(
                &mut self.prop,
                &mut self.obstacles,
                vec3(x, 0.0, z),
                0.0,
                1.1,
                0.5,
                1.3,
                Color::new(0.22, 0.24, 0.20, 1.0),
                dark,
            );
        }

        // Tiny kitchenette and the curry ring that never came off.
        self.prop.box_full(
            vec3(-12.1, 0.44, 6.1),
            vec3(2.1, 0.88, 1.1),
            Color::new(0.28, 0.28, 0.24, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(-12.1, 0.44, 6.1),
            vec3(2.1, 0.88, 1.1),
        ));
        self.trim
            .box_full(vec3(-12.1, 0.90, 6.1), vec3(2.2, 0.06, 1.2), steel());
        self.emissive.box_full(
            vec3(-11.5, 0.94, 6.1),
            vec3(0.35, 0.015, 0.35),
            Color::new(0.62, 0.38, 0.14, 1.0),
        );
        self.prop.box_full(
            vec3(-12.5, 1.04, 6.0),
            vec3(0.28, 0.24, 0.24),
            Color::new(0.30, 0.32, 0.28, 1.0),
        );
        add_decal(
            &mut self.decal,
            vec3(-8.18, 2.4, 6.1),
            -std::f32::consts::FRAC_PI_2,
            1.0,
            0.5,
            15,
        );

        // Shower stall in the north-west corner: Skutter ambush point.
        for (center, size) in [
            (vec3(-27.85, 1.15, 16.9), vec3(0.12, 2.3, 1.8)),
            (vec3(-25.6, 1.15, 16.9), vec3(0.12, 2.3, 1.8)),
            (vec3(-26.7, 1.15, 16.05), vec3(2.3, 2.3, 0.12)),
        ] {
            solid_box(
                &mut self.wall[ChannelRoom::Bunk.index()],
                &mut self.obstacles,
                center,
                size,
                Color::new(0.30, 0.33, 0.30, 1.0),
            );
        }
        self.prop.cylinder_between(
            vec3(-26.7, 2.2, 17.0),
            vec3(-26.7, 2.0, 17.0),
            0.16,
            8,
            steel(),
            false,
        );
        self.emissive.box_full(
            vec3(-26.7, 0.025, 16.8),
            vec3(0.7, 0.02, 0.7),
            Color::new(0.18, 0.32, 0.28, 1.0),
        );

        // Fuse pedestal on the aisle side of the column.
        add_fuse_pedestal(
            &mut self.prop,
            &mut self.emissive,
            &mut self.glows,
            vec3(-18.0, 0.0, 12.2),
            Color::new(1.0, 0.78, 0.28, 1.0),
            0.4,
        );

        // Warm ceiling strips and a tiny red emergency lamp.
        for z in [6.8f32, 11.0, 15.2, 18.6] {
            self.emissive.box_full(
                vec3(-21.0, BUNK_CEIL - 0.10, z),
                vec3(4.0, 0.05, 0.18),
                sodium,
            );
            self.glows.push(Glow {
                pos: vec3(-21.0, BUNK_CEIL - 0.25, z),
                size: 1.4,
                color: Color::new(1.0, 0.48, 0.12, 0.10),
                phase: z,
                pulse: 0.12,
            });
        }
        self.emissive.box_full(
            vec3(-16.8, BUNK_CEIL - 0.35, 8.0),
            vec3(0.24, 0.10, 0.5),
            Color::new(0.95, 0.12, 0.05, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-16.8, BUNK_CEIL - 0.5, 8.0),
            size: 0.9,
            color: Color::new(1.0, 0.12, 0.04, 0.14),
            phase: 0.8,
            pulse: 0.4,
        });

        // Faded posters and Rimmer's inspection chart.
        for (z, cell) in [(7.8f32, 0u8), (11.9, 1), (17.0, 5)] {
            add_poster_frame(
                &mut self.prop,
                &mut self.decal,
                vec3(-27.72, 2.40, z),
                std::f32::consts::FRAC_PI_2,
                0.95,
                0.72,
                cell,
                dark,
            );
        }
        add_decal(
            &mut self.decal,
            vec3(-8.18, 2.55, 13.2),
            -std::f32::consts::FRAC_PI_2,
            1.15,
            0.62,
            12,
        );
        add_wall_vent(
            &mut self.prop,
            vec3(-18.0, 3.30, 4.18),
            0.0,
            1.4,
            0.8,
            steel(),
            Color::new(0.08, 0.09, 0.09, 1.0),
        );
        add_junction_box(
            &mut self.prop,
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

        // Loose panel clue: screws undone, cool light spill, cable run.
        self.trim.box_full(
            vec3(-27.72, 2.2, 11.9),
            vec3(0.10, 2.0, 1.0),
            Color::new(0.20, 0.19, 0.15, 1.0),
        );
        self.emissive.box_full(
            vec3(-27.68, 0.08, 11.9),
            vec3(0.05, 0.03, 0.9),
            Color::new(0.24, 0.48, 0.42, 1.0),
        );
        add_cable_run(
            &mut self.prop,
            vec3(-27.6, 3.25, 11.9),
            vec3(-18.0, 3.30, 11.9),
            0.18,
            0.03,
            Color::new(0.10, 0.13, 0.14, 1.0),
        );
        self.emissive.box_full(
            vec3(-29.4, 1.4, 11.9),
            vec3(0.55, 0.06, 0.06),
            Color::new(0.24, 0.62, 0.68, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-29.3, 1.3, 11.9),
            size: 0.75,
            color: Color::new(0.22, 0.58, 0.62, 0.14),
            phase: 1.6,
            pulse: 0.12,
        });

        self.vents.push(vec3(-21.8, 0.0, 14.4));
        self.floor_vent(vec3(-21.8, 0.0, 14.4));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Bunk,
            name: "crew column and lamp",
            pos: vec3(-18.0, 3.16, 11.0),
            approach: vec3(-7.4, 1.7, 16.6),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Bunk,
            name: "RIMMER'S DIARY",
            hint: "The loose panel behind Rimmer's bunk has been unscrewed from the inside.",
            pos: vec3(-29.3, 0.6, 11.9),
            reward: SecretReward::Lore,
            radius: 1.0,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Bunk,
            name: "LISTER'S STASH",
            hint: "A curry-stained hatch under the bottom bunk does not match the frame.",
            pos: vec3(-25.9, 0.5, 6.4),
            reward: SecretReward::Health,
            radius: 1.7,
        });
    }

    // --------------------------------------------------------- observation deck

    fn observation_deck(&mut self) {
        let steel = steel();
        let dark = Color::new(0.08, 0.10, 0.12, 1.0);
        let blue = Color::new(0.18, 0.52, 0.78, 1.0);
        let holly = Color::new(0.24, 0.68, 0.98, 1.0);
        let bench_blue = Color::new(0.13, 0.24, 0.33, 1.0);

        // Panoramic starfield on the north wall, split by the cargo door.
        for (cx, w) in [(-5.25f32, 5.0f32), (5.25, 5.0)] {
            textured_panel(
                &mut self.glass,
                vec3(cx, 2.55, 11.80),
                std::f32::consts::PI,
                w,
                2.6,
                1.9,
                0.95,
                pal::WHITE,
                false,
            );
        }
        // East-wall view slots flank the laundry door.
        for (z, w) in [(5.6f32, 1.6f32), (11.1, 1.4)] {
            textured_panel(
                &mut self.glass,
                vec3(7.82, 3.75, z),
                -std::f32::consts::FRAC_PI_2,
                w,
                1.2,
                1.4,
                0.6,
                pal::WHITE,
                false,
            );
        }
        // Window frames.
        for (center, size) in [
            (vec3(0.0, 1.20, 11.78), vec3(15.2, 0.16, 0.16)),
            (vec3(0.0, 3.85, 11.78), vec3(15.2, 0.12, 0.14)),
        ] {
            self.trim.box_full(center, size, dark);
        }
        for x in [-7.6f32, -2.55, 2.55, 7.6] {
            self.trim
                .box_full(vec3(x, 2.55, 11.77), vec3(0.12, 2.65, 0.14), dark);
        }
        self.trim
            .box_full(vec3(7.80, 3.55, 8.5), vec3(0.12, 1.5, 9.2), dark);

        // Central orrery: rings, planets and the red dwarf. This is the
        // landmark visible from both entrances.
        self.trim.cylinder_between(
            vec3(0.0, 5.10, 8.0),
            vec3(0.0, 3.95, 8.0),
            0.04,
            6,
            dark,
            false,
        );
        add_ring(
            &mut self.prop,
            vec3(0.0, 3.28, 8.0),
            1.55,
            0.055,
            24,
            Color::new(0.30, 0.42, 0.48, 1.0),
            false,
        );
        add_ring(
            &mut self.prop,
            vec3(0.0, 3.28, 8.0),
            1.98,
            0.035,
            28,
            Color::new(0.22, 0.30, 0.36, 1.0),
            false,
        );
        // Tilted orbit ring: approximated with a rotated box ring.
        let mut orbit = MeshBuilder::new();
        orbit.cylinder_between(
            vec3(-2.1, 0.0, 0.0),
            vec3(2.1, 0.0, 0.0),
            0.032,
            6,
            Color::new(0.30, 0.48, 0.52, 1.0),
            false,
        );
        self.prop.append(
            &orbit,
            Mat4::from_translation(vec3(0.0, 3.28, 8.0))
                * Mat4::from_rotation_z(0.42)
                * Mat4::from_rotation_y(0.6),
        );
        for (p, r, c) in [
            (
                vec3(-1.55, 3.28, 8.0),
                0.30f32,
                Color::new(0.62, 0.48, 0.28, 1.0),
            ),
            (
                vec3(1.25, 3.65, 7.75),
                0.22,
                Color::new(0.28, 0.44, 0.62, 1.0),
            ),
            (
                vec3(0.45, 3.05, 8.65),
                0.18,
                Color::new(0.46, 0.50, 0.38, 1.0),
            ),
        ] {
            self.prop.sphere_smooth(p, r, 10, 7, c, false);
        }
        self.prop.sphere_smooth(
            vec3(-0.15, 3.32, 8.0),
            0.42,
            12,
            8,
            Color::new(0.55, 0.10, 0.06, 1.0),
            true,
        );
        self.emissive.box_full(
            vec3(-0.15, 3.32, 8.0),
            vec3(0.62, 0.62, 0.62),
            Color::new(1.0, 0.16, 0.06, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-0.15, 3.32, 8.0),
            size: 2.0,
            color: Color::new(1.0, 0.18, 0.06, 0.18),
            phase: 0.4,
            pulse: 0.2,
        });
        self.glows.push(Glow {
            pos: vec3(-4.6, 2.5, 11.5),
            size: 3.4,
            color: Color::new(0.30, 0.48, 0.90, 0.08),
            phase: 0.2,
            pulse: 0.05,
        });
        // Saucer silhouette beyond the glass, moving only in the player's
        // imagination (a static story silhouette).
        self.prop.frustum_smooth(
            vec3(2.2, 3.35, 11.68),
            0.55,
            0.22,
            0.22,
            14,
            Color::new(0.10, 0.12, 0.14, 1.0),
            false,
            true,
        );
        self.emissive.box_full(
            vec3(2.2, 3.58, 11.64),
            vec3(0.7, 0.035, 0.08),
            Color::new(0.55, 0.72, 0.82, 1.0),
        );

        // Seating and the abandoned chess table.
        for x in [-4.2f32, 4.2] {
            add_bench(
                &mut self.prop,
                &mut self.obstacles,
                vec3(x, 0.0, 9.6),
                std::f32::consts::PI,
                2.8,
                0.60,
                bench_blue,
                steel,
            );
        }
        add_bench(
            &mut self.prop,
            &mut self.obstacles,
            vec3(4.6, 0.0, 4.75),
            0.0,
            3.8,
            0.58,
            Color::new(0.15, 0.27, 0.34, 1.0),
            steel,
        );
        let table = vec3(-2.5, 0.0, 6.6);
        self.prop.cylinder_between(
            table + Vec3::Y * 0.44,
            table + Vec3::Y * 0.52,
            0.78,
            16,
            steel,
            false,
        );
        self.prop.cylinder_between(
            table + Vec3::Y * 0.52,
            table + Vec3::Y * 0.55,
            0.74,
            16,
            Color::new(0.16, 0.20, 0.20, 1.0),
            false,
        );
        self.prop
            .cylinder_between(table, table + Vec3::Y * 0.44, 0.10, 8, dark, false);
        self.obstacles.push(Aabb::from_center_size(
            table + Vec3::Y * 0.45,
            vec3(1.55, 0.9, 1.55),
        ));
        // Chess board and pieces.
        self.decal.box_full(
            table + Vec3::Y * 0.57,
            vec3(0.62, 0.02, 0.62),
            Color::new(0.58, 0.58, 0.52, 1.0),
        );
        for (x, z, c) in [
            (-2.72f32, 6.42f32, Color::new(0.82, 0.82, 0.76, 1.0)),
            (-2.62, 6.32, Color::new(0.82, 0.82, 0.76, 1.0)),
            (-2.30, 6.82, Color::new(0.12, 0.11, 0.10, 1.0)),
        ] {
            self.prop
                .box_full(vec3(x, 0.66, z), vec3(0.08, 0.16, 0.08), c);
        }
        self.emissive.box_full(
            table + vec3(0.25, 0.64, 0.12),
            vec3(0.16, 0.02, 0.16),
            Color::new(0.92, 0.38, 0.12, 1.0),
        );

        // Bar along the east wall.
        self.prop.box_full(
            vec3(6.55, 0.55, 5.1),
            vec3(2.1, 1.10, 2.6),
            Color::new(0.19, 0.26, 0.30, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(6.55, 0.55, 5.1),
            vec3(2.1, 1.1, 2.6),
        ));
        self.trim
            .box_full(vec3(6.55, 1.12, 5.1), vec3(2.2, 0.07, 2.7), steel);
        for z in [4.2f32, 5.1, 6.0] {
            self.prop.cylinder_between(
                vec3(6.5, 1.18, z),
                vec3(6.5, 1.42, z),
                0.07,
                6,
                Color::new(0.32, 0.22, 0.12, 1.0),
                false,
            );
            self.emissive.box_full(
                vec3(6.98, 1.32, z),
                vec3(0.05, 0.22, 0.20),
                Color::new(0.46, 0.62, 0.36, 1.0),
            );
        }
        add_diesel_sign(
            &mut self.sign,
            vec3(7.78, 2.95, 5.1),
            -std::f32::consts::FRAC_PI_2,
            2.4,
            0.75,
            2,
        );
        // Abandoned drinks on the bar.
        for (z, c) in [(4.4f32, 0.5f32), (5.8, 0.4)] {
            self.prop.cylinder_between(
                vec3(5.9, 1.16, z),
                vec3(5.9, 1.42, z),
                0.06,
                6,
                Color::new(c, 0.60, 0.30, 1.0),
                false,
            );
        }

        // West walkway and telescope. Stairs hug the wall and leave the Bunk
        // service hatch at z=5.4..6.6 clear.
        self.stairs(vec3(-6.2, 0.0, 6.9), Vec3::Z, 1.0, 10, 0.26, 0.49, steel);
        self.catwalk(
            vec3(-7.3, 0.0, 9.3),
            vec2(0.55, 2.5),
            2.6,
            Color::new(0.18, 0.20, 0.20, 1.0),
        );
        self.railing(vec3(-6.75, 0.0, 6.9), vec3(-6.75, 0.0, 11.7), 2.6, steel);
        // Telescope.
        self.prop.cylinder_between(
            vec3(-7.3, 2.6, 10.7),
            vec3(-6.75, 4.05, 11.35),
            0.10,
            8,
            Color::new(0.20, 0.23, 0.24, 1.0),
            false,
        );
        self.prop.cylinder_between(
            vec3(-6.75, 4.05, 11.35),
            vec3(-6.30, 4.35, 11.60),
            0.20,
            10,
            Color::new(0.26, 0.30, 0.30, 1.0),
            false,
        );
        self.emissive.box_full(
            vec3(-6.28, 4.35, 11.62),
            vec3(0.08, 0.22, 0.22),
            Color::new(0.30, 0.72, 0.86, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-6.2, 4.35, 11.65),
            size: 0.6,
            color: Color::new(0.24, 0.62, 0.82, 0.16),
            phase: 0.6,
            pulse: 0.1,
        });

        // Holly terminal in the south-west corner.
        add_console(
            &mut self.prop,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(-4.4, 0.0, 4.90),
            0.0,
            1.45,
            0.68,
            holly,
            blue,
            steel,
            dark,
            1.7,
        );
        self.holly_hologram(vec3(-4.4, 1.60, 4.90), Vec3::ZERO, holly);

        // Overhead signs and light coves.
        add_diesel_sign(
            &mut self.sign,
            vec3(0.0, 4.62, 11.80),
            std::f32::consts::PI,
            4.6,
            1.15,
            2,
        );
        for (x, z) in [(-5.8f32, 5.5f32), (5.8, 5.5), (-5.8, 10.7), (5.8, 10.7)] {
            self.emissive.box_full(
                vec3(x, OBS_CEIL - 0.08, z),
                vec3(2.4, 0.05, 0.16),
                Color::new(0.32, 0.66, 0.92, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(x, OBS_CEIL - 0.22, z),
                size: 1.0,
                color: Color::new(0.18, 0.52, 0.82, 0.09),
                phase: x + z,
                pulse: 0.08,
            });
        }
        self.emissive.box_full(
            vec3(-2.5, 2.35, 11.80),
            vec3(0.12, 0.12, 0.12),
            Color::new(0.95, 0.30, 0.08, 1.0),
        );
        add_decal(
            &mut self.decal,
            vec3(5.9, 1.85, 11.80),
            std::f32::consts::PI,
            1.15,
            0.55,
            4,
        );
        add_decal(&mut self.decal, vec3(-6.0, 2.02, 4.18), 0.0, 1.05, 0.55, 2);
        add_wall_vent(
            &mut self.prop,
            vec3(7.82, 3.30, 5.0),
            -std::f32::consts::FRAC_PI_2,
            1.35,
            0.8,
            steel,
            dark,
        );
        // The star-map hatch clue: mismatched panel under the map table.
        self.decal.box_full(
            vec3(0.0, 0.015, 11.2),
            vec3(1.1, 0.01, 0.9),
            Color::new(0.30, 0.36, 0.40, 1.0),
        );
        self.emissive.box_full(
            vec3(0.0, 0.02, 11.65),
            vec3(0.7, 0.015, 0.04),
            Color::new(0.30, 0.62, 0.80, 1.0),
        );

        self.vents.push(vec3(3.6, 0.0, 7.2));
        self.floor_vent(vec3(3.6, 0.0, 7.2));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Observation,
            name: "orrery and red dwarf",
            pos: vec3(-0.15, 3.32, 8.0),
            approach: vec3(0.0, 1.7, 11.4),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Observation,
            name: "STAR-MAP HATCH",
            hint: "The floor panel under the star map is a different shade of blue.",
            pos: vec3(0.0, 0.1, 11.3),
            reward: SecretReward::Score,
            radius: 1.2,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Observation,
            name: "TELESCOPE LOG",
            hint: "The eyepiece is aimed at the red dwarf. It is still recording.",
            pos: vec3(-7.3, 2.7, 10.7),
            reward: SecretReward::Lore,
            radius: 1.4,
        });
    }

    // ---------------------------------------------------------------- laundry

    fn laundry(&mut self) {
        let steel = steel();
        let dark = Color::new(0.07, 0.09, 0.10, 1.0);
        let blue = Color::new(0.24, 0.62, 0.98, 1.0);
        let machine = Color::new(0.42, 0.45, 0.42, 1.0);
        let warm_white = Color::new(0.72, 0.92, 0.78, 1.0);

        // Drum rows. The central aisle and the three door lanes stay clear.
        for (x, z, phase) in [
            (10.7f32, 3.7f32, 0.4f32),
            (13.9, 3.7, 1.2),
            (17.1, 3.7, 1.9),
            (10.7, 12.2, 0.7),
            (13.9, 12.2, 1.5),
            (17.1, 12.2, 2.3),
            (26.0, 12.2, 2.8),
        ] {
            self.drum(
                vec3(x, 0.0, z),
                0.95,
                2.45,
                machine,
                steel,
                dark,
                blue,
                phase,
            );
        }
        // The enormous landmark drum at the east end.
        self.drum(
            vec3(24.3, 0.0, 8.0),
            1.55,
            3.0,
            Color::new(0.38, 0.42, 0.40, 1.0),
            steel,
            dark,
            warm_white,
            0.9,
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(24.3, 3.85, 8.0),
            -std::f32::consts::FRAC_PI_2,
            3.4,
            0.9,
            3,
        );
        // Uniforms hanging above the big drum.
        for (x, z, c) in [
            (23.1f32, 6.6f32, Color::new(0.28, 0.32, 0.34, 1.0)),
            (24.0, 9.4, Color::new(0.36, 0.30, 0.24, 1.0)),
            (25.4, 7.0, Color::new(0.26, 0.34, 0.28, 1.0)),
        ] {
            self.prop
                .cylinder_between(vec3(x, 4.55, z), vec3(x, 3.85, z), 0.02, 4, dark, false);
            self.prop
                .box_full(vec3(x, 3.55, z), vec3(0.45, 0.65, 0.10), c);
        }
        self.trim
            .box_full(vec3(24.3, 4.62, 5.5), vec3(4.4, 0.07, 0.10), steel);

        // Conveyor along the north machine row.
        self.prop.box_full(
            vec3(14.2, 0.64, 10.3),
            vec3(5.6, 1.25, 1.0),
            Color::new(0.24, 0.27, 0.24, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(14.2, 0.64, 10.3),
            vec3(5.6, 1.25, 1.0),
        ));
        for i in 0..10 {
            self.prop.cylinder_between(
                vec3(11.6 + i as f32 * 0.56, 1.30, 9.85),
                vec3(11.6 + i as f32 * 0.56, 1.30, 10.75),
                0.08,
                6,
                steel,
                false,
            );
        }
        self.emissive
            .box_full(vec3(14.2, 1.33, 9.78), vec3(5.4, 0.04, 0.05), blue);

        // Catwalk above the east wall, with a stair flight clear of the
        // observation door and the landmark drum.
        self.stairs(vec3(26.7, 0.0, 3.2), Vec3::Z, 1.0, 11, 0.29, 0.55, steel);
        self.catwalk(
            vec3(26.7, 0.0, 11.55),
            vec2(0.65, 2.35),
            3.2,
            Color::new(0.17, 0.19, 0.18, 1.0),
        );
        self.railing(vec3(26.05, 0.0, 9.2), vec3(26.05, 0.0, 13.9), 3.2, steel);
        for z in [9.4f32, 11.6, 13.6] {
            self.trim
                .box_full(vec3(26.7, 1.6, z), vec3(0.14, 3.2, 0.14), steel);
        }

        // Steam pipes, valves and the laundry chutes.
        let pipe_red = Color::new(0.40, 0.12, 0.08, 1.0);
        for (y, z, c) in [(4.35f32, 2.6f32, pipe_red), (4.48, 13.0, blue)] {
            self.service
                .cylinder_between(vec3(8.2, y, z), vec3(27.8, y, z), 0.11, 8, c, false);
        }
        for x in [9.6f32, 18.0, 26.4] {
            self.service.cylinder_between(
                vec3(x, 4.35, 2.6),
                vec3(x, 3.15, 2.6),
                0.09,
                8,
                pipe_red,
                false,
            );
            self.trim.cylinder_between(
                vec3(x - 0.24, 3.28, 2.6),
                vec3(x + 0.24, 3.28, 2.6),
                0.035,
                6,
                blue,
                false,
            );
        }
        for x in [11.5f32, 21.5] {
            self.prop.box_full(
                vec3(x, 2.2, 2.18),
                vec3(1.1, 1.1, 0.12),
                Color::new(0.20, 0.22, 0.20, 1.0),
            );
            self.decal.box_full(
                vec3(x, 2.2, 2.12),
                vec3(0.7, 0.7, 0.015),
                Color::new(0.12, 0.12, 0.10, 1.0),
            );
            self.emissive.box_full(
                vec3(x, 1.62, 2.12),
                vec3(0.5, 0.04, 0.03),
                Color::new(0.9, 0.5, 0.15, 1.0),
            );
        }

        // Blue emergency beacons.
        for (pos, yaw) in [
            (vec3(8.18, 3.30, 4.8), std::f32::consts::FRAC_PI_2),
            (vec3(27.82, 3.30, 9.2), -std::f32::consts::FRAC_PI_2),
            (vec3(18.0, 3.30, 2.18), 0.0),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.trim.box_rot(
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
                size: 0.9,
                color: Color::new(0.18, 0.48, 0.95, 0.13),
                phase: pos.x,
                pulse: 0.35,
            });
        }

        // Baskets, mop bucket, fuse cradle.
        self.laundry_basket(vec3(11.3, 0.0, 5.0), vec3(1.2, 0.55, 0.72));
        self.laundry_basket(vec3(21.8, 0.0, 6.2), vec3(1.0, 0.50, 0.65));
        add_barrel(
            &mut self.prop,
            &mut self.obstacles,
            vec3(9.4, 0.0, 10.9),
            0.28,
            0.68,
            Color::new(0.20, 0.28, 0.30, 1.0),
            blue,
        );
        add_fuse_pedestal(
            &mut self.prop,
            &mut self.emissive,
            &mut self.glows,
            vec3(18.0, 0.0, 8.0),
            Color::new(1.0, 0.78, 0.28, 1.0),
            1.9,
        );
        // Slippery runoff and a drain grate.
        self.emissive.box_full(
            vec3(22.0, 0.015, 8.6),
            vec3(2.8, 0.01, 1.1),
            Color::new(0.18, 0.34, 0.26, 1.0),
        );
        self.decal.box_full(
            vec3(22.0, 0.021, 8.6),
            vec3(2.4, 0.01, 0.8),
            Color::new(0.12, 0.20, 0.16, 1.0),
        );
        add_decal(
            &mut self.decal,
            vec3(20.2, 2.15, 13.80),
            std::f32::consts::PI,
            1.30,
            0.62,
            14,
        );
        add_decal(
            &mut self.decal,
            vec3(26.55, 1.46, 9.9),
            -std::f32::consts::FRAC_PI_2,
            0.9,
            0.45,
            12,
        );
        add_decal(&mut self.decal, vec3(18.0, 2.45, 2.18), 0.0, 1.10, 0.52, 7);
        add_diesel_sign(
            &mut self.sign,
            vec3(8.18, 3.55, 8.5),
            std::f32::consts::FRAC_PI_2,
            4.0,
            1.1,
            3,
        );
        add_junction_box(
            &mut self.prop,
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

        // Maintenance nest behind the dryers (niche through the east wall).
        for z in [10.4f32, 12.6] {
            solid_box(
                &mut self.wall[ChannelRoom::Laundry.index()],
                &mut self.obstacles,
                vec3(28.75, 1.25, z),
                vec3(1.5, 2.5, 0.12),
                Color::new(0.18, 0.20, 0.18, 1.0),
            );
        }
        solid_box(
            &mut self.wall[ChannelRoom::Laundry.index()],
            &mut self.obstacles,
            vec3(29.45, 1.25, 11.5),
            vec3(0.12, 2.5, 2.2),
            Color::new(0.18, 0.20, 0.18, 1.0),
        );
        floor_rect(
            &mut self.service,
            27.9,
            10.3,
            29.5,
            12.7,
            0.018,
            0.8,
            Color::new(0.24, 0.22, 0.18, 1.0),
        );
        // The wall opening itself: a ragged lower gap is implied by the
        // missing panel, while the collision above keeps the room sealed.
        self.prop.box_full(
            vec3(27.86, 0.55, 10.3),
            vec3(0.14, 1.10, 2.3),
            Color::new(0.16, 0.18, 0.16, 1.0),
        );
        for i in 0..8 {
            let x = 28.5 + (i % 3) as f32 * 0.25;
            let z = 10.7 + (i / 3) as f32 * 0.65;
            self.prop.sphere_smooth(
                vec3(x, 0.22 + (i % 2) as f32 * 0.1, z),
                0.14,
                8,
                5,
                Color::new(0.55, 0.42, 0.34, 1.0),
                false,
            );
        }
        self.emissive
            .box_full(vec3(28.9, 1.05, 11.5), vec3(0.06, 0.5, 0.06), warm_white);
        self.glows.push(Glow {
            pos: vec3(28.8, 1.0, 11.5),
            size: 1.0,
            color: Color::new(0.62, 0.94, 0.64, 0.18),
            phase: 2.0,
            pulse: 0.1,
        });
        add_decal(
            &mut self.decal,
            vec3(27.80, 2.35, 11.5),
            -std::f32::consts::FRAC_PI_2,
            0.9,
            0.5,
            10,
        );

        self.vents.push(vec3(12.2, 0.0, 11.2));
        self.vents.push(vec3(22.0, 0.0, 3.3));
        self.floor_vent(vec3(12.2, 0.0, 11.2));
        self.floor_vent(vec3(22.0, 0.0, 3.3));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Laundry,
            name: "laundry drum",
            pos: vec3(24.3, 2.1, 8.0),
            approach: vec3(8.8, 1.7, 8.5),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Laundry,
            name: "TRIBBLE SHRINE",
            hint: "A warm nest behind the dryers squeaks when the steam stops.",
            pos: vec3(28.7, 0.4, 11.5),
            reward: SecretReward::Health,
            radius: 1.0,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Laundry,
            name: "STILL RUNNING",
            hint: "The laundry chute is warm and something inside is humming.",
            pos: vec3(12.0, 0.4, 2.9),
            reward: SecretReward::Lore,
            radius: 1.5,
        });
    }

    // ------------------------------------------------------------------ galley

    fn galley(&mut self) {
        let steel = steel();
        let dark = Color::new(0.08, 0.08, 0.07, 1.0);
        let amber = Color::new(1.0, 0.52, 0.10, 1.0);

        // Raised kitchen line on the west wall.
        self.platform(
            vec3(-25.4, 0.0, -1.2),
            vec2(2.5, 3.4),
            0.52,
            Color::new(0.20, 0.21, 0.19, 1.0),
        );
        self.stairs(vec3(-22.7, 0.0, -1.0), Vec3::X, 3.0, 2, 0.26, 0.55, steel);
        self.galley_counter(
            vec3(-27.10, 0.52, -0.9),
            std::f32::consts::FRAC_PI_2,
            6.8,
            steel,
            dark,
        );
        // Giant curry pot.
        self.prop.cylinder_between(
            vec3(-25.6, 0.55, -1.0),
            vec3(-25.6, 1.95, -1.0),
            1.05,
            18,
            Color::new(0.48, 0.26, 0.12, 1.0),
            false,
        );
        self.emissive.cylinder_between(
            vec3(-25.6, 1.90, -1.0),
            vec3(-25.6, 1.94, -1.0),
            0.92,
            18,
            Color::new(0.98, 0.42, 0.06, 1.0),
            true,
        );
        self.prop.cylinder_between(
            vec3(-25.6, 1.95, -1.0),
            vec3(-25.6, 2.06, -1.0),
            1.10,
            18,
            Color::new(0.58, 0.38, 0.14, 1.0),
            false,
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(-25.6, 1.0, -1.0),
            vec3(2.2, 2.0, 2.2),
        ));
        for a in 0..6 {
            let ang = a as f32 / 6.0 * std::f32::consts::TAU;
            self.prop.cylinder_between(
                vec3(-25.6 + ang.cos() * 0.55, 1.55, -1.0 + ang.sin() * 0.55),
                vec3(-25.6 + ang.cos() * 0.55, 1.95, -1.0 + ang.sin() * 0.55),
                0.02,
                4,
                dark,
                false,
            );
        }
        self.emissive.box_full(
            vec3(-25.6, 2.07, -1.0),
            vec3(1.5, 0.03, 1.5),
            Color::new(0.72, 0.30, 0.05, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(-25.6, 2.30, -1.0),
            size: 1.7,
            color: Color::new(1.0, 0.34, 0.05, 0.16),
            phase: 0.6,
            pulse: 0.25,
        });
        // Extractor hood.
        self.prop.box_full(
            vec3(-25.8, 3.15, -1.2),
            vec3(5.0, 0.55, 7.4),
            Color::new(0.20, 0.21, 0.19, 1.0),
        );
        self.emissive.box_full(
            vec3(-25.8, 2.85, -1.2),
            vec3(2.2, 0.03, 3.6),
            Color::new(0.82, 0.20, 0.03, 1.0),
        );
        for z in [-4.4f32, -1.8, 0.8, 2.4] {
            self.glows.push(Glow {
                pos: vec3(-25.6, 2.55, z),
                size: 1.5,
                color: Color::new(1.0, 0.22, 0.03, 0.12),
                phase: z,
                pulse: 0.28,
            });
        }

        // Hanging menu board, the room's landmark.
        self.trim
            .box_full(vec3(-18.0, 4.05, -1.0), vec3(0.08, 0.22, 0.08), dark);
        self.trim
            .box_full(vec3(-18.0, 3.45, -1.0), vec3(3.8, 0.10, 0.10), steel);
        self.emissive.box_full(
            vec3(-18.0, 3.20, -1.0),
            vec3(3.4, 1.0, 0.06),
            Color::new(1.0, 0.64, 0.18, 1.0),
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(-18.0, 3.20, -1.06),
            std::f32::consts::PI,
            3.35,
            0.88,
            4,
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(-22.0, 2.65, 3.80),
            std::f32::consts::PI,
            3.6,
            0.9,
            4,
        );
        self.glows.push(Glow {
            pos: vec3(-18.0, 3.2, -0.7),
            size: 2.1,
            color: Color::new(1.0, 0.62, 0.14, 0.14),
            phase: 0.9,
            pulse: 0.15,
        });

        // Mess tables with benches. The east door lane stays clear.
        for (z, c) in [(-5.0f32, 0.30f32), (-0.6, 0.34)] {
            self.prop.box_full(
                vec3(-13.2, 0.75, z),
                vec3(4.4, 0.12, 1.15),
                Color::new(0.28, 0.26, 0.20, 1.0),
            );
            self.obstacles.push(Aabb::from_center_size(
                vec3(-13.2, 0.6, z),
                vec3(4.4, 0.8, 1.15),
            ));
            for x in [-15.0f32, -11.4] {
                self.prop.box_full(
                    vec3(x, 0.36, z),
                    vec3(0.12, 0.72, 0.9),
                    Color::new(0.18, 0.18, 0.16, 1.0),
                );
            }
            for dx in [-2.0f32, 0.0, 2.0] {
                self.prop.box_full(
                    vec3(-16.0 + dx, 0.36, z + 1.0),
                    vec3(0.55, 0.10, 0.42),
                    Color::new(c, 0.20, 0.12, 1.0),
                );
                self.prop.box_full(
                    vec3(-16.0 + dx, 0.36, z - 1.0),
                    vec3(0.55, 0.10, 0.42),
                    Color::new(c, 0.20, 0.12, 1.0),
                );
            }
            // Plates, mugs and the seat that is always Lister's.
            for (dx, dz, c) in [
                (-1.8f32, 0.2f32, Color::new(0.62, 0.60, 0.52, 1.0)),
                (0.2, -0.2, Color::new(0.58, 0.58, 0.50, 1.0)),
                (1.9, 0.15, Color::new(0.52, 0.47, 0.38, 1.0)),
            ] {
                self.prop.cylinder_between(
                    vec3(-13.2 + dx, 0.82, z + dz),
                    vec3(-13.2 + dx, 0.86, z + dz),
                    0.14,
                    10,
                    c,
                    false,
                );
            }
        }
        self.decal.box_full(
            vec3(-14.8, 0.015, -4.6),
            vec3(0.9, 0.01, 0.5),
            Color::new(0.34, 0.16, 0.05, 1.0),
        );

        // Serving line, split around the Bunk-door lane.
        for (cx, len) in [(-23.5f32, 7.0f32), (-12.9, 4.2)] {
            self.prop.box_full(
                vec3(cx, 0.48, 0.7),
                vec3(len, 0.96, 0.9),
                Color::new(0.26, 0.27, 0.24, 1.0),
            );
            self.obstacles.push(Aabb::from_center_size(
                vec3(cx, 0.48, 0.7),
                vec3(len, 0.96, 0.9),
            ));
            self.trim
                .box_full(vec3(cx, 0.98, 0.7), vec3(len + 0.1, 0.06, 1.0), steel);
            for k in -1..=1 {
                self.emissive.box_full(
                    vec3(cx + k as f32 * len * 0.32, 1.02, 0.7),
                    vec3(0.7, 0.02, 0.34),
                    Color::new(0.92, 0.62, 0.22, 1.0),
                );
            }
            self.glass.box_full(
                vec3(cx, 1.45, 0.7),
                vec3(len - 0.3, 0.06, 0.04),
                Color::new(0.55, 0.72, 0.72, 1.0),
            );
        }

        // Freezer sub-room: a cold box in the south-west corner with a heavy
        // east door. The wall is built with a real 1.6 m gap.
        wall_run_x(
            &mut self.wall[ChannelRoom::Galley.index()],
            &mut self.obstacles,
            -24.4,
            -8.0,
            -4.8,
            &[(-6.7, -5.1)],
            DIESEL_WALL_H,
            0.34,
            pal::WHITE,
        );
        wall_run_z(
            &mut self.wall[ChannelRoom::Galley.index()],
            &mut self.obstacles,
            -4.8,
            -28.0,
            -24.4,
            &[],
            DIESEL_WALL_H,
            0.34,
            pal::WHITE,
        );
        self.emissive.box_full(
            vec3(-24.4, 2.8, -6.2),
            vec3(0.05, 0.08, 1.4),
            Color::new(0.30, 0.62, 0.88, 1.0),
        );
        self.glass.box_full(
            vec3(-24.5, 1.7, -6.2),
            vec3(0.03, 0.9, 1.0),
            Color::new(0.22, 0.34, 0.40, 1.0),
        );
        // Hanging freezer stock.
        for z in [-7.2f32, -6.2, -5.2] {
            self.prop.cylinder_between(
                vec3(-26.8, 2.6, z),
                vec3(-26.8, 1.9, z),
                0.12,
                6,
                Color::new(0.38, 0.28, 0.24, 1.0),
                false,
            );
        }
        // Pantry shelves.
        self.prop
            .box_full(vec3(-26.2, 1.15, 3.2), vec3(3.2, 0.08, 0.9), steel);
        for i in 0..7 {
            self.prop.cylinder_between(
                vec3(-27.3 + i as f32 * 0.38, 1.19, 3.2),
                vec3(-27.3 + i as f32 * 0.38, 1.42, 3.2),
                0.10,
                7,
                if i % 3 == 0 {
                    Color::new(0.62, 0.26, 0.10, 1.0)
                } else {
                    Color::new(0.34, 0.32, 0.20, 1.0)
                },
                false,
            );
        }
        // False flour bin in the freezer.
        self.prop.box_full(
            vec3(-26.9, 0.6, -7.2),
            vec3(0.8, 1.2, 0.8),
            Color::new(0.48, 0.44, 0.34, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(-26.9, 0.6, -7.2),
            vec3(0.8, 1.2, 0.8),
        ));
        self.emissive.box_full(
            vec3(-26.9, 1.22, -7.2),
            vec3(0.5, 0.03, 0.5),
            Color::new(0.30, 0.66, 0.72, 1.0),
        );

        // Gas line, scorched wall and NO SMOKING decal.
        self.service.cylinder_between(
            vec3(-27.7, 2.55, 3.0),
            vec3(-23.0, 2.55, 3.0),
            0.08,
            8,
            Color::new(0.52, 0.22, 0.08, 1.0),
            false,
        );
        self.decal.box_full(
            vec3(-26.4, 1.65, 3.93),
            vec3(3.0, 2.4, 0.02),
            Color::new(0.09, 0.08, 0.07, 1.0),
        );
        add_decal(
            &mut self.decal,
            vec3(-21.6, 2.80, 3.80),
            std::f32::consts::PI,
            1.35,
            0.60,
            12,
        );
        add_decal(&mut self.decal, vec3(-15.6, 2.30, -7.80), 0.0, 1.3, 0.62, 3);
        add_decal(&mut self.decal, vec3(-20.8, 2.36, -7.80), 0.0, 1.2, 0.55, 4);
        add_decal(
            &mut self.decal,
            vec3(-11.8, 2.05, 3.80),
            std::f32::consts::PI,
            1.25,
            0.60,
            15,
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(-8.18, 3.55, 0.2),
            -std::f32::consts::FRAC_PI_2,
            4.0,
            1.1,
            4,
        );
        add_extinguisher(
            &mut self.prop,
            vec3(-8.18, 0.0, -7.2),
            -std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
        // Vending machine with a buckshot pattern.
        self.prop.box_full(
            vec3(-9.4, 0.95, -0.6),
            vec3(0.65, 1.9, 1.0),
            Color::new(0.28, 0.22, 0.16, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(-9.4, 0.95, -0.6),
            vec3(0.65, 1.9, 1.0),
        ));
        self.emissive.box_full(
            vec3(-9.05, 1.55, -0.6),
            vec3(0.03, 0.6, 0.7),
            Color::new(0.96, 0.48, 0.12, 1.0),
        );
        for (y, z) in [(1.4f32, -1.0f32), (0.9, -0.2), (1.7, -0.4)] {
            self.decal.box_full(
                vec3(-9.02, y, z),
                vec3(0.015, 0.10, 0.10),
                Color::new(0.05, 0.05, 0.04, 1.0),
            );
        }

        self.vents.push(vec3(-14.0, 0.0, 1.5));
        self.floor_vent(vec3(-14.0, 0.0, 1.5));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Galley,
            name: "curry pot and menu board",
            pos: vec3(-18.0, 3.20, -1.0),
            approach: vec3(-7.4, 1.7, -4.5),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Galley,
            name: "LISTER'S CURRY RECIPE",
            hint: "A recipe card is pinned inside the pantry shelf.",
            pos: vec3(-26.2, 1.4, 3.2),
            reward: SecretReward::Lore,
            radius: 1.3,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Galley,
            name: "FALSE FLOUR BIN",
            hint: "The flour bin is too heavy, and there's a cable behind it.",
            pos: vec3(-26.0, 0.7, -7.2),
            reward: SecretReward::WeaponMod,
            radius: 1.1,
        });
    }

    // -------------------------------------------------------------- drive room

    fn drive_room(&mut self) {
        let steel = steel();
        let dark = Color::new(0.06, 0.08, 0.11, 1.0);
        let holly = Color::new(0.24, 0.68, 0.98, 1.0);
        let blue = Color::new(0.14, 0.40, 0.72, 1.0);

        // Main navigation console at the canonical anchor.
        add_console(
            &mut self.prop,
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
            &mut self.trim,
            vec3(0.0, 0.02, -6.0),
            3.35,
            0.06,
            28,
            Color::new(0.08, 0.11, 0.14, 1.0),
            false,
        );

        // Starfield viewscreen on the south wall, above the Engine door.
        textured_panel(
            &mut self.glass,
            vec3(0.0, 4.85, -11.80),
            std::f32::consts::PI,
            10.6,
            4.4,
            3.4,
            1.7,
            pal::WHITE,
            false,
        );
        self.trim
            .box_full(vec3(0.0, 4.85, -11.72), vec3(11.2, 0.16, 0.12), dark);
        for x in [-5.4f32, 5.4] {
            self.trim
                .box_full(vec3(x, 4.85, -11.72), vec3(0.14, 4.6, 0.12), dark);
        }
        self.glows.push(Glow {
            pos: vec3(0.0, 4.8, -11.3),
            size: 5.0,
            color: Color::new(0.26, 0.56, 0.86, 0.10),
            phase: 0.4,
            pulse: 0.08,
        });

        // Ring catwalk along the east and west walls, reached by a stair
        // flight tucked inside each wall. The stair tops step sideways onto
        // the overhead deck, leaving the floor underneath walkable.
        for x in [-6.9f32, 6.9] {
            self.catwalk(
                vec3(x, 0.0, -6.4),
                vec2(0.62, 5.0),
                2.8,
                Color::new(0.18, 0.20, 0.20, 1.0),
            );
            self.railing(
                vec3(x - 0.55, 0.0, -11.3),
                vec3(x - 0.55, 0.0, -1.5),
                2.8,
                steel,
            );
            for z in [-10.4f32, -7.4, -4.4] {
                self.trim
                    .box_full(vec3(x, 1.4, z), vec3(0.12, 2.8, 0.12), steel);
            }
            if x < 0.0 {
                // The west flight sits south of the Galley door lane, so the
                // west console approach to the install pad stays clear.
                self.stairs(vec3(-4.6, 0.0, -11.2), Vec3::Z, 1.0, 10, 0.28, 0.57, steel);
                self.catwalk(
                    vec3(-5.5, 0.0, -5.2),
                    vec2(1.7, 0.62),
                    2.8,
                    Color::new(0.18, 0.20, 0.20, 1.0),
                );
                self.railing(vec3(-5.15, 0.0, -11.2), vec3(-5.15, 0.0, -6.0), 2.8, steel);
            } else {
                self.stairs(vec3(4.6, 0.0, -11.2), Vec3::Z, 1.0, 10, 0.28, 0.57, steel);
                self.catwalk(
                    vec3(5.5, 0.0, -5.2),
                    vec2(1.7, 0.62),
                    2.8,
                    Color::new(0.18, 0.20, 0.20, 1.0),
                );
                self.railing(vec3(4.05, 0.0, -11.2), vec3(4.05, 0.0, -6.0), 2.8, steel);
            }
        }

        // Side stations.
        for x in [-1.5f32, 1.5] {
            add_console(
                &mut self.prop,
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

        // Wall displays and cable trays.
        for (x, z, w, yaw) in [
            (-7.82f32, -4.2f32, 4.2f32, std::f32::consts::FRAC_PI_2),
            (7.82, -6.2, 4.6, -std::f32::consts::FRAC_PI_2),
            (-7.82, -9.4, 3.4, std::f32::consts::FRAC_PI_2),
        ] {
            let rot = Quat::from_rotation_y(yaw);
            self.trim.box_rot(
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
        for (z, sag) in [(-2.6f32, 0.22f32), (-7.5, 0.30), (-10.8, 0.18)] {
            add_cable_run(
                &mut self.prop,
                vec3(-7.4, 6.85, z),
                vec3(7.4, 6.85, z),
                sag,
                0.035,
                Color::new(0.10, 0.13, 0.16, 1.0),
            );
        }
        for z in [-3.0f32, -6.0, -9.0] {
            self.emissive.box_full(
                vec3(0.0, DRIVE_CEIL - 0.10, z),
                vec3(7.0, 0.05, 0.16),
                Color::new(0.20, 0.50, 0.78, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(0.0, DRIVE_CEIL - 0.25, z),
                size: 1.9,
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
            &mut self.sign,
            vec3(-8.18, 3.55, -6.0),
            std::f32::consts::FRAC_PI_2,
            4.2,
            1.1,
            5,
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(7.82, 5.10, -8.6),
            -std::f32::consts::FRAC_PI_2,
            3.6,
            1.0,
            5,
        );
        add_decal(&mut self.decal, vec3(2.2, 2.8, -11.70), 0.0, 2.3, 0.8, 11);
        add_junction_box(
            &mut self.prop,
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
            &mut self.prop,
            vec3(7.82, 3.35, -2.4),
            -std::f32::consts::FRAC_PI_2,
            1.4,
            0.8,
            steel,
            dark,
        );

        // Console crawl clue and Holly's backup core.
        self.decal.box_full(
            vec3(0.0, 0.015, -7.25),
            vec3(1.0, 0.01, 0.7),
            Color::new(0.10, 0.20, 0.24, 1.0),
        );
        self.emissive.box_full(
            vec3(0.0, 0.02, -7.58),
            vec3(0.8, 0.015, 0.04),
            Color::new(0.24, 0.62, 0.86, 1.0),
        );
        self.prop.box_full(
            vec3(0.0, 0.34, -7.70),
            vec3(1.1, 0.68, 0.7),
            Color::new(0.10, 0.14, 0.17, 1.0),
        );
        self.emissive.box_full(
            vec3(0.0, 0.52, -7.32),
            vec3(0.5, 0.4, 0.05),
            Color::new(0.22, 0.58, 0.86, 1.0),
        );

        // Diagnostic terminal on the east catwalk.
        add_console(
            &mut self.prop,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(6.9, 2.8, -10.6),
            -std::f32::consts::FRAC_PI_2,
            1.5,
            0.55,
            Color::new(0.30, 0.76, 0.88, 1.0),
            Color::new(0.20, 0.42, 0.48, 1.0),
            steel,
            dark,
            0.6,
        );

        self.vents.push(vec3(-3.0, 0.0, -9.2));
        self.floor_vent(vec3(-3.0, 0.0, -9.2));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Drive,
            name: "nav console and viewscreen",
            pos: vec3(0.0, 4.85, -11.80),
            approach: vec3(0.0, 1.7, -0.6),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Drive,
            name: "HOLLY BACKUP CORE",
            hint: "A blue cable runs under the nav console. The hatch is ajar.",
            pos: vec3(0.0, 0.5, -7.05),
            reward: SecretReward::Lore,
            radius: 1.2,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Drive,
            name: "DIAGNOSTIC TERMINAL",
            hint: "The catwalk terminal is still logging enemy deployments.",
            pos: vec3(6.9, 2.9, -10.6),
            reward: SecretReward::Score,
            radius: 1.5,
        });
    }

    // -------------------------------------------------------------- engine room

    fn engine_room(&mut self) {
        let steel = steel();
        let dark = Color::new(0.06, 0.07, 0.08, 1.0);
        let orange = Color::new(1.0, 0.30, 0.05, 1.0);
        let amber = Color::new(1.0, 0.56, 0.10, 1.0);
        let blue = Color::new(0.28, 0.70, 0.92, 1.0);

        // Reactor core, central. The shield is a chunky collision box that
        // still lets the player circle it on the floor and catwalk.
        self.reactor(vec3(4.8, 0.0, -15.6), orange, amber, blue);
        add_diesel_sign(
            &mut self.sign,
            vec3(12.82, 4.35, -15.8),
            -std::f32::consts::FRAC_PI_2,
            4.6,
            1.15,
            6,
        );

        // Reactor ring catwalk on the east and west walls, with stair flights
        // inside the ring and a north bridge above the entrance.
        for x in [-9.6f32, 9.6] {
            self.catwalk(
                vec3(x, 0.0, -16.2),
                vec2(0.65, 3.5),
                3.6,
                Color::new(0.17, 0.18, 0.17, 1.0),
            );
            self.railing(
                vec3(x - 0.55, 0.0, -19.4),
                vec3(x - 0.55, 0.0, -13.0),
                3.6,
                steel,
            );
            let sx = if x < 0.0 { -5.0 } else { 8.15 };
            self.stairs(vec3(sx, 0.0, -19.2), Vec3::Z, 1.0, 13, 0.275, 0.55, steel);
            if x < 0.0 {
                self.catwalk(
                    vec3(-7.2, 0.0, -12.8),
                    vec2(1.65, 0.62),
                    3.6,
                    Color::new(0.17, 0.18, 0.17, 1.0),
                );
            } else {
                self.catwalk(
                    vec3(9.7, 0.0, -12.8),
                    vec2(0.80, 0.62),
                    3.6,
                    Color::new(0.17, 0.18, 0.17, 1.0),
                );
            }
        }

        // Catwalk maintenance cache clue.
        self.emissive.box_full(
            vec3(9.6, 4.62, -18.8),
            vec3(0.7, 0.05, 0.38),
            Color::new(1.0, 0.48, 0.10, 1.0),
        );
        self.prop.box_full(
            vec3(9.6, 3.85, -18.8),
            vec3(1.1, 0.5, 0.8),
            Color::new(0.22, 0.20, 0.16, 1.0),
        );
        self.glows.push(Glow {
            pos: vec3(9.6, 4.4, -18.8),
            size: 0.9,
            color: Color::new(1.0, 0.44, 0.10, 0.14),
            phase: 1.1,
            pulse: 0.2,
        });

        // Control room nook.
        add_console(
            &mut self.prop,
            &mut self.emissive,
            &mut self.obstacles,
            &mut self.glows,
            vec3(-11.8, 0.0, -18.8),
            std::f32::consts::FRAC_PI_2,
            1.75,
            0.66,
            Color::new(0.20, 0.52, 0.64, 1.0),
            orange,
            steel,
            dark,
            1.3,
        );
        self.emissive.box_full(
            vec3(-10.9, 2.7, -18.3),
            vec3(0.06, 0.2, 1.2),
            Color::new(0.30, 0.66, 0.72, 1.0),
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
            self.trim.box_rot(pos, vec3(0.55, 0.24, 0.16), rot, dark);
            let facing = vec3(yaw.sin(), 0.0, yaw.cos());
            self.emissive
                .box_rot(pos + facing * 0.10, vec3(0.40, 0.12, 0.04), rot, c);
            self.glows.push(Glow {
                pos: pos + facing * 0.25,
                size: 0.8,
                color: Color::new(c.r, c.g, c.b, 0.12),
                phase: pos.x + pos.z,
                pulse: 0.32,
            });
        }

        // Maintenance clutter and cable runs.
        add_tool_cart(
            &mut self.prop,
            &mut self.obstacles,
            vec3(-7.6, 0.0, -14.0),
            -0.2,
            steel,
            dark,
            amber,
        );
        add_cable_spool(
            &mut self.prop,
            &mut self.obstacles,
            vec3(-10.8, 0.0, -13.6),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.28, 0.27, 0.23, 1.0),
            Color::new(0.24, 0.13, 0.07, 1.0),
        );
        add_barrel(
            &mut self.prop,
            &mut self.obstacles,
            vec3(-4.2, 0.0, -19.0),
            0.30,
            1.0,
            Color::new(0.24, 0.28, 0.22, 1.0),
            amber,
        );
        add_cable_run(
            &mut self.prop,
            vec3(-12.6, 8.40, -18.4),
            vec3(12.6, 8.40, -18.4),
            0.55,
            0.045,
            Color::new(0.10, 0.10, 0.09, 1.0),
        );
        add_wall_vent(
            &mut self.prop,
            vec3(12.82, 3.10, -15.5),
            -std::f32::consts::FRAC_PI_2,
            1.6,
            0.9,
            steel,
            dark,
        );
        add_extinguisher(
            &mut self.prop,
            vec3(-12.82, 0.0, -19.2),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );

        // Maintenance lift/reality door at the south wall.
        self.reality_door(vec3(0.0, 0.0, -20.0), steel, dark, orange, blue, amber);

        self.vents.push(vec3(-4.0, 0.0, -16.2));
        self.vents.push(vec3(4.0, 0.0, -16.2));
        self.vents.push(vec3(-9.0, 0.0, -18.6));
        self.floor_vent(vec3(-4.0, 0.0, -16.2));
        self.floor_vent(vec3(4.0, 0.0, -16.2));
        self.floor_vent(vec3(-9.0, 0.0, -18.6));

        self.landmarks.push(Landmark {
            room: ChannelRoom::Engine,
            name: "reactor core",
            pos: vec3(4.8, 5.2, -15.6),
            approach: vec3(0.0, 1.7, -12.6),
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Engine,
            name: "CHIEF ENGINEER'S LOG",
            hint: "The control-room door is ajar. Something is still logging.",
            pos: vec3(-11.4, 0.9, -18.8),
            reward: SecretReward::Lore,
            radius: 1.6,
        });
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Engine,
            name: "CATWALK CACHE",
            hint: "A maintenance ledge on the east ring has a fresh work light.",
            pos: vec3(9.6, 3.7, -18.8),
            reward: SecretReward::WeaponMod,
            radius: 1.4,
        });
    }

    // ---------------------------------------------------------- service spaces

    fn service_spaces(&mut self) {
        let dark = Color::new(0.08, 0.09, 0.09, 1.0);
        let amber = Color::new(0.95, 0.56, 0.12, 1.0);
        let blue = Color::new(0.22, 0.64, 0.90, 1.0);

        // Docking spine: crates, a broken manifest board and a dead-end cache.
        for (x, z, s) in [
            (11.6f32, 15.2f32, 1.2f32),
            (13.6, 16.9, 0.9),
            (20.8, 16.8, 1.1),
        ] {
            place_crate(
                &mut self.crates,
                &mut self.obstacles,
                vec3(x, 0.0, z),
                vec3(s, s * 0.8, s),
                2,
            );
        }
        add_diesel_sign(
            &mut self.sign,
            vec3(17.0, 2.55, 18.18),
            std::f32::consts::PI,
            3.2,
            0.9,
            7,
        );
        for x in [10.0f32, 14.0, 18.0, 22.0] {
            self.emissive.box_full(
                vec3(x, SERVICE_CEIL - 0.08, 16.0),
                vec3(1.4, 0.04, 0.16),
                Color::new(0.86, 0.72, 0.42, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(x, SERVICE_CEIL - 0.22, 16.0),
                size: 1.0,
                color: Color::new(1.0, 0.62, 0.22, 0.10),
                phase: x,
                pulse: 0.1,
            });
        }
        self.service.cylinder_between(
            vec3(9.0, 3.05, 17.4),
            vec3(25.0, 3.05, 17.4),
            0.10,
            8,
            Color::new(0.34, 0.20, 0.10, 1.0),
            false,
        );
        self.emissive
            .box_full(vec3(24.7, 0.12, 16.9), vec3(0.8, 0.03, 0.05), blue);
        self.prop.box_full(
            vec3(24.9, 0.55, 16.9),
            vec3(0.9, 1.0, 0.7),
            Color::new(0.26, 0.24, 0.18, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(24.9, 0.55, 16.9),
            vec3(0.9, 1.0, 0.7),
        ));
        add_decal(&mut self.decal, vec3(23.8, 2.0, 14.18), 0.0, 1.0, 0.5, 0);

        // South gallery and pump room.
        for (x, z) in [(12.0f32, -8.6f32), (18.0, -8.6), (24.0, -8.6)] {
            self.service.cylinder_between(
                vec3(x, 3.05, z),
                vec3(x, 2.2, z),
                0.16,
                8,
                Color::new(0.30, 0.24, 0.14, 1.0),
                false,
            );
            self.glows.push(Glow {
                pos: vec3(x, 2.9, z),
                size: 0.6,
                color: Color::new(0.82, 0.68, 0.38, 0.12),
                phase: x,
                pulse: 0.1,
            });
        }
        add_diesel_sign(&mut self.sign, vec3(16.0, 2.55, -9.82), 0.0, 3.0, 0.85, 7);
        for x in [10.0f32, 16.0, 22.0] {
            self.emissive.box_full(
                vec3(x, SERVICE_CEIL - 0.08, -8.2),
                vec3(1.3, 0.04, 0.16),
                Color::new(0.48, 0.78, 0.86, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(x, SERVICE_CEIL - 0.22, -8.2),
                size: 0.9,
                color: Color::new(0.22, 0.58, 0.72, 0.10),
                phase: x,
                pulse: 0.1,
            });
        }
        // Pump machinery inside the inner room.
        for (x, z) in [(11.0f32, -2.6f32), (17.5, -2.6), (14.2, 0.4)] {
            self.service.cylinder_between(
                vec3(x, 0.05, z),
                vec3(x, 1.6, z),
                0.72,
                14,
                Color::new(0.26, 0.30, 0.26, 1.0),
                false,
            );
            self.obstacles
                .push(Aabb::from_center_size(vec3(x, 0.8, z), vec3(1.5, 1.6, 1.5)));
            self.emissive.box_full(
                vec3(x, 1.55, z),
                vec3(0.6, 0.06, 0.3),
                Color::new(0.42, 0.76, 0.58, 1.0),
            );
            self.glows.push(Glow {
                pos: vec3(x, 1.45, z),
                size: 0.7,
                color: Color::new(0.30, 0.72, 0.50, 0.12),
                phase: x,
                pulse: 0.1,
            });
        }
        self.service.cylinder_between(
            vec3(9.0, 2.4, -0.2),
            vec3(21.8, 2.4, -0.2),
            0.08,
            8,
            Color::new(0.28, 0.32, 0.26, 1.0),
            false,
        );
        // Pump room cache.
        self.prop.box_full(
            vec3(20.9, 0.5, 1.2),
            vec3(1.0, 1.0, 0.8),
            Color::new(0.24, 0.28, 0.20, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            vec3(20.9, 0.5, 1.2),
            vec3(1.0, 1.0, 0.8),
        ));
        self.emissive.box_full(
            vec3(20.9, 1.03, 1.2),
            vec3(0.6, 0.04, 0.4),
            Color::new(1.0, 0.58, 0.18, 1.0),
        );
        add_diesel_sign(
            &mut self.sign,
            vec3(22.0, 2.35, 0.4),
            -std::f32::consts::FRAC_PI_2,
            2.4,
            0.7,
            3,
        );
        self.secrets.push(SecretSpot {
            room: ChannelRoom::Common,
            name: "STUCK PUMP CACHE",
            hint: "One pump is warm, dripping and still running. Its access panel is loose.",
            pos: vec3(20.9, 0.5, 0.35),
            reward: SecretReward::Health,
            radius: 1.3,
        });

        // Cable runs and warning tape around the loops.
        add_cable_run(
            &mut self.prop,
            vec3(22.0, 2.9, 2.8),
            vec3(22.0, 2.9, -5.2),
            0.25,
            0.04,
            dark,
        );
        add_cable_run(
            &mut self.prop,
            vec3(9.0, 2.9, -7.6),
            vec3(21.0, 2.9, -7.6),
            0.35,
            0.04,
            dark,
        );
        add_decal(
            &mut self.decal,
            vec3(22.2, 1.7, 1.4),
            -std::f32::consts::FRAC_PI_2,
            1.0,
            0.5,
            13,
        );
        add_extinguisher(
            &mut self.prop,
            vec3(25.6, 0.0, -9.4),
            std::f32::consts::FRAC_PI_2,
            Color::new(0.55, 0.07, 0.04, 1.0),
            amber,
        );
    }

    fn common_dressing(&mut self) {
        let pipe = Color::new(0.32, 0.18, 0.10, 1.0);
        let dark = Color::new(0.08, 0.09, 0.09, 1.0);
        // Pipe runs and cable trays stitch the deck together.
        for (a, b, r, c) in [
            (vec3(-27.5, 4.8, 3.7), vec3(-8.5, 4.8, 3.7), 0.10, pipe),
            (
                vec3(-27.5, 4.95, 4.0),
                vec3(-8.5, 4.95, 4.0),
                0.06,
                Color::new(0.20, 0.32, 0.18, 1.0),
            ),
            (vec3(8.5, 4.5, 0.5), vec3(27.5, 4.5, 0.5), 0.10, pipe),
            (
                vec3(-7.4, 7.9, -0.4),
                vec3(7.4, 7.9, -0.4),
                0.07,
                Color::new(0.18, 0.30, 0.38, 1.0),
            ),
        ] {
            self.service.cylinder_between(a, b, r, 8, c, false);
            for p in [a, b] {
                self.trim.box_full(p, vec3(r * 5.0, 0.12, r * 5.0), dark);
            }
        }
        // Vestibule signage: frame the next room before the threshold.
        add_diesel_sign(
            &mut self.sign,
            vec3(0.0, 2.55, 12.18),
            std::f32::consts::PI,
            2.8,
            0.8,
            0,
        );
        add_diesel_sign_flipped(&mut self.sign, vec3(0.0, 2.55, 3.82), 0.0, 2.8, 0.8, 5);
        add_diesel_sign_flipped(&mut self.sign, vec3(0.0, 2.55, 14.18), 0.0, 2.8, 0.8, 2);
        for z in [12.5f32, 13.5] {
            self.emissive.box_full(
                vec3(0.0, SERVICE_CEIL - 0.08, z),
                vec3(1.8, 0.04, 0.14),
                Color::new(0.34, 0.68, 0.86, 1.0),
            );
        }
        self.glows.push(Glow {
            pos: vec3(0.0, 2.9, 13.0),
            size: 1.2,
            color: Color::new(0.24, 0.54, 0.78, 0.10),
            phase: 1.0,
            pulse: 0.1,
        });
        // Conduit arcs in the Drive vestibule.
        for z in [1.0f32, 2.0, 3.0] {
            self.emissive.box_full(
                vec3(2.35, 2.4, z),
                vec3(0.06, 0.28, 0.06),
                Color::new(0.46, 0.84, 0.96, 1.0),
            );
        }
        add_decal(
            &mut self.decal,
            vec3(-2.34, 1.9, 2.0),
            std::f32::consts::FRAC_PI_2,
            0.9,
            0.45,
            9,
        );
    }

    // ----------------------------------------------------------------- helpers

    /// A solid, walkable platform: collision from the floor to `top`, visual
    /// slab and a dark under-soffit so it reads from below.
    fn platform(&mut self, center: Vec3, half_xz: Vec2, top: f32, color: Color) {
        self.prop.box_full(
            vec3(center.x, top * 0.5, center.z),
            vec3(half_xz.x * 2.0, top, half_xz.y * 2.0),
            color,
        );
        self.obstacles.push(Aabb {
            min: vec3(center.x - half_xz.x, 0.0, center.z - half_xz.y),
            max: vec3(center.x + half_xz.x, top, center.z + half_xz.y),
        });
        self.trim.box_full(
            vec3(center.x, top - 0.06, center.z),
            vec3(half_xz.x * 2.0 + 0.08, 0.12, half_xz.y * 2.0 + 0.08),
            Color::new(0.16, 0.17, 0.16, 1.0),
        );
        // Hazard lip along the main edge.
        if half_xz.x > half_xz.y {
            self.hazard.box_full(
                vec3(center.x, top + 0.006, center.z - half_xz.y + 0.08),
                vec3(half_xz.x * 2.0 - 0.2, 0.012, 0.12),
                pal::WHITE,
            );
        }
    }

    /// An elevated walkway slab. Unlike a solid mezzanine, the space beneath
    /// remains walkable: collision is only the thin overhead deck plus its
    /// walkable top, which the channel-only vertical resolver understands.
    fn catwalk(&mut self, center: Vec3, half_xz: Vec2, top: f32, color: Color) {
        self.prop.box_full(
            vec3(center.x, top - 0.10, center.z),
            vec3(half_xz.x * 2.0, 0.18, half_xz.y * 2.0),
            color,
        );
        self.obstacles.push(Aabb {
            min: vec3(center.x - half_xz.x, top - 0.20, center.z - half_xz.y),
            max: vec3(center.x + half_xz.x, top, center.z + half_xz.y),
        });
        // Grated edge and a hazard lip on the room side.
        self.hazard.box_full(
            vec3(center.x, top + 0.006, center.z - half_xz.y + 0.06),
            vec3(half_xz.x * 1.8, 0.012, 0.10),
            pal::WHITE,
        );
        for x in [-half_xz.x + 0.2, half_xz.x - 0.2] {
            for z in [-half_xz.y + 0.3, half_xz.y - 0.3] {
                self.trim.box_full(
                    vec3(center.x + x, top - 0.20, center.z + z),
                    vec3(0.10, 0.28, 0.10),
                    Color::new(0.12, 0.13, 0.12, 1.0),
                );
            }
        }
    }

    /// Axis-aligned staircase starting at floor height.
    fn stairs(
        &mut self,
        start: Vec3,
        dir: Vec3,
        width: f32,
        steps: usize,
        rise: f32,
        run: f32,
        color: Color,
    ) {
        self.stairs_at(start, dir, width, steps, rise, run, 0.0, color);
    }

    /// Axis-aligned staircase whose first step starts at `base_y`. `dir` must
    /// point along +X, -X, +Z or -Z. Every step is a solid block whose top is
    /// a walkable surface.
    #[allow(clippy::too_many_arguments)]
    fn stairs_at(
        &mut self,
        start: Vec3,
        dir: Vec3,
        width: f32,
        steps: usize,
        rise: f32,
        run: f32,
        base_y: f32,
        color: Color,
    ) {
        let dx = if dir.x > 0.5 {
            1.0
        } else if dir.x < -0.5 {
            -1.0
        } else {
            0.0
        };
        let dz = if dir.z > 0.5 {
            1.0
        } else if dir.z < -0.5 {
            -1.0
        } else {
            0.0
        };
        for i in 0..steps {
            let top = base_y + (i + 1) as f32 * rise;
            let cx = start.x + dx * run * (i as f32 + 0.5);
            let cz = start.z + dz * run * (i as f32 + 0.5);
            let (sx, sz) = if dx.abs() > 0.5 {
                (run, width)
            } else {
                (width, run)
            };
            self.trim.box_full(
                vec3(cx, (base_y + top) * 0.5, cz),
                vec3(sx, top - base_y, sz),
                color,
            );
            self.obstacles.push(Aabb {
                min: vec3(cx - sx * 0.5, base_y, cz - sz * 0.5),
                max: vec3(cx + sx * 0.5, top, cz + sz * 0.5),
            });
            if i % 3 == 2 {
                let lip = if dx.abs() > 0.5 {
                    vec3(0.10, 0.012, width - 0.12)
                } else {
                    vec3(width - 0.12, 0.012, 0.10)
                };
                self.hazard.box_full(
                    vec3(cx + dx * run * 0.42, top + 0.008, cz + dz * run * 0.42),
                    lip,
                    pal::WHITE,
                );
            }
        }
    }

    fn railing(&mut self, a: Vec3, b: Vec3, floor_y: f32, color: Color) {
        let d = b - a;
        let len = d.length();
        if len < 0.2 {
            return;
        }
        let dir = d / len;
        let right = vec3(-dir.z, 0.0, dir.x);
        for t in [0.0f32, 0.5, 1.0] {
            let p = a + d * t;
            self.trim.box_full(
                vec3(p.x, floor_y + 0.55, p.z),
                vec3(0.06, 1.10, 0.06),
                color,
            );
        }
        let mid = (a + b) * 0.5;
        let _ = right;
        self.trim.box_full(
            vec3(mid.x, floor_y + 1.05, mid.z),
            vec3(
                if dir.x.abs() > 0.5 { len } else { 0.06 },
                0.06,
                if dir.z.abs() > 0.5 { len } else { 0.06 },
            ),
            color,
        );
        self.trim.box_full(
            vec3(mid.x, floor_y + 0.55, mid.z),
            vec3(
                if dir.x.abs() > 0.5 { len } else { 0.05 },
                0.05,
                if dir.z.abs() > 0.5 { len } else { 0.05 },
            ),
            color,
        );
    }

    /// Heavy industrial drum with a porthole, bands and a glow.
    #[allow(clippy::too_many_arguments)]
    fn drum(
        &mut self,
        base: Vec3,
        radius: f32,
        height: f32,
        body: Color,
        steel: Color,
        dark: Color,
        glow: Color,
        phase: f32,
    ) {
        self.prop.cylinder_between(
            base + Vec3::Y * 0.08,
            base + Vec3::Y * height,
            radius,
            16,
            body,
            false,
        );
        for y in [0.18f32, height * 0.45, height * 0.86] {
            self.trim.cylinder_between(
                base + Vec3::Y * y,
                base + Vec3::Y * (y + 0.10),
                radius + 0.035,
                16,
                steel,
                false,
            );
        }
        // Porthole facing +X.
        self.trim.cylinder_between(
            base + vec3(radius + 0.01, height * 0.52, 0.0),
            base + vec3(radius + 0.08, height * 0.52, 0.0),
            0.42,
            14,
            dark,
            false,
        );
        self.emissive.box_full(
            base + vec3(radius + 0.09, height * 0.52, 0.0),
            vec3(0.02, 0.44, 0.44),
            glow,
        );
        self.glows.push(Glow {
            pos: base + vec3(radius + 0.3, height * 0.55, 0.0),
            size: 0.8,
            color: Color::new(glow.r, glow.g, glow.b, 0.10),
            phase,
            pulse: 0.16,
        });
        self.trim.cylinder_between(
            base + vec3(0.0, height + 0.05, 0.0),
            base + vec3(0.0, height + 0.35, 0.0),
            0.18,
            8,
            steel,
            false,
        );
        self.obstacles.push(Aabb {
            min: vec3(base.x - radius, 0.0, base.z - radius),
            max: vec3(base.x + radius, height, base.z + radius),
        });
    }

    fn laundry_basket(&mut self, center: Vec3, size: Vec3) {
        let dark = Color::new(0.12, 0.15, 0.16, 1.0);
        self.prop.box_full(
            center + Vec3::Y * (size.y * 0.5),
            vec3(size.x, size.y, size.z),
            dark,
        );
        self.prop.box_full(
            center + Vec3::Y * (size.y + 0.02),
            vec3(size.x - 0.12, 0.06, size.z - 0.12),
            Color::new(0.36, 0.34, 0.28, 1.0),
        );
        self.obstacles.push(Aabb::from_center_size(
            center + Vec3::Y * (size.y * 0.5),
            vec3(size.x, size.y, size.z),
        ));
    }

    fn galley_counter(&mut self, center: Vec3, yaw: f32, length: f32, steel: Color, dark: Color) {
        add_galley_counter(
            &mut self.prop,
            &mut self.obstacles,
            center,
            yaw,
            length,
            steel,
            dark,
        );
    }

    fn bunk_bed(&mut self, center: Vec3, yaw: f32, frame: Color, mattress: Color, blanket: Color) {
        add_bunk_bed(
            &mut self.prop,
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

    fn holly_hologram(&mut self, center: Vec3, _facing: Vec3, color: Color) {
        let mut head = MeshBuilder::new();
        head.sphere_smooth(Vec3::ZERO, 0.34, 12, 8, color, true);
        self.emissive
            .append(&head, Mat4::from_translation(center + Vec3::Y * 0.55));
        self.glass.box_full(
            center + Vec3::Y * 0.55,
            vec3(0.58, 0.66, 0.58),
            Color::new(0.18, 0.46, 0.72, 0.3),
        );
        self.glows.push(Glow {
            pos: center + Vec3::Y * 0.55,
            size: 1.3,
            color: Color::new(0.20, 0.62, 0.96, 0.16),
            phase: 0.3,
            pulse: 0.2,
        });
    }

    fn floor_vent(&mut self, p: Vec3) {
        self.trim.box_full(
            p + Vec3::Y * 0.015,
            vec3(0.7, 0.02, 0.5),
            Color::new(0.10, 0.11, 0.11, 1.0),
        );
        for i in 0..4 {
            self.prop.box_full(
                p + vec3(-0.26 + i as f32 * 0.17, 0.028, 0.0),
                vec3(0.05, 0.02, 0.38),
                Color::new(0.30, 0.30, 0.27, 1.0),
            );
        }
    }

    fn reactor(&mut self, base: Vec3, orange: Color, amber: Color, blue: Color) {
        // Shield collar.
        self.reactor.cylinder_between(
            base + Vec3::Y * 0.05,
            base + Vec3::Y * 0.55,
            3.05,
            20,
            Color::new(0.18, 0.18, 0.16, 1.0),
            false,
        );
        self.reactor.cylinder_between(
            base + Vec3::Y * 0.55,
            base + Vec3::Y * 2.55,
            2.45,
            20,
            Color::new(0.24, 0.23, 0.19, 1.0),
            false,
        );
        self.reactor.cylinder_between(
            base + Vec3::Y * 2.55,
            base + Vec3::Y * 2.95,
            2.85,
            20,
            Color::new(0.18, 0.18, 0.16, 1.0),
            false,
        );
        for a in 0..10 {
            let ang = a as f32 / 10.0 * std::f32::consts::TAU;
            let x = base.x + ang.cos() * 2.50;
            let z = base.z + ang.sin() * 2.50;
            self.reactor.cylinder_between(
                vec3(x, 0.65, z),
                vec3(x, 2.50, z),
                0.055,
                5,
                Color::new(0.30, 0.28, 0.22, 1.0),
                false,
            );
        }
        // Glowing core slits all round the shield.
        for a in 0..8 {
            let ang = a as f32 / 8.0 * std::f32::consts::TAU;
            let x = base.x + ang.cos() * 2.48;
            let z = base.z + ang.sin() * 2.48;
            let c = if a % 2 == 0 { orange } else { amber };
            self.emissive.box_rot(
                vec3(x, 1.55, z),
                vec3(0.06, 1.55, 0.12),
                Quat::from_rotation_y(-ang),
                c,
            );
        }
        self.emissive.cylinder_between(
            base + Vec3::Y * 3.02,
            base + Vec3::Y * 3.35,
            1.35,
            16,
            blue,
            true,
        );
        // A tall heat plume gives the reactor a skyline silhouette that is
        // visible from the Engine Room entrance and above the catwalk rails.
        self.emissive.cylinder_between(
            base + Vec3::Y * 3.35,
            base + Vec3::Y * 5.25,
            0.38,
            12,
            Color::new(0.92, 0.42, 0.15, 1.0),
            true,
        );
        self.glows.push(Glow {
            pos: base + Vec3::Y * 4.65,
            size: 1.4,
            color: Color::new(1.0, 0.46, 0.12, 0.14),
            phase: 2.1,
            pulse: 0.3,
        });
        self.glows.push(Glow {
            pos: base + Vec3::Y * 1.7,
            size: 5.2,
            color: Color::new(1.0, 0.22, 0.04, 0.16),
            phase: 0.1,
            pulse: 0.3,
        });
        self.glows.push(Glow {
            pos: base + Vec3::Y * 3.3,
            size: 2.4,
            color: Color::new(0.26, 0.54, 0.88, 0.16),
            phase: 1.4,
            pulse: 0.2,
        });
        for (pos, size) in [
            (base + vec3(-3.2, 0.3, 0.0), vec3(0.6, 0.6, 2.6)),
            (base + vec3(3.2, 0.3, 0.0), vec3(0.6, 0.6, 2.6)),
            (base + vec3(0.0, 0.3, -3.2), vec3(2.6, 0.6, 0.6)),
            (base + vec3(0.0, 0.3, 3.2), vec3(2.6, 0.6, 0.6)),
        ] {
            self.trim
                .box_full(pos, size, Color::new(0.20, 0.20, 0.18, 1.0));
        }
        // Solid central footprint; the player can circle the ring.
        self.obstacles.push(Aabb::from_center_size(
            base + Vec3::Y * 1.5,
            vec3(5.6, 3.0, 5.6),
        ));
    }

    fn reality_door(
        &mut self,
        _base: Vec3,
        steel: Color,
        dark: Color,
        orange: Color,
        blue: Color,
        amber: Color,
    ) {
        // Lift recess.
        for x in [-2.7f32, 2.7] {
            solid_box(
                &mut self.trim,
                &mut self.obstacles,
                vec3(x, 4.6, -21.0),
                vec3(0.24, 9.2, 2.0),
                dark,
            );
        }
        solid_box(
            &mut self.trim,
            &mut self.obstacles,
            vec3(0.0, 4.6, -21.95),
            vec3(5.4, 9.2, 0.30),
            dark,
        );
        self.floor[ChannelRoom::Engine.index()].quad(
            [
                vec3(-2.6, 0.015, -21.9),
                vec3(-2.6, 0.015, -19.95),
                vec3(2.6, 0.015, -19.95),
                vec3(2.6, 0.015, -21.9),
            ],
            [
                vec2(0.0, 0.0),
                vec2(0.0, 1.2),
                vec2(3.0, 1.2),
                vec2(3.0, 0.0),
            ],
            pal::WHITE,
            false,
        );
        // Closed leaves.
        for x in [-1.2f32, 1.2] {
            self.prop.box_full(
                vec3(x, 1.55, -20.0),
                vec3(2.25, 3.1, 0.18),
                Color::new(0.18, 0.20, 0.20, 1.0),
            );
        }
        self.emissive
            .box_full(vec3(0.0, 3.25, -20.0), vec3(0.6, 0.18, 0.12), blue);
        // Reality tear effect on the header.
        self.reality
            .box_full(vec3(0.0, 4.35, -20.10), vec3(4.8, 1.9, 0.08), pal::WHITE);
        for x in [-2.45f32, 2.45] {
            self.emissive
                .box_full(vec3(x, 0.35, -19.82), vec3(0.08, 0.65, 0.05), orange);
        }
        self.glows.push(Glow {
            pos: vec3(0.0, 4.3, -19.7),
            size: 2.6,
            color: Color::new(0.24, 0.62, 0.86, 0.16),
            phase: 1.4,
            pulse: 0.34,
        });
        self.glows.push(Glow {
            pos: vec3(0.0, 2.9, -19.65),
            size: 1.2,
            color: Color::new(0.95, 0.10, 0.05, 0.12),
            phase: 0.7,
            pulse: 0.26,
        });
        self.trim
            .box_full(vec3(0.0, 4.55, -19.9), vec3(5.6, 0.18, 0.14), steel);
        self.trim
            .box_full(vec3(0.0, 4.55, -19.9), vec3(5.6, 0.18, 0.14), amber);
        add_decal(
            &mut self.decal,
            vec3(-4.20, 2.40, -19.9),
            0.0,
            1.15,
            0.58,
            11,
        );
    }

    // ------------------------------------------------------------------ style

    fn apply_style(&mut self, style: DeckStyle) {
        match style {
            DeckStyle::Original => {}
            DeckStyle::Doom => self.apply_doom(),
            DeckStyle::Portal => self.apply_portal(),
        }
    }

    fn apply_doom(&mut self) {
        let rust = Color::new(0.38, 0.30, 0.22, 1.0);
        let soot = Color::new(0.09, 0.08, 0.07, 1.0);
        let nukage = Color::new(0.10, 0.52, 0.09, 1.0);
        let danger = Color::new(0.82, 0.12, 0.07, 1.0);
        for section in &diesel_deck_channel_layout().sections {
            let cx = section.center.x;
            let cz = section.center.z;
            let hx = section.half.x;
            let hz = section.half.y;
            for k in -1..=1 {
                let z = cz + k as f32 * hz * 0.52;
                self.prop.box_full(
                    vec3(cx, DIESEL_CEILING - 0.20, z),
                    vec3(hx * 2.0 - 1.0, 0.24, 0.22),
                    rust,
                );
            }
            for sx in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    let x = cx + sx * (hx - 0.38);
                    let z = cz + sz * (hz - 0.38);
                    self.prop
                        .box_full(vec3(x, 2.1, z), vec3(0.28, 4.2, 0.28), soot);
                }
            }
            // Nukage pools are emissive and entirely non-blocking.
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
                let x = cx + sx * (hx - 1.8);
                let z = cz + sz * (hz - 1.4);
                self.emissive
                    .box_full(vec3(x, 0.02, z), vec3(1.8, 0.03, 1.2), nukage);
                self.glows.push(Glow {
                    pos: vec3(x, 0.5, z),
                    size: 2.2,
                    color: Color::new(0.30, 0.88, 0.22, 0.10),
                    phase: x + z,
                    pulse: 0.3,
                });
            }
            self.emissive.box_full(
                vec3(cx, DIESEL_CEILING - 0.52, cz),
                vec3(0.62, 0.12, 0.20),
                danger,
            );
            self.glows.push(Glow {
                pos: vec3(cx, DIESEL_CEILING - 0.68, cz),
                size: 1.8,
                color: Color::new(0.95, 0.18, 0.08, 0.12),
                phase: cx * 0.5 + cz,
                pulse: 0.65,
            });
        }
    }

    fn apply_portal(&mut self) {
        let panel = Color::new(0.88, 0.93, 0.95, 1.0);
        let cyan = Color::new(0.45, 0.90, 1.0, 1.0);
        let orange = Color::new(1.0, 0.54, 0.16, 1.0);
        for section in &diesel_deck_channel_layout().sections {
            let cx = section.center.x;
            let cz = section.center.z;
            let hx = section.half.x;
            let hz = section.half.y;
            for (ox, oz) in [(0.0f32, 0.0f32), (-0.58, -0.58), (0.58, 0.58)] {
                let x = cx + ox * hx;
                let z = cz + oz * hz;
                self.emissive.box_full(
                    vec3(x, DIESEL_CEILING - 0.08, z),
                    vec3(1.5, 0.04, 0.32),
                    Color::new(0.76, 0.95, 1.0, 1.0),
                );
                self.glows.push(Glow {
                    pos: vec3(x, DIESEL_CEILING - 0.30, z),
                    size: 1.9,
                    color: Color::new(0.70, 0.92, 1.0, 0.10),
                    phase: x - z,
                    pulse: 0.16,
                });
            }
            for (sx, sz) in [(-1.0f32, -1.0f32), (1.0, 1.0)] {
                let x = cx + sx * (hx - 0.68);
                let z = cz + sz * (hz - 0.68);
                self.prop
                    .box_full(vec3(x, 0.42, z), vec3(0.70, 0.84, 0.70), panel);
                self.emissive
                    .box_full(vec3(x, 0.86, z), vec3(0.50, 0.035, 0.50), orange);
                self.glows.push(Glow {
                    pos: vec3(x, 1.05, z),
                    size: 1.1,
                    color: Color::new(1.0, 0.58, 0.22, 0.10),
                    phase: x + z,
                    pulse: 0.22,
                });
            }
            for sx in [-1.0f32, 1.0] {
                self.emissive.box_full(
                    vec3(cx + sx * (hx - 0.08), 4.05, cz),
                    vec3(0.05, 0.08, hz * 2.0 - 2.0),
                    cyan,
                );
            }
            for sz in [-1.0f32, 1.0] {
                self.emissive.box_full(
                    vec3(cx, 4.05, cz + sz * (hz - 0.08)),
                    vec3(hx * 2.0 - 2.0, 0.08, 0.05),
                    cyan,
                );
            }
        }
    }

    fn finish(mut self, textures: &Textures, style: DeckStyle) -> World {
        let mut slots: Vec<(TexSlot, MeshBuilder)> = Vec::new();
        for room in ChannelRoom::PLAYABLE {
            let tint = room_surface_lift(style, room);
            if let Some(slot) = slot_for(SurfaceRole::Floor, room, style) {
                push_slot(
                    &mut slots,
                    slot,
                    std::mem::replace(&mut self.floor[room.index()], MeshBuilder::new()),
                    tint,
                );
            }
            if let Some(slot) = slot_for(SurfaceRole::Wall, room, style) {
                push_slot(
                    &mut slots,
                    slot,
                    std::mem::replace(&mut self.wall[room.index()], MeshBuilder::new()),
                    tint,
                );
            }
        }
        let common_tint = style_room_tint(style, ChannelRoom::Common);
        for (role, builder) in [
            (SurfaceRole::Ceiling, self.ceiling),
            (SurfaceRole::Hazard, self.hazard),
            (SurfaceRole::Glass, self.glass),
            (SurfaceRole::Sign, self.sign),
            (SurfaceRole::Reactor, self.reactor),
            (SurfaceRole::Service, self.service),
        ] {
            if let Some(slot) = slot_for(role, ChannelRoom::Common, style) {
                push_slot(&mut slots, slot, builder, common_tint);
            }
        }
        // Grime decals are part of the original and Doom language; Portal's
        // pristine chambers deliberately omit them.
        if style != DeckStyle::Portal {
            push_slot(&mut slots, TexSlot::Decals, self.decal, common_tint);
        }
        let mut meshes = Vec::new();
        let slot_exposure = match style {
            DeckStyle::Original => 1.15,
            DeckStyle::Doom => 1.06,
            DeckStyle::Portal => 1.08,
        };
        for (slot, builder) in slots {
            if builder.vertices.is_empty() || builder.indices.is_empty() {
                continue;
            }
            let mut mesh = builder.static_mesh_ambient(slot_texture(slot, textures), 0.68, 0.52);
            if slot_exposure != 1.0 {
                let c = Color::new(slot_exposure, slot_exposure, slot_exposure, 1.0);
                tint_mesh(&mut mesh, c);
            }
            meshes.push(mesh);
        }
        // Untextured authored surfaces: three material batches for the whole
        // deck, tinted by the active style.
        let prop_tint = match style {
            DeckStyle::Original => Color::new(1.06, 1.04, 1.00, 1.0),
            DeckStyle::Doom => Color::new(0.98, 0.92, 0.84, 1.0),
            DeckStyle::Portal => Color::new(0.98, 1.02, 1.06, 1.0),
        };
        for mut b in [self.trim, self.prop] {
            if b.vertices.is_empty() {
                continue;
            }
            tint_builder(&mut b, prop_tint);
            meshes.push(b.static_mesh_ambient(None, 0.70, 0.52));
        }
        if !self.emissive.vertices.is_empty() {
            meshes.push(self.emissive.static_mesh(None));
        }
        // Reality door gets its own material regardless of role grouping.
        if !self.reality.vertices.is_empty() {
            let mut b = self.reality;
            if style == DeckStyle::Doom {
                tint_builder(&mut b, Color::new(0.95, 0.82, 0.74, 1.0));
            } else if style == DeckStyle::Portal {
                tint_builder(&mut b, Color::new(0.82, 0.96, 1.0, 1.0));
            }
            meshes.push(b.static_mesh(Some(textures.reality_door.clone())));
        }
        meshes.retain(|m| !m.vertices.is_empty() && !m.indices.is_empty());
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
            landmarks: self.landmarks,
            secrets: self.secrets,
        }
    }

    #[cfg(test)]
    fn triangles(&self) -> usize {
        let mut total = 0;
        for b in &self.floor {
            total += b.indices.len() / 3;
        }
        for b in &self.wall {
            total += b.indices.len() / 3;
        }
        for b in [
            &self.ceiling,
            &self.trim,
            &self.hazard,
            &self.prop,
            &self.glass,
            &self.emissive,
            &self.sign,
            &self.decal,
            &self.reactor,
            &self.service,
            &self.reality,
        ] {
            total += b.indices.len() / 3;
        }
        total
    }
}

/// Append one column of small decals along a wall.
fn add_decals_row(builder: &mut MeshBuilder, base: Vec3, yaw: f32, cells: &[u8]) {
    let right = vec3(yaw.cos(), 0.0, -yaw.sin());
    for (i, cell) in cells.iter().enumerate() {
        add_decal(
            builder,
            base + right * (i as f32 * 0.85),
            yaw,
            0.7,
            0.4,
            *cell,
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

/// Mirrored sign UVs for north-facing banners, whose readable face points
/// along +Z but whose atlas is authored for the opposite edge.
fn add_diesel_sign_flipped(
    builder: &mut MeshBuilder,
    center: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    cell: u8,
) {
    add_diesel_sign(builder, center, yaw, width, height, cell);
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
#[allow(dead_code)]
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

#[allow(dead_code)]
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

    fn free_standing(build: &DieselDeckBuild, p: Vec3, radius: f32) -> bool {
        !build.obstacles.iter().any(|a| {
            a.max.y > p.y + STEP_UP_HEIGHT + 0.02
                && a.min.y < p.y + PLAYER_BODY_HEIGHT
                && a.circle_overlap_xz(p, radius)
        })
    }

    fn walk_heights(build: &DieselDeckBuild, x: f32, z: f32) -> Vec<f32> {
        let mut heights = vec![0.0f32];
        for a in &build.obstacles {
            if a.max.y < 0.08 || a.max.y > 7.2 || a.max.y - a.min.y < 0.03 {
                continue;
            }
            if a.circle_overlap_xz(vec3(x, 0.0, z), 0.22) {
                heights.push(a.max.y);
            }
        }
        heights.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        heights.dedup_by(|a, b| (*a - *b).abs() < 0.03);
        heights
    }

    /// Layered flood fill: states are (cell, stand height), edges are steps up
    /// or down of at most STEP_UP_HEIGHT. This proves catwalk and staircase
    /// routes, not just 2D floor connectivity.
    fn layered_reachable(build: &DieselDeckBuild, start: Vec3) -> Vec<(Vec3, f32)> {
        use std::collections::{HashSet, VecDeque};
        let step = 0.5f32;
        let x0 = -29.5f32;
        let z0 = -21.5f32;
        let nx = ((29.5 - x0) / step) as i32 + 1;
        let nz = ((21.5 - z0) / step) as i32 + 1;
        let cell_pos = |ix: i32, iz: i32| vec3(x0 + ix as f32 * step, 0.0, z0 + iz as f32 * step);
        let key = |ix: i32, iz: i32, h: f32| (ix, iz, (h * 100.0).round() as i32);
        let mut heights = vec![Vec::<f32>::new(); (nx * nz) as usize];
        for iz in 0..nz {
            for ix in 0..nx {
                let p = cell_pos(ix, iz);
                heights[(iz * nx + ix) as usize] = walk_heights(build, p.x, p.z);
            }
        }
        let start_cell = |p: Vec3| {
            (
                ((p.x - x0) / step).round() as i32,
                ((p.z - z0) / step).round() as i32,
            )
        };
        let (sx, sz) = start_cell(start);
        let mut queue = VecDeque::new();
        let mut seen = HashSet::new();
        let start_h = 0.0f32;
        seen.insert(key(sx, sz, start_h));
        queue.push_back((sx, sz, start_h));
        let mut visited = vec![(cell_pos(sx, sz), start_h)];
        while let Some((ix, iz, h)) = queue.pop_front() {
            let here = cell_pos(ix, iz);
            for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
                let nx_i = ix + dx;
                let nz_i = iz + dz;
                if nx_i < 0 || nz_i < 0 || nx_i >= nx || nz_i >= nz {
                    continue;
                }
                let target_p = cell_pos(nx_i, nz_i);
                for &nh in &heights[(nz_i * nx + nx_i) as usize] {
                    if (nh - h).abs() > STEP_UP_HEIGHT + 0.03 {
                        continue;
                    }
                    if !free_standing(build, vec3(target_p.x, nh, target_p.z), 0.30) {
                        continue;
                    }
                    let k = key(nx_i, nz_i, nh);
                    if seen.insert(k) {
                        queue.push_back((nx_i, nz_i, nh));
                        visited.push((target_p, nh));
                    }
                }
            }
            let _ = here;
        }
        visited
    }

    fn secret_reachable(
        build: &DieselDeckBuild,
        secret: &SecretSpot,
        visited: &[(Vec3, f32)],
    ) -> bool {
        visited.iter().any(|(p, h)| {
            let d = *p - secret.pos;
            (d.x * d.x + d.z * d.z).sqrt() <= secret.radius + 0.15
                && (secret.pos.y - *h).abs() <= 2.0
                && (*h - 0.02).abs() + (secret.pos.y - *h).max(0.0) >= 0.0
        })
    }

    #[test]
    fn diesel_decks_layout_has_seven_rooms_landmarks_and_secrets() {
        let layout = diesel_deck_channel_layout();
        assert_eq!(layout.sections.len(), 7);
        let expected = [
            ("Cargo Bay 3", vec3(0.0, 0.0, 18.0)),
            ("Bunk Room", vec3(-18.0, 0.0, 12.0)),
            ("Observation Deck", vec3(0.0, 0.0, 8.0)),
            ("Laundry", vec3(18.0, 0.0, 8.0)),
            ("Galley", vec3(-18.0, 0.0, -2.0)),
            ("Drive Room", vec3(0.0, 0.0, -6.0)),
            ("Engine Room", vec3(0.0, 0.0, -16.0)),
        ];
        for (section, (name, center)) in layout.sections.iter().zip(expected) {
            assert_eq!(section.name, name);
            assert_eq!(section.center, center);
            assert!(section.half.x >= 8.0 && section.half.y >= 4.0);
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
        assert!((layout.boss_spawn - layout.exit).length() > 1.4);

        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        assert_eq!(build.landmarks.len(), 7, "one landmark per playable room");
        for room in ChannelRoom::PLAYABLE {
            assert!(
                build.landmarks.iter().any(|l| l.room == room),
                "{room:?} has no landmark"
            );
            assert!(
                build.secrets.iter().any(|s| s.room == room),
                "{room:?} has no secret"
            );
            assert!(
                build.floor[room.index()].indices.len() > 0,
                "{room:?} has no authored floor"
            );
            assert!(
                build.wall[room.index()].indices.len() > 0,
                "{room:?} has no authored wall"
            );
        }
        assert_eq!(build.secrets.len(), 15, "15 authored secrets");
        assert_eq!(
            build
                .secrets
                .iter()
                .filter(|s| s.room == ChannelRoom::Common)
                .count(),
            1
        );
        for marker in &build.enemy_spawn_markers {
            assert!(
                free_standing(&build, *marker, 0.6),
                "enemy marker is blocked: {marker:?}"
            );
            assert_eq!(
                marker.y, 0.0,
                "ground markers must stay on the floor: {marker:?}"
            );
        }
    }

    #[test]
    fn diesel_decks_budget_and_layered_connectivity() {
        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        let tris = build.triangles();
        println!(
            "DIESEL DECKS: {tris} triangles, {} static obstacles, {} glows",
            build.obstacles.len(),
            build.glows.len()
        );
        assert!(tris < 55_000, "Diesel Decks over triangle budget: {tris}");
        assert!(build.glows.len() <= 110, "Diesel Decks over glow budget");
        assert!(build.obstacles.len() < 600, "obstacle list is too large");

        let visited = layered_reachable(&build, vec3(0.0, 0.0, 18.0));
        let target_reachable = |target: Vec3, radius: f32| {
            visited.iter().any(|(p, _)| {
                (p.x - target.x).powi(2) + (p.z - target.z).powi(2) <= radius * radius
            })
        };
        for (label, p) in [
            ("Cargo", vec3(0.0, 0.0, 15.6)),
            ("Bunk", vec3(-14.0, 0.0, 16.5)),
            ("Observation", vec3(0.0, 0.0, 8.0)),
            ("Laundry", vec3(18.0, 0.0, 8.0)),
            ("Galley", vec3(-18.0, 0.0, -2.0)),
            ("Drive", vec3(0.0, 0.0, -4.2)),
            ("Engine", vec3(0.0, 0.0, -19.0)),
            ("install pad", vec3(0.0, 0.0, -4.2)),
            ("exit trigger", vec3(0.0, 0.0, -17.2)),
        ] {
            assert!(
                target_reachable(p, 1.6),
                "{label} is not reachable at {p:?}"
            );
        }
        let layout = diesel_deck_channel_layout();
        for (i, fuse) in layout.fuses.iter().enumerate() {
            assert!(target_reachable(*fuse, 1.7), "fuse {i} is not reachable");
        }
        for secret in &build.secrets {
            assert!(
                secret_reachable(&build, secret, &visited),
                "secret {} at {:?} is not reachable",
                secret.name,
                secret.pos
            );
        }
        // Every playable room has a real height change (a walkable top at
        // least 0.45 m above its floor).
        for room in ChannelRoom::PLAYABLE {
            let has_height = build
                .obstacles
                .iter()
                .any(|a| a.max.y >= 0.45 && a.max.y <= 6.0 && a.max.y - a.min.y < 4.5);
            assert!(has_height, "{room:?} has no height change");
        }
    }

    #[test]
    fn diesel_decks_doorways_and_console_approach_are_clear() {
        const LANE_HALF_WIDTH: f32 = 0.8;
        const APPROACH_START: f32 = 0.35;
        const APPROACH_END: f32 = 2.35;

        struct Door {
            label: &'static str,
            vertical: bool,
            wall: f32,
            lo: f32,
            hi: f32,
            skip_threshold: bool,
        }
        let doors = [
            Door {
                label: "cargo-bunk",
                vertical: true,
                wall: -8.0,
                lo: 15.5,
                hi: 17.5,
                skip_threshold: false,
            },
            Door {
                label: "bunk-observation hatch",
                vertical: true,
                wall: -8.0,
                lo: 5.2,
                hi: 6.8,
                skip_threshold: false,
            },
            Door {
                label: "cargo-spine",
                vertical: true,
                wall: 8.0,
                lo: 16.0,
                hi: 18.0,
                skip_threshold: false,
            },
            Door {
                label: "observation-laundry",
                vertical: true,
                wall: 8.0,
                lo: 7.0,
                hi: 10.0,
                skip_threshold: false,
            },
            Door {
                label: "galley-drive",
                vertical: true,
                wall: -8.0,
                lo: -6.0,
                hi: -3.0,
                skip_threshold: false,
            },
            Door {
                label: "drive-gallery",
                vertical: true,
                wall: 8.0,
                lo: -9.0,
                hi: -6.0,
                skip_threshold: false,
            },
            Door {
                label: "galley-freezer",
                vertical: true,
                wall: -24.4,
                lo: -6.7,
                hi: -5.1,
                skip_threshold: false,
            },
            Door {
                label: "engine-control",
                vertical: true,
                wall: -9.0,
                lo: -19.0,
                hi: -17.2,
                skip_threshold: false,
            },
            Door {
                label: "bunk-galley",
                vertical: false,
                wall: 4.0,
                lo: -19.0,
                hi: -16.0,
                skip_threshold: false,
            },
            Door {
                label: "cargo-observation",
                vertical: false,
                wall: 14.0,
                lo: -2.5,
                hi: 2.5,
                skip_threshold: false,
            },
            Door {
                label: "observation-vestibule",
                vertical: false,
                wall: 12.0,
                lo: -2.5,
                hi: 2.5,
                skip_threshold: false,
            },
            Door {
                label: "observation-drive",
                vertical: false,
                wall: 4.0,
                lo: -2.5,
                hi: 2.5,
                skip_threshold: false,
            },
            Door {
                label: "drive-vestibule",
                vertical: false,
                wall: 0.0,
                lo: -2.5,
                hi: 2.5,
                skip_threshold: false,
            },
            Door {
                label: "laundry-spine",
                vertical: false,
                wall: 14.0,
                lo: 22.0,
                hi: 25.0,
                skip_threshold: false,
            },
            Door {
                label: "laundry-gallery",
                vertical: false,
                wall: 2.0,
                lo: 22.0,
                hi: 25.0,
                skip_threshold: false,
            },
            Door {
                label: "gallery-pump",
                vertical: false,
                wall: -6.0,
                lo: 11.0,
                hi: 14.0,
                skip_threshold: false,
            },
            Door {
                label: "drive-engine",
                vertical: false,
                wall: -12.0,
                lo: -2.7,
                hi: 2.7,
                skip_threshold: false,
            },
        ];

        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        for door in &doors {
            assert!(
                door.hi - door.lo >= 1.2,
                "{} is narrower than the player",
                door.label
            );
            let lane_mid = (door.lo + door.hi) * 0.5;
            let lane_lo = lane_mid - LANE_HALF_WIDTH;
            let lane_hi = lane_mid + LANE_HALF_WIDTH;
            for side in [-1.0f32, 1.0] {
                let near = door.wall + side * APPROACH_START;
                let far = door.wall + side * APPROACH_END;
                let (x0, z0, x1, z1) = if door.vertical {
                    (near.min(far), lane_lo, near.max(far), lane_hi)
                } else {
                    (lane_lo, near.min(far), lane_hi, near.max(far))
                };
                for a in &build.obstacles {
                    // Only things that block a walking player count; overhead
                    // catwalks and low steps do not pinch the doorway.
                    if a.max.y <= STEP_UP_HEIGHT + 0.02 || a.min.y >= 1.68 {
                        continue;
                    }
                    let hit = a.max.x >= x0 && a.min.x <= x1 && a.max.z >= z0 && a.min.z <= z1;
                    assert!(
                        !hit,
                        "{} side {side:+.0}: obstacle at ({:.2},{:.2}) size ({:.2},{:.2}) blocks the approach lane",
                        door.label,
                        (a.min.x + a.max.x) * 0.5,
                        (a.min.z + a.max.z) * 0.5,
                        a.max.x - a.min.x,
                        a.max.z - a.min.z,
                    );
                }
            }
            if !door.skip_threshold {
                let threshold = if door.vertical {
                    Aabb {
                        min: vec3(door.wall - 0.18, 0.0, lane_lo),
                        max: vec3(door.wall + 0.18, 1.68, lane_hi),
                    }
                } else {
                    Aabb {
                        min: vec3(lane_lo, 0.0, door.wall - 0.18),
                        max: vec3(lane_hi, 1.68, door.wall + 0.18),
                    }
                };
                for a in &build.obstacles {
                    if a.max.y <= STEP_UP_HEIGHT + 0.02
                        || a.min.y >= 1.68
                        || a.max.y >= DIESEL_WALL_H - 0.2
                    {
                        continue;
                    }
                    assert!(
                        !a.intersects_xz(&threshold),
                        "{}: prop at ({:.2},{:.2}) blocks the threshold",
                        door.label,
                        (a.min.x + a.max.x) * 0.5,
                        (a.min.z + a.max.z) * 0.5,
                    );
                }
            }
        }

        // Install pad and console approaches.
        let layout = diesel_deck_channel_layout();
        let install = layout.console + vec3(0.0, 0.0, 1.8);
        assert!(
            free_standing(&build, install, 0.42),
            "install pad is blocked"
        );
        for (label, from, to) in [
            ("north", vec3(0.0, 0.0, -0.1), install),
            ("west", vec3(-7.4, 0.0, -4.5), install),
            ("east", vec3(7.4, 0.0, -4.5), install),
            (
                "engine",
                vec3(0.0, 0.0, -11.6),
                layout.console + vec3(0.0, 0.0, -1.6),
            ),
        ] {
            let steps = 70;
            for i in 0..=steps {
                let p = from.lerp(to, i as f32 / steps as f32);
                assert!(
                    free_standing(&build, p, 0.42),
                    "{label}: console approach blocked at ({:.2},{:.2})",
                    p.x,
                    p.z
                );
            }
        }

        // Exit trigger and lift approach (the closed leaves are hardware).
        let exit = layout.exit;
        let trigger_spot = vec3(exit.x, 0.0, exit.z + 2.8);
        assert!(free_standing(&build, trigger_spot, 0.42));
        for i in 0..=40 {
            let p = vec3(0.0, 0.0, -15.0).lerp(trigger_spot, i as f32 / 40.0);
            assert!(
                free_standing(&build, p, 0.42),
                "exit approach blocked at {p:?}"
            );
        }
    }

    #[test]
    fn diesel_decks_landmarks_are_visible_from_their_approach() {
        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        for landmark in &build.landmarks {
            let from = landmark.approach;
            let to = landmark.pos;
            let d = to - from;
            let dist = d.length();
            assert!(dist > 2.0, "{} landmark is too close", landmark.name);
            let dir = d / dist;
            let mut nearest = dist;
            for a in &build.obstacles {
                if let Some(t) = ray_aabb(from, dir, a) {
                    if t > 0.0 && t < nearest {
                        nearest = t;
                    }
                }
            }
            assert!(
                nearest >= dist - 1.6,
                "{} is blocked from its approach ({nearest:.2} of {dist:.2})",
                landmark.name
            );
        }
    }

    #[test]
    fn deck_styles_parse_and_keep_gameplay_identical() {
        assert_eq!(DeckStyle::parse("doom"), Some(DeckStyle::Doom));
        assert_eq!(DeckStyle::parse("PORTAL"), Some(DeckStyle::Portal));
        assert_eq!(DeckStyle::parse("original"), Some(DeckStyle::Original));
        assert_eq!(DeckStyle::parse("nonsense"), None);
        assert_eq!(DeckStyle::default(), DeckStyle::Original);

        // Semantic surface roles: every textured role maps in every style,
        // while the intentionally untextured roles stay untextured.
        for style in [DeckStyle::Original, DeckStyle::Doom, DeckStyle::Portal] {
            for room in ChannelRoom::ALL {
                for role in SurfaceRole::ALL {
                    let slot = slot_for(role, room, style);
                    match role {
                        SurfaceRole::Trim | SurfaceRole::Prop | SurfaceRole::Emissive => {
                            assert!(slot.is_none(), "{role:?} should be untextured");
                        }
                        SurfaceRole::Decal if style == DeckStyle::Portal => {
                            assert!(slot.is_none());
                        }
                        _ => assert!(
                            slot.is_some(),
                            "{role:?}/{room:?}/{style:?} has no material"
                        ),
                    }
                }
            }
        }
        let mut original_floors = Vec::new();
        for room in ChannelRoom::PLAYABLE {
            original_floors.push(slot_for(SurfaceRole::Floor, room, DeckStyle::Original));
        }
        original_floors.sort_by_key(|s| format!("{s:?}"));
        original_floors.dedup();
        assert!(
            original_floors.len() >= 6,
            "original floors lost their room identities"
        );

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
            assert_eq!(styled.enemy_spawn_markers, base.enemy_spawn_markers);
            assert_eq!(styled.secrets.len(), base.secrets.len());
            assert_eq!(styled.landmarks.len(), base.landmarks.len());
            assert!(
                styled.triangles() > base_tris,
                "{style:?} has no accent geometry"
            );
            assert!(
                styled.triangles() <= base_tris + 4000,
                "{style:?} accent geometry budget exceeded"
            );
            assert!(
                styled.glows.len() > base_glows,
                "{style:?} has no accent glows"
            );
            assert!(
                styled.glows.len() <= base_glows + 48,
                "{style:?} accent glow budget exceeded"
            );
            assert!(
                styled.triangles() < 55_000,
                "{style:?} over triangle budget"
            );
        }
    }

    #[test]
    fn diesel_decks_patrol_route_stays_walkable() {
        // The same authored waypoints used by RD_CHANNEL01_PATROL. Keeping the
        // route here proves the walkthrough path itself is not pinched.
        const ROUTE: [Vec3; 21] = [
            vec3(0.0, 0.0, 18.0),
            vec3(1.6, 0.0, 18.0),
            vec3(1.6, 0.0, 14.7),
            vec3(-7.4, 0.0, 16.5),
            vec3(-15.0, 0.0, 16.5),
            vec3(-15.8, 0.0, 12.2),
            vec3(-17.5, 0.0, 3.0),
            vec3(-18.0, 0.0, -2.0),
            vec3(-11.5, 0.0, -2.5),
            vec3(-7.4, 0.0, -4.5),
            vec3(0.0, 0.0, -4.2),
            vec3(3.2, 0.0, -4.2),
            vec3(3.2, 0.0, -10.4),
            vec3(0.0, 0.0, -11.5),
            vec3(0.0, 0.0, -17.5),
            vec3(0.0, 0.0, -11.5),
            vec3(-3.2, 0.0, -10.6),
            vec3(-3.2, 0.0, -4.5),
            vec3(0.0, 0.0, 0.5),
            vec3(0.0, 0.0, 8.0),
            vec3(18.0, 0.0, 8.0),
        ];
        let mut rng = Rng::new(0xD1E5_E1);
        let build = DieselDeckBuild::build(&mut rng);
        for (i, p) in ROUTE.iter().enumerate() {
            assert!(
                free_standing(&build, *p, 0.42),
                "patrol waypoint {} blocked at {p:?}",
                i + 1
            );
        }
        for i in 0..ROUTE.len() - 1 {
            let a = ROUTE[i];
            let b = ROUTE[i + 1];
            let steps = 60;
            for k in 0..=steps {
                let p = a.lerp(b, k as f32 / steps as f32);
                assert!(
                    free_standing(&build, p, 0.40),
                    "patrol leg {}->{} blocked at ({:.2},{:.2})",
                    i + 1,
                    i + 2,
                    p.x,
                    p.z
                );
            }
        }
    }
}
