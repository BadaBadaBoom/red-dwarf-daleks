#![allow(dead_code)]

use macroquad::prelude::*;

use crate::gfx::{self, MeshBuilder};
use crate::rng::Rng;
use crate::world::World;

/// Hard population cap so a breeding cascade cannot hurt frame rate.
pub const MAX_TRIBBLES: usize = 10;

const SPAWN_MIN: f32 = 13.0;
const SPAWN_MAX: f32 = 22.0;
const BREED_MIN: f32 = 17.0;
const BREED_MAX: f32 = 27.0;
const PET_COOLDOWN: f32 = 8.0;
const TRIBBLE_RADIUS: f32 = 0.24;
const TINTS: [Color; 4] = [
    Color::new(0.95, 0.86, 0.72, 1.0),
    Color::new(0.82, 0.62, 0.44, 1.0),
    Color::new(0.68, 0.68, 0.74, 1.0),
    Color::new(0.86, 0.74, 0.55, 1.0),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TribbleEvent {
    Spawned(Vec3),
    Bred(Vec3),
    Petted(Vec3),
    Popped(Vec3),
    Coo(Vec3),
}

pub struct Tribble {
    pub pos: Vec3,
    pub scale: f32,
    pub tint_index: usize,
    vel: Vec3,
    phase: f32,
    pet_cd: f32,
    wander_t: f32,
    happy_t: f32,
}

impl Tribble {
    pub fn tint_color(&self) -> Color {
        TINTS[self.tint_index]
    }
}

pub struct TribbleSystem {
    pub tribbles: Vec<Tribble>,
    mesh_hd: [Mesh; 4],
    mesh_mid: [Mesh; 4],
    mesh_lod: [Mesh; 4],
    spawn_timer: f32,
    breed_timer: f32,
    coo_timer: f32,
    pub petted: u32,
    pub popped: u32,
    pub absorbed: u32,
}

impl Default for TribbleSystem {
    fn default() -> Self {
        Self::new()
    }
}

impl TribbleSystem {
    pub fn new() -> Self {
        Self {
            tribbles: Vec::new(),
            mesh_hd: {
                let mesh = crate::obj::load_obj(include_str!("../assets/tribble_hd.obj"));
                std::array::from_fn(|i| gfx::bake_model_tinted(&mesh, TINTS[i]))
            },
            mesh_mid: {
                let mesh = crate::obj::load_obj(include_str!("../assets/tribble_mid.obj"));
                std::array::from_fn(|i| gfx::bake_model_tinted(&mesh, TINTS[i]))
            },
            mesh_lod: {
                let mesh = crate::obj::load_obj(include_str!("../assets/tribble_lod.obj"));
                std::array::from_fn(|i| gfx::bake_model_tinted(&mesh, TINTS[i]))
            },
            spawn_timer: 10.0,
            breed_timer: 20.0,
            coo_timer: 5.0,
            petted: 0,
            popped: 0,
            absorbed: 0,
        }
    }

    pub fn reset(&mut self) {
        self.tribbles.clear();
        self.spawn_timer = 10.0;
        self.breed_timer = 20.0;
        self.coo_timer = 5.0;
        self.petted = 0;
        self.popped = 0;
        self.absorbed = 0;
    }

    pub fn count(&self) -> usize {
        self.tribbles.len()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Tribble> {
        self.tribbles.iter()
    }

    /// Try to place a tribble at a world position. Returns false when the
    /// population cap has been reached.
    pub fn spawn_at(&mut self, mut pos: Vec3, world: &World, rng: &mut Rng) -> bool {
        if self.tribbles.len() >= MAX_TRIBBLES {
            return false;
        }
        pos.y = 0.0;
        world.collide(&mut pos, TRIBBLE_RADIUS);
        self.tribbles.push(Tribble {
            pos,
            scale: rng.range(0.82, 1.12),
            tint_index: rng.usize(TINTS.len()),
            vel: Vec3::ZERO,
            phase: rng.range(0.0, std::f32::consts::TAU),
            pet_cd: 0.0,
            wander_t: rng.range(0.1, 1.2),
            happy_t: 0.0,
        });
        true
    }

    /// Spawn a small group from the arena's vents, used for the wave-3
    /// infestation event. Returns how many were placed.
    pub fn spawn_tide(
        &mut self,
        world: &World,
        player_pos: Vec3,
        rng: &mut Rng,
        count: usize,
    ) -> usize {
        let mut spawned = 0;
        for _ in 0..count {
            if self.tribbles.len() >= MAX_TRIBBLES {
                break;
            }
            let Some(pos) = spawn_point(world, player_pos, rng) else {
                break;
            };
            if self.spawn_at(pos, world, rng) {
                spawned += 1;
            }
        }
        spawned
    }

    /// Advance the infestation. Returns presentation/gameplay events for the
    /// caller to turn into score, toasts and sounds.
    pub fn update(
        &mut self,
        dt: f32,
        world: &World,
        player_pos: Vec3,
        rng: &mut Rng,
    ) -> Vec<TribbleEvent> {
        let mut events = Vec::new();

        self.spawn_timer -= dt;
        if self.spawn_timer <= 0.0 {
            self.spawn_timer = rng.range(SPAWN_MIN, SPAWN_MAX);
            if self.tribbles.len() < MAX_TRIBBLES {
                if let Some(pos) = spawn_point(world, player_pos, rng) {
                    if self.spawn_at(pos, world, rng) {
                        events.push(TribbleEvent::Spawned(pos));
                    }
                }
            }
        }

        self.breed_timer -= dt;
        if self.breed_timer <= 0.0 {
            self.breed_timer = rng.range(BREED_MIN, BREED_MAX);
            if !self.tribbles.is_empty() && self.tribbles.len() < MAX_TRIBBLES {
                let parent = self.tribbles[rng.usize(self.tribbles.len())].pos;
                let pos = parent + vec3(rng.range(-0.55, 0.55), 0.0, rng.range(-0.55, 0.55));
                if self.spawn_at(pos, world, rng) {
                    events.push(TribbleEvent::Bred(pos));
                }
            }
        }

        self.coo_timer -= dt;
        if self.coo_timer <= 0.0 {
            self.coo_timer = rng.range(5.0, 9.0);
            if !self.tribbles.is_empty() {
                let t = &self.tribbles[rng.usize(self.tribbles.len())];
                events.push(TribbleEvent::Coo(t.pos));
            }
        }

        let mut petted = self.petted;
        for t in &mut self.tribbles {
            t.pet_cd = (t.pet_cd - dt).max(0.0);
            t.happy_t = (t.happy_t - dt).max(0.0);
            t.wander_t -= dt;

            if t.wander_t <= 0.0 {
                t.wander_t = rng.range(1.2, 3.8);
                let a = rng.range(0.0, std::f32::consts::TAU);
                let speed = rng.range(0.16, 0.52);
                t.vel = vec3(a.cos() * speed, 0.0, a.sin() * speed);
            }

            t.pos += t.vel * dt;
            let before = t.pos;
            world.collide(&mut t.pos, TRIBBLE_RADIUS);
            if (t.pos - before).length_squared() > 1e-5 {
                t.vel = -t.vel;
                t.wander_t = rng.range(0.5, 1.5);
            }
            t.pos.y = 0.0;
            t.phase += dt * (1.3 + t.vel.length() * 2.0 + t.happy_t * 4.0);

            if t.pet_cd <= 0.0 && (t.pos - player_pos).length_squared() < 0.85 * 0.85 {
                t.pet_cd = PET_COOLDOWN;
                t.happy_t = 1.2;
                petted += 1;
                events.push(TribbleEvent::Petted(t.pos));
            }
        }
        self.petted = petted;

        events
    }

    pub fn draw(&self, time: f32, eye: Vec3) {
        let mut order: Vec<(f32, usize)> = self
            .tribbles
            .iter()
            .enumerate()
            .map(|(i, t)| ((t.pos - eye).length_squared(), i))
            .collect();
        order.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
        for (rank, (dist2, i)) in order.iter().enumerate() {
            let t = &self.tribbles[*i];
            let bob = (time * 2.2 + t.phase).sin().abs() * 0.035;
            let squash = 1.0 + (time * 4.0 + t.phase).sin() * 0.025;
            let model = Mat4::from_translation(t.pos + vec3(0.0, 0.20 + bob, 0.0))
                * Mat4::from_rotation_y(t.phase * 0.35)
                * Mat4::from_scale(vec3(t.scale * squash, t.scale / squash, t.scale * squash));
            let mesh = if rank == 0 && *dist2 < 144.0 {
                &self.mesh_hd[t.tint_index]
            } else if rank < 5 {
                &self.mesh_mid[t.tint_index]
            } else {
                &self.mesh_lod[t.tint_index]
            };
            gfx::draw_model_baked(mesh, model);
        }
    }

    /// Pop every tribble intersecting a hitscan beam. Returns their positions.
    pub fn pop_ray(&mut self, origin: Vec3, dir: Vec3, max_t: f32) -> Vec<Vec3> {
        let mut hits = Vec::new();
        let mut i = self.tribbles.len();
        while i > 0 {
            i -= 1;
            let center = self.tribbles[i].pos + Vec3::Y * 0.18;
            let to = center - origin;
            let t = to.dot(dir).clamp(0.0, max_t);
            let closest = origin + dir * t;
            if (closest - center).length_squared() < 0.28 * 0.28 {
                let pos = self.tribbles.swap_remove(i).pos;
                self.popped += 1;
                hits.push(pos);
            }
        }
        hits
    }

    /// Let a Dalek bolt be absorbed by a tribble in its path. Returns the
    /// tribble position so the caller can spawn fluff.
    pub fn absorb_bolt(&mut self, prev: Vec3, pos: Vec3) -> Option<Vec3> {
        let seg = pos - prev;
        let len = seg.length();
        if len < 1e-5 {
            return None;
        }
        let dir = seg / len;
        let mut i = self.tribbles.len();
        while i > 0 {
            i -= 1;
            let center = self.tribbles[i].pos + Vec3::Y * 0.18;
            let to = center - prev;
            let t = to.dot(dir).clamp(0.0, len);
            let closest = prev + dir * t;
            if (closest - center).length_squared() < 0.30 * 0.30 {
                let pos = self.tribbles.swap_remove(i).pos;
                self.absorbed += 1;
                return Some(pos);
            }
        }
        None
    }
}

fn spawn_point(world: &World, player_pos: Vec3, rng: &mut Rng) -> Option<Vec3> {
    if !world.vents.is_empty() && rng.chance(0.6) {
        let vent = world.vents[rng.usize(world.vents.len())];
        let pos = vent + vec3(rng.range(-0.7, 0.7), 0.0, rng.range(-0.7, 0.7));
        if !world.point_blocked(pos, TRIBBLE_RADIUS) {
            return Some(pos);
        }
    }
    for _ in 0..12 {
        let pos = vec3(
            rng.range(-world.half_x + 0.8, world.half_x - 0.8),
            0.0,
            rng.range(-world.half_z + 0.8, world.half_z - 0.8),
        );
        if world.point_blocked(pos, TRIBBLE_RADIUS) {
            continue;
        }
        if (pos - player_pos).length_squared() < 2.5 * 2.5 {
            continue;
        }
        return Some(pos);
    }
    None
}

#[allow(dead_code)]
fn build_tribble_mesh() -> Mesh {
    let mut b = MeshBuilder::new();
    let fur = Color::new(0.62, 0.47, 0.33, 1.0);
    let fur_light = Color::new(0.76, 0.62, 0.46, 1.0);
    let fur_dark = Color::new(0.42, 0.30, 0.20, 1.0);
    let eye = Color::new(0.035, 0.025, 0.02, 1.0);
    let glint = Color::new(0.92, 0.9, 0.82, 1.0);

    b.sphere_smooth(Vec3::ZERO, 0.235, 12, 8, fur, false);
    for (center, radius, color) in [
        (vec3(0.105, 0.02, 0.02), 0.145, fur_light),
        (vec3(-0.105, 0.0, -0.015), 0.135, fur_light),
        (vec3(0.0, 0.045, -0.11), 0.125, fur_dark),
    ] {
        b.sphere_smooth(center, radius, 9, 6, color, false);
    }

    for k in 0..10 {
        let a = k as f32 / 10.0 * std::f32::consts::TAU;
        let y = if k % 2 == 0 { 0.06 } else { -0.04 };
        let base = vec3(a.cos() * 0.215, y, a.sin() * 0.215);
        let tip = base * 1.27 + Vec3::Y * 0.035;
        b.cone_smooth_between(base, tip, 0.034, 0.0, 5, fur_dark, false);
    }

    b.sphere_smooth(vec3(0.072, 0.05, 0.213), 0.032, 8, 5, eye, false);
    b.sphere_smooth(vec3(-0.072, 0.05, 0.213), 0.032, 8, 5, eye, false);
    b.sphere_smooth(vec3(0.080, 0.061, 0.236), 0.009, 6, 4, glint, false);
    b.sphere_smooth(vec3(-0.064, 0.061, 0.236), 0.009, 6, 4, glint, false);

    b.dynamic_mesh(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Aabb, DeckStyle};

    fn test_world() -> World {
        World {
            half_x: 10.0,
            half_z: 8.0,
            wall_h: 4.5,
            obstacles: vec![Aabb {
                min: vec3(3.0, 0.0, 3.0),
                max: vec3(5.0, 2.0, 5.0),
            }],
            meshes: Vec::new(),
            glows: Vec::new(),
            vents: vec![vec3(-4.0, 0.0, 3.0)],
            crates: Vec::new(),
            player_spawn: vec3(0.0, 0.0, 6.0),
            nav_console: None,
            enemy_spawn_markers: Vec::new(),
            channel: None,
            deck_style: DeckStyle::Original,
            landmarks: Vec::new(),
            secrets: Vec::new(),
        }
    }

    #[test]
    fn embedded_tribble_budgets() {
        let hd = crate::obj::load_obj(include_str!("../assets/tribble_hd.obj"));
        let mid = crate::obj::load_obj(include_str!("../assets/tribble_mid.obj"));
        let lod = crate::obj::load_obj(include_str!("../assets/tribble_lod.obj"));
        let hd_tris = hd.indices.len() / 3;
        let mid_tris = mid.indices.len() / 3;
        let lod_tris = lod.indices.len() / 3;
        println!(
            "TRIBBLE HD: {} verts {} tris; MID: {} verts {} tris; LOD: {} verts {} tris",
            hd.vertices.len(),
            hd_tris,
            mid.vertices.len(),
            mid_tris,
            lod.vertices.len(),
            lod_tris
        );
        assert!(!hd.vertices.is_empty());
        assert!(!mid.vertices.is_empty());
        assert!(!lod.vertices.is_empty());
        assert!(hd.vertices.len() <= u16::MAX as usize);
        assert!(mid.vertices.len() <= u16::MAX as usize);
        assert!(lod.vertices.len() <= u16::MAX as usize);
        assert!(hd_tris >= 8_000, "tribble high LOD is not detailed enough");
        assert!(hd_tris < 20_000);
        assert!(mid_tris < 6_000);
        assert!(lod_tris < 3_000);
    }

    #[test]
    fn tribble_mesh_is_low_poly() {
        let mesh = build_tribble_mesh();
        assert!(!mesh.vertices.is_empty());
        assert!(mesh.vertices.len() < 1_500);
        assert!(mesh.indices.len() < 3_000);
    }

    #[test]
    fn population_is_capped() {
        let world = test_world();
        let mut rng = Rng::new(7);
        let mut sys = TribbleSystem::new();
        for i in 0..40 {
            sys.spawn_at(vec3(-6.0 + i as f32 * 0.2, 0.0, -3.0), &world, &mut rng);
        }
        assert_eq!(sys.count(), MAX_TRIBBLES);
    }

    #[test]
    fn petting_has_a_cooldown() {
        let world = test_world();
        let mut rng = Rng::new(11);
        let mut sys = TribbleSystem::new();
        assert!(sys.spawn_at(vec3(0.0, 0.0, 0.0), &world, &mut rng));
        let events = sys.update(0.016, &world, vec3(0.2, 0.0, 0.0), &mut rng);
        assert!(events.iter().any(|e| matches!(e, TribbleEvent::Petted(_))));
        let events = sys.update(0.016, &world, vec3(0.2, 0.0, 0.0), &mut rng);
        assert!(!events.iter().any(|e| matches!(e, TribbleEvent::Petted(_))));
        assert_eq!(sys.petted, 1);
    }

    #[test]
    fn beams_and_bolts_pop_tribbles() {
        let world = test_world();
        let mut rng = Rng::new(3);
        let mut sys = TribbleSystem::new();
        assert!(sys.spawn_at(vec3(0.0, 0.0, 0.0), &world, &mut rng));
        let hit = sys.pop_ray(vec3(0.0, 0.18, 3.0), -Vec3::Z, 10.0);
        assert_eq!(hit.len(), 1);
        assert_eq!(sys.popped, 1);

        assert!(sys.spawn_at(vec3(0.0, 0.0, 0.0), &world, &mut rng));
        let hit = sys.absorb_bolt(vec3(0.0, 0.18, 1.0), vec3(0.0, 0.18, -1.0));
        assert!(hit.is_some());
        assert_eq!(sys.absorbed, 1);
    }
}
