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

pub struct World {
    pub half_x: f32,
    pub half_z: f32,
    pub wall_h: f32,
    pub obstacles: Vec<Aabb>,
    pub meshes: Vec<Mesh>,
    pub glows: Vec<Glow>,
    pub vents: Vec<Vec3>,
    pub player_spawn: Vec3,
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
        let mut crate_b = MeshBuilder::new();
        let mut hazard_b = MeshBuilder::new();
        let mut sign_b = MeshBuilder::new();
        let mut warning_b = MeshBuilder::new();
        let mut detail_b = MeshBuilder::new();
        let mut emissive_b = MeshBuilder::new();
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

        // -------------------------------------------------------------- crates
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
            crate_b.box_full(
                vec3(x, h * 0.5, z),
                vec3(w, h, d),
                Color::new(0.9, 0.92, 0.86, 1.0),
            );
            obstacles.push(aabb);
            placed += 1;
            if rng.chance(0.28) && h < 1.5 {
                let w2 = w * rng.range(0.45, 0.7);
                let d2 = d * rng.range(0.45, 0.7);
                let h2 = rng.range(0.45, 0.8);
                crate_b.box_full(
                    vec3(
                        x + rng.range(-0.15, 0.15),
                        h + h2 * 0.5,
                        z + rng.range(-0.15, 0.15),
                    ),
                    vec3(w2, h2, d2),
                    Color::new(0.82, 0.86, 0.8, 1.0),
                );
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
        meshes.push(warning_b.static_mesh(Some(textures.warning.clone())));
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
            player_spawn,
        }
    }

    pub fn draw(&self) {
        for mesh in &self.meshes {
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
