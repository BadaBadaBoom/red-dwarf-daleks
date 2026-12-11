use macroquad::prelude::*;

use crate::gfx::{Billboard, MeshBuilder, pal};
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
}
