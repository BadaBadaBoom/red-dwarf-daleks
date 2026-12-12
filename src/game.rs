use macroquad::camera::Camera as _;
use macroquad::prelude::*;

use crate::assets::Assets;
use crate::audio::{Audio, Sfx};
use crate::campaign::{Crew, MissionKind};
use crate::dalek;
use crate::gfx::{self, Billboard, MeshBuilder, with_alpha};
use crate::humanoid;
use crate::models::{EnemyKind, Faction};
use crate::rng::Rng;
use crate::romulan;
use crate::settings::{Difficulty, FactionPresence, RunStats};
use crate::tribbles::{TribbleEvent, TribbleSystem};
use crate::upgrades::Upgrade;
use crate::world::{World, ray_sphere};

pub const MAX_WAVES: u32 = 5;
const EYE_HEIGHT: f32 = 1.62;
const PLAYER_RADIUS: f32 = 0.34;
const DEFEND_WAVE: u32 = 2;
const CHANNEL_INSTALL_RADIUS: f32 = 4.0;

/// Per-run combat modifiers earned through the between-wave upgrade draft.
#[derive(Clone, Copy)]
pub struct Loadout {
    pub damage: f32,
    pub fire_rate: f32,
    pub pierce: u32,
    pub explosive: f32,
    pub speed: f32,
    pub crit: f32,
    pub lifesteal: f32,
    pub resist: f32,
    pub ability_cd_mul: f32,
    pub drone_bonus: f32,
    pub picked: [u8; 13],
}

impl Default for Loadout {
    fn default() -> Self {
        Self {
            damage: 1.0,
            fire_rate: 1.0,
            pierce: 0,
            explosive: 0.0,
            speed: 1.0,
            crit: 0.0,
            lifesteal: 0.0,
            resist: 0.0,
            ability_cd_mul: 1.0,
            drone_bonus: 0.0,
            picked: [0; 13],
        }
    }
}

/// A hold-the-line objective: keep Daleks out of the capture radius while the
/// timer runs down. Progress stops while an enemy is inside the radius.
#[derive(Clone, Copy)]
pub struct Objective {
    pub center: Vec3,
    pub radius: f32,
    pub duration: f32,
    pub elapsed: f32,
    pub active: bool,
    pub contested: bool,
    pub require_player: bool,
    pub player_present: bool,
    pub verb: &'static str,
    pub label: &'static str,
    pub moving: bool,
    pub target: Vec3,
    pub speed: f32,
}

impl Objective {
    pub fn remaining(&self) -> f32 {
        (self.duration - self.elapsed).max(0.0)
    }

    pub fn progress(&self) -> f32 {
        (self.elapsed / self.duration).clamp(0.0, 1.0)
    }
}

#[derive(Clone, Copy, Default)]
pub struct InputState {
    pub forward: f32,
    pub strafe: f32,
    pub jump: bool,
    pub sprint: bool,
    pub fire: bool,
    pub ability: bool,
    pub look: Vec2,
    pub look_keys: Vec2,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    None,
    WaveCleared,
    PlayerDied,
    EscapeFailed,
    Victory,
}

pub struct Player {
    pub pos: Vec3,
    pub vx: f32,
    pub vz: f32,
    pub vy: f32,
    pub yaw: f32,
    pub pitch: f32,
    pub health: f32,
    pub max_health: f32,
    pub on_ground: bool,
    pub fire_cd: f32,
    pub recoil: f32,
    pub bob_phase: f32,
    pub bob_amp: f32,
    pub moving: bool,
    pub damage_flash: f32,
    pub hitmarker: f32,
    pub shots: u32,
    pub hits: u32,
    pub alive: bool,
    pub aim_spread: f32,
}

impl Player {
    pub fn eye_offset(&self) -> f32 {
        EYE_HEIGHT + (self.bob_phase * 2.0).sin() * 0.032 * self.bob_amp
    }

    pub fn eye(&self) -> Vec3 {
        self.pos + vec3(0.0, self.eye_offset(), 0.0)
    }

    pub fn forward(&self) -> Vec3 {
        let cp = self.pitch.cos();
        vec3(self.yaw.sin() * cp, self.pitch.sin(), -self.yaw.cos() * cp).normalize()
    }
}

pub struct Enemy {
    pub kind: EnemyKind,
    pub pos: Vec3,
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub fire_timer: f32,
    pub windup: f32,
    pub spawn_t: f32,
    pub phase: f32,
    pub hit_flash: f32,
    pub shield_flash: f32,
    pub scale: f32,
    pub strafe_dir: f32,
    /// Distance-driven stride phase for the rigged Romulan walk cycle.
    pub walk_phase: f32,
    /// Smoothed 0..1 movement amount (0 = standing).
    pub move_amt: f32,
    /// Smoothed 0..1 disruptor raise amount.
    pub aim_amt: f32,
    /// 0..1 recoil pulse after firing.
    pub recoil: f32,
    /// -1..1 sideways lean while strafing.
    pub lean: f32,
}

struct Bolt {
    pos: Vec3,
    vel: Vec3,
    damage: f32,
    color: Color,
    life: f32,
    gravity: f32,
    aoe: f32,
    trek: bool,
    trek_faction: Option<Faction>,
}

/// A short-lived tracer that sprays off a surface when a phaser beam misses.
struct Ricochet {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
    color: Color,
}

struct Decoy {
    pos: Vec3,
    life: f32,
}

struct RepairDrone {
    life: f32,
    tick: f32,
}

/// Per-level player weapon. Channel 01 uses the heavy Red Dwarf Bazookoid;
/// the other modes keep the Type-II phaser until their own weapon is defined.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum PlayerWeapon {
    Phaser,
    Bazookoid,
}

impl PlayerWeapon {
    /// The weapon table for the multiverse campaign. Channel 02 will replace
    /// this fallback with its own Starfleet weapon.
    pub fn for_channel(channel: u8) -> Self {
        match channel {
            1 => PlayerWeapon::Bazookoid,
            _ => PlayerWeapon::Phaser,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PlayerWeapon::Phaser => "PHASER II",
            PlayerWeapon::Bazookoid => "BAZOOKOID",
        }
    }

    fn ready_label(self) -> &'static str {
        match self {
            PlayerWeapon::Phaser => "BEAM READY",
            PlayerWeapon::Bazookoid => "HEAVY BOLT READY",
        }
    }

    fn interval(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 0.255,
            PlayerWeapon::Bazookoid => 0.38,
        }
    }

    fn body_damage(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 27.0,
            PlayerWeapon::Bazookoid => 44.0,
        }
    }

    fn head_damage(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 52.0,
            PlayerWeapon::Bazookoid => 70.0,
        }
    }

    fn splash_damage(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 0.0,
            PlayerWeapon::Bazookoid => 16.0,
        }
    }

    fn view_scale(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 0.82,
            PlayerWeapon::Bazookoid => 0.68,
        }
    }

    fn view_offset(self) -> Vec3 {
        match self {
            PlayerWeapon::Phaser => vec3(0.255, -0.235, 0.54),
            PlayerWeapon::Bazookoid => vec3(0.28, -0.27, 0.72),
        }
    }

    fn recoil_kick(self) -> f32 {
        match self {
            PlayerWeapon::Phaser => 0.035,
            PlayerWeapon::Bazookoid => 0.065,
        }
    }

    fn muzzle_offset(self) -> Vec3 {
        match self {
            PlayerWeapon::Phaser => vec3(0.0, 0.058, -0.352),
            PlayerWeapon::Bazookoid => vec3(0.0, 0.175, -0.66),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChannelStage {
    Fuses,
    Install,
    Boss,
    Exit,
    Done,
}

#[derive(Clone, Copy)]
pub struct Channel01 {
    pub stage: ChannelStage,
    /// Walkable spot in front of the Holly console. The console collider
    /// keeps the player about 1.1 m from its centre, so pointing at the
    /// plinth itself made the HUD say "1 m" while the player felt stuck.
    pub install: Vec3,
    pub exit: Vec3,
    pub fuses_collected: u8,
    pub hold: f32,
    pub install_started: bool,
    pub boss_spawned: bool,
    pub spawn_timer: f32,
}

struct Pickup {
    pos: Vec3,
    t: f32,
    salvage: bool,
    fuse: bool,
}

struct Particle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    max_life: f32,
    size: f32,
    color: Color,
    gravity: f32,
    drag: f32,
}

struct Beam {
    start: Vec3,
    end: Vec3,
    life: f32,
    max_life: f32,
    color: Color,
}

struct Toast {
    text: String,
    life: f32,
}

struct KindStats {
    hp: f32,
    speed: f32,
    fire_interval: f32,
    damage: f32,
    scale: f32,
    proj_speed: f32,
    score: u32,
    range: f32,
    burst: u32,
}

fn kind_stats(kind: EnemyKind) -> KindStats {
    match kind {
        EnemyKind::Drone => KindStats {
            hp: 62.0,
            speed: 2.0,
            fire_interval: 2.6,
            damage: 9.0,
            scale: 1.0,
            proj_speed: 15.0,
            score: 100,
            range: 7.0,
            burst: 1,
        },
        EnemyKind::Silver => KindStats {
            hp: 108.0,
            speed: 2.2,
            fire_interval: 2.3,
            damage: 11.0,
            scale: 1.03,
            proj_speed: 16.0,
            score: 200,
            range: 8.0,
            burst: 1,
        },
        EnemyKind::Special => KindStats {
            hp: 175.0,
            speed: 1.65,
            fire_interval: 3.0,
            damage: 20.0,
            scale: 1.17,
            proj_speed: 13.0,
            score: 350,
            range: 9.0,
            burst: 1,
        },
        EnemyKind::Supreme => KindStats {
            hp: 640.0,
            speed: 1.55,
            fire_interval: 1.9,
            damage: 13.0,
            scale: 1.45,
            proj_speed: 15.0,
            score: 1500,
            range: 10.0,
            burst: 3,
        },
        EnemyKind::Recon => KindStats {
            hp: 46.0,
            speed: 3.4,
            fire_interval: 2.2,
            damage: 7.0,
            scale: 0.86,
            proj_speed: 18.0,
            score: 150,
            range: 4.5,
            burst: 1,
        },
        EnemyKind::Heavy => KindStats {
            hp: 240.0,
            speed: 1.15,
            fire_interval: 4.2,
            damage: 22.0,
            scale: 1.28,
            proj_speed: 11.0,
            score: 450,
            range: 13.0,
            burst: 1,
        },
        EnemyKind::Sentinel => KindStats {
            hp: 220.0,
            speed: 1.45,
            fire_interval: 3.2,
            damage: 15.0,
            scale: 1.18,
            proj_speed: 14.0,
            score: 400,
            range: 9.0,
            burst: 1,
        },
        EnemyKind::Marksman => KindStats {
            hp: 85.0,
            speed: 1.9,
            fire_interval: 4.0,
            damage: 22.0,
            scale: 1.0,
            proj_speed: 26.0,
            score: 300,
            range: 15.0,
            burst: 1,
        },
        EnemyKind::Klingon => KindStats {
            hp: 190.0,
            speed: 2.6,
            fire_interval: 2.7,
            damage: 14.0,
            scale: 1.08,
            proj_speed: 18.0,
            score: 350,
            range: 8.0,
            burst: 1,
        },
        EnemyKind::RomulanScout => KindStats {
            hp: 95.0,
            speed: 2.35,
            fire_interval: 2.4,
            damage: 16.0,
            scale: 1.0,
            proj_speed: 24.0,
            score: 300,
            range: 12.0,
            burst: 1,
        },
        EnemyKind::RomulanCommander => KindStats {
            hp: 260.0,
            speed: 1.6,
            fire_interval: 2.0,
            damage: 18.0,
            scale: 1.15,
            proj_speed: 22.0,
            score: 600,
            range: 12.0,
            burst: 2,
        },
        EnemyKind::GornWarrior => KindStats {
            hp: 320.0,
            speed: 1.25,
            fire_interval: 3.5,
            damage: 18.0,
            scale: 1.25,
            proj_speed: 14.0,
            score: 450,
            range: 6.0,
            burst: 1,
        },
        EnemyKind::Polymorph => KindStats {
            hp: 110.0,
            speed: 2.8,
            fire_interval: 1.5,
            damage: 14.0,
            scale: 0.92,
            proj_speed: 14.0,
            score: 250,
            range: 1.6,
            burst: 1,
        },
        EnemyKind::Simulant => KindStats {
            hp: 260.0,
            speed: 1.6,
            fire_interval: 2.4,
            damage: 22.0,
            scale: 1.12,
            proj_speed: 14.0,
            score: 450,
            range: 9.0,
            burst: 3,
        },
        EnemyKind::Gelf => KindStats {
            hp: 95.0,
            speed: 2.7,
            fire_interval: 2.0,
            damage: 12.0,
            scale: 1.0,
            proj_speed: 16.0,
            score: 250,
            range: 1.8,
            burst: 1,
        },
        EnemyKind::WaxDroid => KindStats {
            hp: 160.0,
            speed: 1.35,
            fire_interval: 2.6,
            damage: 18.0,
            scale: 1.0,
            proj_speed: 12.0,
            score: 300,
            range: 1.6,
            burst: 1,
        },
        EnemyKind::Skutter => KindStats {
            hp: 35.0,
            speed: 3.2,
            fire_interval: 1.8,
            damage: 6.0,
            scale: 0.55,
            proj_speed: 20.0,
            score: 80,
            range: 1.5,
            burst: 1,
        },
        EnemyKind::Inquisitor => KindStats {
            hp: 900.0,
            speed: 1.4,
            fire_interval: 1.8,
            damage: 20.0,
            scale: 1.5,
            proj_speed: 16.0,
            score: 2500,
            range: 12.0,
            burst: 3,
        },
    }
}

pub struct Game {
    pub player: Player,
    pub weapon: PlayerWeapon,
    pub enemies: Vec<Enemy>,
    bolts: Vec<Bolt>,
    ricochets: Vec<Ricochet>,
    pickups: Vec<Pickup>,
    particles: Vec<Particle>,
    beams: Vec<Beam>,
    toasts: Vec<Toast>,
    pub wave: u32,
    pub wave_active: bool,
    spawn_queue: Vec<EnemyKind>,
    spawn_timer: f32,
    pub score: u32,
    pub kills: u32,
    pub faction_kills: u32,
    pub faction_shots: u32,
    trek_hostile: [bool; 3],
    faction_favor: [f32; 3],
    pub run_time: f32,
    pub shake: f32,
    shake_offset: Vec3,
    pub time: f32,
    pub rng: Rng,
    pub difficulty: Difficulty,
    pub wave_banner: f32,
    pub boss_alive: bool,
    pub aim_enemy: bool,
    pub aim_head: bool,
    heartbeat_timer: f32,
    ambient_timer: f32,
    pub showcase: bool,
    pub loadout: Loadout,
    pub draft: [Upgrade; 3],
    pub draft_active: bool,
    pub last_upgrade: Option<Upgrade>,
    pub objective: Option<Objective>,
    pub objective_anchor: Option<Vec3>,
    pub channel01: Option<Channel01>,
    pub secrets_found: u32,
    pub secrets_total: u32,
    channel_secret_flags: Vec<bool>,
    pub channel_spawn_revealed: bool,
    pub escort_path: Option<(Vec3, Vec3)>,
    pub arena_label: &'static str,
    channel_wave_label: &'static str,
    channel_subtitle: &'static str,
    pub boss_phase: u8,
    pub combo: f32,
    combo_timer: f32,
    shield_toast_cd: f32,
    intro_seen: [bool; 18],
    pub tribbles: TribbleSystem,
    tribble_wave: u32,
    pub mission: Option<MissionKind>,
    pub campaign_node: u8,
    pub campaign_total: u8,
    pub faction_presence: FactionPresence,
    pub engine_hazards: bool,
    vent_timer: f32,
    vent_warn: Option<(Vec3, f32)>,
    pub rescue_pos: Option<Vec3>,
    rescue_freed: bool,
    pub escape_exit: Vec3,
    escape_started: bool,
    escape_complete: bool,
    escape_failed: bool,
    escape_hold: f32,
    pub salvage_crates: Vec<Vec3>,
    pub salvage_collected: u32,
    pub salvage_needed: u32,
    salvage_active: bool,
    salvage_timer: f32,
    pub stealth: bool,
    pub stealth_detection: f32,
    stealth_safe: bool,
    pub crew: Crew,
    pub ability_cd: f32,
    decoy: Option<Decoy>,
    drone: Option<RepairDrone>,
    holly_event_done: bool,
    low_health_barked: bool,
}

impl Game {
    pub fn new(spawn: Vec3, difficulty: Difficulty, seed: u64) -> Self {
        Self {
            weapon: PlayerWeapon::Phaser,
            player: Player {
                pos: vec3(spawn.x, 0.0, spawn.z),
                vx: 0.0,
                vz: 0.0,
                vy: 0.0,
                yaw: 0.0,
                pitch: 0.0,
                health: 100.0,
                max_health: 100.0,
                on_ground: true,
                fire_cd: 0.5,
                recoil: 0.0,
                bob_phase: 0.0,
                bob_amp: 0.0,
                moving: false,
                damage_flash: 0.0,
                hitmarker: 0.0,
                shots: 0,
                hits: 0,
                alive: true,
                aim_spread: 0.0,
            },
            enemies: Vec::new(),
            bolts: Vec::new(),
            ricochets: Vec::new(),
            pickups: Vec::new(),
            particles: Vec::new(),
            beams: Vec::new(),
            toasts: Vec::new(),
            wave: 0,
            wave_active: false,
            spawn_queue: Vec::new(),
            spawn_timer: 0.0,
            score: 0,
            kills: 0,
            faction_kills: 0,
            faction_shots: 0,
            trek_hostile: [false; 3],
            faction_favor: [0.0; 3],
            run_time: 0.0,
            shake: 0.0,
            shake_offset: Vec3::ZERO,
            time: 0.0,
            rng: Rng::new(seed),
            difficulty,
            wave_banner: 0.0,
            boss_alive: false,
            aim_enemy: false,
            aim_head: false,
            heartbeat_timer: 0.0,
            ambient_timer: 0.0,
            showcase: false,
            loadout: Loadout::default(),
            draft: [
                Upgrade::Overcharge,
                Upgrade::RapidCycle,
                Upgrade::ArmorPlating,
            ],
            draft_active: false,
            last_upgrade: None,
            objective: None,
            objective_anchor: None,
            channel01: None,
            secrets_found: 0,
            secrets_total: 0,
            channel_secret_flags: Vec::new(),
            channel_spawn_revealed: false,
            escort_path: None,
            arena_label: "DECK 3 // CARGO BAY",
            channel_wave_label: "CHANNEL 01 // DIESEL DECKS",
            channel_subtitle: "THE DIESEL DECKS // RED DWARF",
            boss_phase: 0,
            combo: 1.0,
            combo_timer: 0.0,
            shield_toast_cd: 0.0,
            intro_seen: [false; 18],
            tribbles: TribbleSystem::new(),
            tribble_wave: 0,
            mission: None,
            campaign_node: 0,
            campaign_total: 0,
            faction_presence: FactionPresence::Cameo,
            engine_hazards: false,
            vent_timer: 6.0,
            vent_warn: None,
            rescue_pos: None,
            rescue_freed: false,
            escape_exit: Vec3::ZERO,
            escape_started: false,
            escape_complete: false,
            escape_failed: false,
            escape_hold: 0.0,
            salvage_crates: Vec::new(),
            salvage_collected: 0,
            salvage_needed: 0,
            salvage_active: false,
            salvage_timer: 0.0,
            stealth: false,
            stealth_detection: 0.0,
            stealth_safe: false,
            crew: Crew::Lister,
            ability_cd: 0.0,
            decoy: None,
            drone: None,
            holly_event_done: false,
            low_health_barked: false,
        }
    }

    pub fn set_objective_anchor(&mut self, anchor: Option<Vec3>) {
        self.objective_anchor = anchor;
    }

    /// Start the Channel 01 Red Dwarf level.
    pub fn start_channel01(&mut self, world: &World, audio: &Audio) {
        let Some(layout) = world.channel.as_ref() else {
            return;
        };
        self.channel01 = Some(Channel01 {
            stage: ChannelStage::Fuses,
            install: layout.console + vec3(0.0, 0.0, 1.8),
            exit: layout.exit,
            fuses_collected: 0,
            hold: 0.0,
            install_started: false,
            boss_spawned: false,
            spawn_timer: 12.0,
        });
        self.secrets_total = world.secrets.len() as u32;
        self.secrets_found = 0;
        self.channel_secret_flags = vec![false; world.secrets.len()];
        self.channel_spawn_revealed = false;
        self.wave = 1;
        self.wave_active = true;
        self.spawn_queue.clear();
        self.enemies.clear();
        self.pickups.clear();
        self.bolts.clear();
        self.ricochets.clear();
        self.beams.clear();
        self.particles.clear();
        self.toasts.clear();
        self.objective = None;
        self.objective_anchor = None;
        self.escort_path = None;
        self.mission = None;
        self.salvage_active = false;
        self.salvage_crates.clear();
        self.salvage_collected = 0;
        self.salvage_needed = 0;
        self.salvage_timer = 0.0;
        self.stealth = false;
        self.stealth_detection = 0.0;
        self.stealth_safe = false;
        self.escape_started = false;
        self.escape_complete = false;
        self.escape_failed = false;
        self.escape_hold = 0.0;
        self.escape_exit = Vec3::ZERO;
        self.engine_hazards = false;
        self.vent_timer = 6.0;
        self.vent_warn = None;
        self.decoy = None;
        self.drone = None;
        self.tribbles.reset();
        self.tribble_wave = 0;
        self.rescue_pos = None;
        self.rescue_freed = false;
        self.holly_event_done = false;
        self.showcase = false;
        self.boss_alive = false;
        self.boss_phase = 0;
        self.combo = 1.0;
        self.combo_timer = 0.0;
        self.shield_toast_cd = 0.0;
        self.score = 0;
        self.kills = 0;
        self.faction_kills = 0;
        self.faction_shots = 0;
        self.run_time = 0.0;
        self.loadout = Loadout::default();
        self.draft_active = false;
        self.last_upgrade = None;
        self.crew = Crew::Lister;
        self.ability_cd = 0.0;
        self.heartbeat_timer = 0.0;
        self.ambient_timer = 0.0;
        self.low_health_barked = false;
        self.campaign_node = 0;
        self.campaign_total = 0;
        self.faction_presence = FactionPresence::Off;
        self.player.pos = world.player_spawn;
        self.player.yaw = 0.0;
        self.player.pitch = 0.0;
        self.player.health = self.player.max_health;
        self.player.alive = true;
        self.player.fire_cd = 0.0;
        self.player.recoil = 0.0;
        self.player.bob_phase = 0.0;
        self.player.bob_amp = 0.0;
        self.player.damage_flash = 0.0;
        self.player.hitmarker = 0.0;
        self.player.shots = 0;
        self.player.hits = 0;
        self.player.aim_spread = 0.0;
        self.player.vx = 0.0;
        self.player.vz = 0.0;
        self.player.vy = 0.0;
        self.player.on_ground = true;
        self.weapon = PlayerWeapon::for_channel(1);
        for (i, fuse) in layout.fuses.into_iter().enumerate() {
            self.pickups.push(Pickup {
                pos: fuse,
                t: i as f32 * 0.7,
                salvage: false,
                fuse: true,
            });
        }
        // Arrival is deliberately quiet: one Rogue Skutter clatters out of a
        // cargo vent, and the room gets a few seconds to breathe.
        self.channel_spawn(EnemyKind::Skutter, world, audio);
        self.wave_banner = 3.6;
        self.channel_wave_label = world.deck_style.wave_label();
        self.channel_subtitle = world.deck_style.subtitle();
        self.push_toast(world.deck_style.toast());
        self.push_toast("RECOVER THREE DECODER FUSES");
        audio.play(Sfx::Klaxon);
    }

    fn channel_spawn(&mut self, kind: EnemyKind, world: &World, audio: &Audio) {
        if world.enemy_spawn_markers.is_empty() {
            return;
        }
        // Prefer markers in the player's current district, but never inside
        // their lap: 6-22 m is the authored "next room / around the corner"
        // window. Falling back to the nearest marker prevents a spawn in a
        // sealed far room.
        let mut nearby: Vec<(f32, Vec3)> = world
            .enemy_spawn_markers
            .iter()
            .filter_map(|p| {
                let d = *p - self.player.pos;
                let dist = (d.x * d.x + d.z * d.z).sqrt();
                (6.0..=22.0).contains(&dist).then_some((dist, *p))
            })
            .collect();
        if nearby.is_empty() {
            nearby = world
                .enemy_spawn_markers
                .iter()
                .map(|p| ((*p - self.player.pos).length(), *p))
                .collect();
            nearby.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            nearby.truncate(4);
        } else {
            nearby.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            nearby.truncate(8);
        }
        let mut pos = nearby[self.rng.usize(nearby.len())].1;
        pos.y = 0.0;
        world.collide(&mut pos, 0.5);
        self.spawn_enemy_at(kind, pos, audio);
    }

    pub fn channel_target(&self) -> Option<(Vec3, &'static str, bool)> {
        let ch = self.channel01?;
        match ch.stage {
            ChannelStage::Fuses => self
                .pickups
                .iter()
                .filter(|p| p.fuse)
                .min_by(|a, b| {
                    let da = a.pos - self.player.pos;
                    let db = b.pos - self.player.pos;
                    (da.x * da.x + da.z * da.z)
                        .partial_cmp(&(db.x * db.x + db.z * db.z))
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|p| (p.pos, "DECODER FUSE", false)),
            ChannelStage::Install => Some((ch.install, "HOLLY", false)),
            ChannelStage::Boss => self
                .enemies
                .iter()
                .find(|e| e.kind == EnemyKind::Inquisitor)
                .map(|e| (e.pos + vec3(0.0, 1.3, 0.0), "THE INQUISITOR", true))
                .or(Some((ch.exit, "REALITY DOOR", true))),
            ChannelStage::Exit => Some((ch.exit, "REALITY DOOR", true)),
            ChannelStage::Done => None,
        }
    }

    fn update_channel01(&mut self, dt: f32, world: &World, audio: &Audio) -> Option<Outcome> {
        let Some(mut ch) = self.channel01 else {
            return None;
        };
        if ch.stage == ChannelStage::Fuses && ch.fuses_collected >= 3 {
            ch.stage = ChannelStage::Install;
            ch.spawn_timer = 0.0;
            self.push_toast("DECODER FUSES COMPLETE // RETURN TO HOLLY");
            // A fair breather for the holdout: two hull caches on the drive
            // floor, one on each flank of the install ring.
            for x in [-4.6f32, 4.6] {
                self.pickups.push(Pickup {
                    pos: vec3(x, 0.0, -3.6),
                    t: 0.0,
                    salvage: false,
                    fuse: false,
                });
            }
            audio.play(Sfx::Pickup);
        }

        if ch.stage == ChannelStage::Install {
            let d = ch.install - self.player.pos;
            let dist = (d.x * d.x + d.z * d.z).sqrt();
            if dist < CHANNEL_INSTALL_RADIUS {
                if !ch.install_started {
                    ch.install_started = true;
                    self.push_toast("HOLLY // INSTALLING DECODER");
                    audio.play(Sfx::Pickup);
                }
                ch.hold = install_hold_progress(ch.hold, dist, dt);
                if ch.hold >= 20.0 {
                    ch.stage = ChannelStage::Boss;
                    ch.spawn_timer = 0.0;
                    self.push_toast("THE INQUISITOR HAS ARRIVED");
                    audio.play(Sfx::DalekVoice);
                }
            } else {
                ch.hold = install_hold_progress(ch.hold, dist, dt);
            }
        }

        if ch.stage == ChannelStage::Boss {
            if !ch.boss_spawned {
                let mut pos = world
                    .channel
                    .as_ref()
                    .map_or(ch.exit + vec3(0.0, 0.0, 3.0), |l| l.boss_spawn);
                world.collide(&mut pos, 0.8);
                self.spawn_enemy_at(EnemyKind::Inquisitor, pos, audio);
                self.channel_spawn(EnemyKind::Simulant, world, audio);
                ch.boss_spawned = true;
                self.boss_alive = true;
                self.boss_phase = 0;
                self.engine_hazards = true;
                self.vent_timer = 4.0;
                // Last chance before the Inquisitor: two hull caches on the
                // reactor floor, deliberately off the direct lift lane.
                for p in [
                    vec3(0.0, 0.0, -13.8),
                    vec3(-3.4, 0.0, -15.2),
                    vec3(3.4, 0.0, -15.2),
                ] {
                    self.pickups.push(Pickup {
                        pos: p,
                        t: 0.0,
                        salvage: false,
                        fuse: false,
                    });
                }
                self.push_toast("HOLLY: HE'S IN THE ENGINE ROOM. GOOD LUCK.");
            } else {
                let frac = self
                    .enemies
                    .iter()
                    .find(|e| e.kind == EnemyKind::Inquisitor)
                    .map(|e| e.hp / e.max_hp);
                if let Some(frac) = frac {
                    let target_phase = if frac <= 0.33 {
                        2
                    } else if frac <= 0.66 {
                        1
                    } else {
                        0
                    };
                    while self.boss_phase < target_phase {
                        self.boss_phase += 1;
                        self.engine_hazards = true;
                        self.vent_timer = 1.2;
                        let add = if self.boss_phase == 1 {
                            EnemyKind::Skutter
                        } else {
                            EnemyKind::Simulant
                        };
                        for _ in 0..self.boss_phase as usize {
                            self.channel_spawn(add, world, audio);
                        }
                        self.push_toast(if self.boss_phase == 1 {
                            "INQUISITOR // THE CATWALKS ARE MINE"
                        } else {
                            "INQUISITOR // CORE OVERLOAD"
                        });
                        self.shake = (self.shake + 0.22).min(0.5);
                        audio.play(Sfx::DalekVoice);
                    }
                } else {
                    ch.stage = ChannelStage::Exit;
                    self.boss_alive = false;
                    self.boss_phase = 0;
                    self.engine_hazards = true;
                    self.push_toast("THE INQUISITOR FALLS // REALITY DOOR UNLOCKED");
                    audio.play(Sfx::Victory);
                }
            }
        }

        if ch.stage == ChannelStage::Exit {
            let d = ch.exit - self.player.pos;
            if (d.x * d.x + d.z * d.z).sqrt() < 3.2 {
                ch.stage = ChannelStage::Done;
                self.channel01 = Some(ch);
                self.push_toast("REALITY DOOR SECURED // CHANNEL 02 SIGNAL ACQUIRED");
                return Some(Outcome::Victory);
            }
        }

        // Keep pressure on during the fuse and install stages. Exploration
        // holds two active enemies, the install holdout three.
        if matches!(ch.stage, ChannelStage::Fuses | ChannelStage::Install) {
            let cap = if ch.stage == ChannelStage::Fuses {
                2
            } else {
                3
            };
            ch.spawn_timer -= dt;
            if ch.spawn_timer <= 0.0 && self.enemies.len() < cap {
                let kinds: &[EnemyKind] = if ch.stage == ChannelStage::Fuses {
                    &[EnemyKind::Skutter, EnemyKind::Polymorph, EnemyKind::Gelf]
                } else {
                    &[EnemyKind::Simulant, EnemyKind::WaxDroid, EnemyKind::Skutter]
                };
                let kind = kinds[self.rng.usize(kinds.len())];
                self.channel_spawn(kind, world, audio);
                ch.spawn_timer = if ch.stage == ChannelStage::Fuses {
                    7.5
                } else {
                    4.5
                };
            }
        }

        // Secrets are proximity rewards with a vertical gate so a catwalk
        // cache cannot be picked up through the floor.
        if matches!(
            ch.stage,
            ChannelStage::Fuses | ChannelStage::Install | ChannelStage::Boss
        ) {
            let mut found: Option<usize> = None;
            for (i, secret) in world.secrets.iter().enumerate() {
                if self.channel_secret_flags.get(i).copied().unwrap_or(true) {
                    continue;
                }
                let d = secret.pos - self.player.pos;
                if (d.x * d.x + d.z * d.z).sqrt() <= secret.radius && d.y.abs() <= 1.9 {
                    found = Some(i);
                    break;
                }
            }
            if let Some(i) = found {
                if let Some(flag) = self.channel_secret_flags.get_mut(i) {
                    *flag = true;
                }
                let secret = world.secrets[i];
                self.secrets_found += 1;
                match secret.reward {
                    crate::world::SecretReward::Health => {
                        self.player.health =
                            (self.player.health + 25.0).min(self.player.max_health);
                        self.push_toast(format!("SECRET // {} // +25 HULL", secret.name));
                    }
                    crate::world::SecretReward::Score => {
                        self.score += 500;
                        self.push_toast(format!("SECRET // {} // +500", secret.name));
                    }
                    crate::world::SecretReward::WeaponMod => {
                        let up = if self.loadout.damage > 1.4 {
                            Upgrade::RapidCycle
                        } else {
                            Upgrade::Overcharge
                        };
                        self.apply_upgrade_silent(up);
                        self.last_upgrade = Some(up);
                        self.push_toast(format!("SECRET // {} // {}", secret.name, up.name()));
                    }
                    crate::world::SecretReward::Lore => {
                        self.score += 150;
                        self.push_toast(format!("LORE // {}", secret.name));
                    }
                }
                audio.play(Sfx::Pickup);
                self.spawn_burst(
                    secret.pos + Vec3::Y * 0.3,
                    Color::new(0.95, 0.75, 0.28, 1.0),
                    16,
                    2.2,
                    0.06,
                    0.4,
                );
                if self.secrets_found == self.secrets_total {
                    self.push_toast("HOLLY: YOU FOUND EVERYTHING. SHOW-OFF.");
                    self.score += 1000;
                }
            }
        }

        self.channel01 = Some(ch);
        None
    }

    pub fn set_escort_path(&mut self, start: Vec3, target: Vec3) {
        self.escort_path = Some((start, target));
    }

    pub fn set_arena_label(&mut self, label: &'static str) {
        self.arena_label = label;
    }

    pub fn set_campaign_progress(&mut self, node: u8, total: u8) {
        self.campaign_node = node;
        self.campaign_total = total;
    }

    pub fn set_faction_presence(&mut self, presence: FactionPresence) {
        self.faction_presence = presence;
    }

    pub fn set_engine_hazards(&mut self, enabled: bool) {
        self.engine_hazards = enabled;
        self.vent_timer = 6.0;
        self.vent_warn = None;
    }

    pub fn set_rescue_pos(&mut self, pos: Option<Vec3>) {
        self.rescue_pos = pos;
        self.rescue_freed = false;
    }

    pub fn set_escape_exit(&mut self, pos: Vec3) {
        self.escape_exit = pos;
    }

    fn start_salvage_phase(&mut self, world: Option<&World>) {
        self.mission = Some(MissionKind::Salvage);
        let candidates = [
            vec3(-12.5, 0.0, 7.5),
            vec3(12.5, 0.0, 7.5),
            vec3(0.0, 0.0, 9.0),
            vec3(-12.5, 0.0, -8.0),
            vec3(12.5, 0.0, -8.0),
            vec3(0.0, 0.0, -9.0),
            vec3(-6.0, 0.0, 0.0),
            vec3(6.0, 0.0, 0.0),
            vec3(0.0, 0.0, 5.0),
            vec3(0.0, 0.0, -5.0),
        ];
        let mut chosen: Vec<Vec3> = Vec::new();
        for p in candidates {
            if let Some(w) = world {
                if w.point_blocked(p, 1.6) {
                    continue;
                }
            }
            if chosen.iter().any(|q| (*q - p).length() < 6.0) {
                continue;
            }
            chosen.push(p);
            if chosen.len() == 3 {
                break;
            }
        }
        while chosen.len() < 3 {
            chosen.push(vec3(
                -2.8 + chosen.len() as f32 * 2.8,
                0.0,
                1.8 - chosen.len() as f32 * 1.8,
            ));
        }
        self.salvage_crates = chosen;
        self.salvage_collected = 0;
        self.salvage_needed = self.salvage_crates.len() as u32;
        self.salvage_active = true;
        self.salvage_timer = 60.0;
        self.objective = None;
        self.spawn_queue = vec![
            EnemyKind::Drone,
            EnemyKind::Drone,
            EnemyKind::Recon,
            EnemyKind::Silver,
        ];
        self.apply_faction_presence();
        self.spawn_timer = 0.4;
        self.wave_active = true;
        self.push_toast("CARGO SECURED // SALVAGE SPILL");
        self.push_toast("COLLECT THE SALVAGE CRATES");
    }

    pub fn start_stealth(&mut self, audio: &Audio) {
        self.clear_effects();
        self.stealth = true;
        self.stealth_detection = 0.0;
        self.stealth_safe = std::env::var("RD_STEALTH_SAFE").is_ok();
        if std::env::var("RD_STEALTH_ALARM").is_ok() {
            self.stealth_detection = 1000.0;
        }
        self.mission = Some(MissionKind::Stealth);
        self.wave = 1;
        self.wave_active = true;
        self.spawn_queue.clear();
        self.spawn_timer = 0.0;
        self.spawn_enemy_at(EnemyKind::Sentinel, vec3(4.5, 0.0, 0.0), audio);
        if let Some(e) = self.enemies.last_mut() {
            e.spawn_t = 3.0;
            e.yaw = std::f32::consts::FRAC_PI_2;
            e.fire_timer = 999.0;
        }
        let center = vec3(0.0, 1.0, 3.0);
        self.objective = Some(Objective {
            center,
            radius: 3.2,
            duration: 8.0,
            elapsed: 0.0,
            active: true,
            contested: false,
            require_player: true,
            player_present: false,
            verb: "SLICE",
            label: "DATA CORE",
            moving: false,
            target: center,
            speed: 0.0,
        });
        self.push_toast("STEALTH // SLICE THE DATA CORE");
        self.push_toast("HOLD FIRE // STAY OUT OF THE SEARCHLIGHT");
    }

    pub fn salvage_target(&self) -> Option<Vec3> {
        if !self.salvage_active {
            return None;
        }
        let mut best = f32::INFINITY;
        let mut target = None;
        for pos in &self.salvage_crates {
            let d = *pos - self.player.pos;
            let d2 = d.x * d.x + d.z * d.z;
            if d2 < best {
                best = d2;
                target = Some(*pos);
            }
        }
        target
    }

    pub fn hostile_factions(&self) -> [bool; 3] {
        self.trek_hostile
    }

    pub fn set_hostile_factions(&mut self, hostile: [bool; 3]) {
        self.trek_hostile = hostile;
    }

    pub fn favor_factions(&self) -> [f32; 3] {
        self.faction_favor
    }

    pub fn set_favor_factions(&mut self, favor: [f32; 3]) {
        self.faction_favor = favor;
    }

    fn faction_slot(faction: Faction) -> Option<usize> {
        match faction {
            Faction::Klingon => Some(0),
            Faction::Romulan => Some(1),
            Faction::Gorn => Some(2),
            Faction::Dalek | Faction::RedDwarf => None,
        }
    }

    fn add_favor(&mut self, faction: Faction, amount: f32) {
        let Some(slot) = Self::faction_slot(faction) else {
            return;
        };
        if self.trek_hostile[slot] {
            return;
        }
        let before = self.faction_favor[slot];
        self.faction_favor[slot] = (before + amount).min(10.0);
        if before < 5.0 && self.faction_favor[slot] >= 5.0 {
            self.push_toast(format!("{} PATROL // TRUCE", faction.name()));
        }
    }

    fn faction_truce(&self, faction: Faction) -> bool {
        let Some(slot) = Self::faction_slot(faction) else {
            return false;
        };
        !self.trek_hostile[slot] && self.faction_favor[slot] >= 5.0
    }

    fn faction_hostile(&self, faction: Faction) -> bool {
        match faction {
            Faction::Klingon => self.trek_hostile[0],
            Faction::Romulan => self.trek_hostile[1],
            Faction::Gorn => self.trek_hostile[2],
            Faction::Dalek | Faction::RedDwarf => false,
        }
    }

    fn provoke_faction(&mut self, faction: Faction) {
        let slot = match faction {
            Faction::Klingon => 0,
            Faction::Romulan => 1,
            Faction::Gorn => 2,
            Faction::Dalek | Faction::RedDwarf => return,
        };
        if !self.trek_hostile[slot] {
            self.trek_hostile[slot] = true;
            self.faction_favor[slot] = 0.0;
            self.push_toast(format!("{} PATROL // HOSTILE", faction.name()));
        }
    }

    fn apply_faction_presence(&mut self) {
        self.spawn_queue
            .retain(|k| self.faction_presence.allows_trek() || !k.faction().is_trek());
        if self.faction_presence.full() && self.wave >= 3 {
            self.spawn_queue.push(EnemyKind::Klingon);
            self.spawn_queue.push(EnemyKind::RomulanScout);
            self.spawn_queue.push(EnemyKind::GornWarrior);
        }
    }

    pub fn fire_interval(&self) -> f32 {
        (self.weapon.interval() / self.loadout.fire_rate).max(0.07)
    }

    pub fn module_count(&self) -> u32 {
        self.loadout.picked.iter().map(|c| *c as u32).sum()
    }

    pub fn module_summary(&self) -> String {
        let mut parts = Vec::new();
        for up in Upgrade::ALL {
            let n = self.loadout.picked[up.index()];
            if n > 0 {
                if n > 1 {
                    parts.push(format!("{} x{}", up.name(), n));
                } else {
                    parts.push(up.name().to_string());
                }
            }
        }
        parts.join("  //  ")
    }

    pub fn roll_draft(&mut self) {
        let mut pool: Vec<Upgrade> = Upgrade::ALL
            .into_iter()
            .filter(|up| up.class().map_or(true, |c| c == self.crew))
            .collect();
        self.rng.shuffle(&mut pool);
        if pool.len() >= 3 {
            self.draft = [pool[0], pool[1], pool[2]];
        }
        self.draft_active = true;
    }

    pub fn choose_draft(&mut self, idx: usize, audio: &Audio) -> bool {
        if !self.draft_active || idx >= self.draft.len() {
            return false;
        }
        let up = self.draft[idx];
        self.apply_upgrade(up, audio);
        self.draft_active = false;
        true
    }

    pub fn apply_upgrade(&mut self, up: Upgrade, audio: &Audio) {
        self.apply_upgrade_silent(up);
        self.last_upgrade = Some(up);
        self.push_toast(format!("{} INSTALLED", up.name()));
        audio.play(Sfx::Pickup);
    }

    /// Apply the mechanical effect without toast/sound, used when rebuilding a
    /// carried loadout at the start of a campaign node.
    pub fn apply_upgrade_silent(&mut self, up: Upgrade) {
        match up {
            Upgrade::Overcharge => self.loadout.damage += 0.25,
            Upgrade::RapidCycle => self.loadout.fire_rate += 0.18,
            Upgrade::Piercing => self.loadout.pierce += 1,
            Upgrade::FragRounds => self.loadout.explosive += 14.0,
            Upgrade::ServoBoost => self.loadout.speed = (self.loadout.speed + 0.12).min(1.72),
            Upgrade::ArmorPlating => {
                self.player.max_health += 25.0;
                self.player.health = (self.player.health + 25.0).min(self.player.max_health);
            }
            Upgrade::AblativeMesh => self.loadout.resist = (self.loadout.resist + 0.15).min(0.65),
            Upgrade::Targeting => self.loadout.crit = (self.loadout.crit + 0.10).min(0.60),
            Upgrade::Nanorepair => self.loadout.lifesteal += 4.0,
            Upgrade::LagerLuck => {
                self.loadout.crit = (self.loadout.crit + 0.10).min(0.60);
                self.loadout.damage += 0.05;
            }
            Upgrade::HoloMatrix => {
                self.loadout.ability_cd_mul = (self.loadout.ability_cd_mul * 0.75).max(0.35);
            }
            Upgrade::NineLives => {
                self.loadout.ability_cd_mul = (self.loadout.ability_cd_mul * 0.65).max(0.35);
                self.loadout.speed = (self.loadout.speed + 0.05).min(1.72);
            }
            Upgrade::NaniteSuite => self.loadout.drone_bonus += 1.5,
        }
        self.loadout.picked[up.index()] += 1;
    }

    pub fn restore_picks(&mut self, picks: &[u8; 13]) {
        for up in Upgrade::ALL {
            for _ in 0..picks[up.index()] {
                self.apply_upgrade_silent(up);
            }
        }
        self.last_upgrade = None;
    }

    pub fn set_crew(&mut self, crew: Crew) {
        self.crew = crew;
        self.loadout.fire_rate += crew.fire_rate_bonus();
        self.loadout.resist = (self.loadout.resist + crew.resist_bonus()).min(0.65);
        self.loadout.speed = (self.loadout.speed + crew.speed_bonus()).min(1.72);
    }

    fn try_ability(&mut self, world: &World, audio: &Audio) {
        if self.ability_cd > 0.0 || !self.player.alive {
            return;
        }
        match self.crew {
            Crew::Lister => {}
            Crew::Rimmer => {
                if self.decoy.is_some() {
                    return;
                }
                let f = self.player.forward();
                let flat = vec3(f.x, 0.0, f.z).normalize_or_zero();
                let right = vec3(-flat.z, 0.0, flat.x);
                let mut pos = self.player.pos + right * 1.4;
                for offset in [right * 1.4, flat * 2.0, -right * 1.4, -flat * 1.6] {
                    let candidate = self.player.pos + offset;
                    if !world.point_blocked(candidate, 0.35) {
                        pos = candidate;
                        break;
                    }
                }
                self.decoy = Some(Decoy { pos, life: 6.0 });
                self.ability_cd = 16.0 * self.loadout.ability_cd_mul;
                self.push_toast("RIMMER: HOLOGRAM DECOY // COWARDLY, BUT BRILLIANT");
                audio.play_scaled(Sfx::Spawn, 0.7);
            }
            Crew::Cat => {
                self.cat_claw(audio);
                self.ability_cd = 6.0 * self.loadout.ability_cd_mul;
            }
            Crew::Kryten => {
                if self.drone.is_some() {
                    return;
                }
                self.drone = Some(RepairDrone {
                    life: 6.0,
                    tick: 0.0,
                });
                self.ability_cd = 20.0 * self.loadout.ability_cd_mul;
                self.push_toast("KRYTEN: REPAIR DRONE DEPLOYED, SIR");
                audio.play_scaled(Sfx::Spawn, 0.8);
            }
        }
    }

    fn cat_claw(&mut self, audio: &Audio) {
        let f = self.player.forward();
        let flat = vec3(f.x, 0.0, f.z).normalize_or_zero();
        let mut killed = Vec::new();
        for i in 0..self.enemies.len() {
            let d = self.enemies[i].pos - self.player.pos;
            let dist = (d.x * d.x + d.z * d.z).sqrt();
            if dist > 3.4 || dist < 0.01 {
                continue;
            }
            let dir = vec3(d.x, 0.0, d.z).normalize_or_zero();
            if dir.dot(flat) < 0.05 {
                continue;
            }
            let claw_faction = self.enemies[i].kind.faction();
            self.enemies[i].hp -= 55.0;
            self.enemies[i].hit_flash = 0.18;
            if claw_faction.is_trek() {
                self.provoke_faction(claw_faction);
            }
            self.spawn_burst(
                self.enemies[i].pos + Vec3::Y * 0.9,
                Color::new(0.7, 1.0, 0.7, 1.0),
                10,
                2.4,
                0.05,
                3.0,
            );
            if self.enemies[i].hp <= 0.0 {
                killed.push(i);
            }
        }
        for i in killed.into_iter().rev() {
            self.kill_enemy(i, audio);
        }
        self.shake = (self.shake + 0.06).min(0.3);
        self.push_toast("CAT: SIX NIPPLES, ZERO MERCY");
        audio.play_scaled(Sfx::Hit, 0.85);
    }

    pub fn stats(&self) -> RunStats {
        RunStats {
            score: self.score,
            wave: self.wave,
            kills: self.kills,
            shots: self.player.shots,
            hits: self.player.hits,
            seconds: self.run_time,
        }
    }

    pub fn start_wave(&mut self, wave: u32, audio: &Audio) {
        self.wave = wave;
        self.wave_active = true;
        self.spawn_queue = composition(wave);
        self.apply_faction_presence();
        self.rng.shuffle(&mut self.spawn_queue);
        if wave == MAX_WAVES {
            // the Supreme Dalek makes its entrance last
            if let Some(pos) = self
                .spawn_queue
                .iter()
                .position(|k| *k == EnemyKind::Supreme)
            {
                let k = self.spawn_queue.remove(pos);
                self.spawn_queue.push(k);
            }
        }
        self.spawn_timer = 0.6;
        self.wave_banner = 3.6;
        self.boss_alive = false;
        self.boss_phase = 0;
        self.objective = if wave == DEFEND_WAVE {
            self.objective_anchor.map(|center| Objective {
                center,
                radius: 5.0,
                duration: 32.0,
                elapsed: 0.0,
                active: true,
                contested: false,
                require_player: false,
                player_present: true,
                verb: "DEFEND",
                label: "NAVIGATION CONSOLE",
                moving: false,
                target: center,
                speed: 0.0,
            })
        } else {
            None
        };
        if self.objective.is_some() {
            self.push_toast("DEFEND THE NAVIGATION CONSOLE");
        } else {
            self.push_toast(format!("WAVE {} // DALEK INCURSION", wave));
        }
        audio.play(Sfx::Klaxon);
    }

    pub fn start_campaign_mission(&mut self, wave: u32, mission: MissionKind, audio: &Audio) {
        self.start_wave(wave, audio);
        self.mission = Some(mission);
        self.holly_event_done = false;
        match mission {
            MissionKind::Repair => {
                self.spawn_queue = vec![
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Recon,
                    EnemyKind::Silver,
                    EnemyKind::Klingon,
                ];
                self.apply_faction_presence();
                if let Some(o) = self.objective.as_mut() {
                    o.duration = 18.0;
                    o.elapsed = 0.0;
                    o.require_player = true;
                    o.player_present = false;
                    o.verb = "REPAIR";
                    o.label = "SHIP SYSTEMS";
                } else if let Some(center) = self.objective_anchor {
                    self.objective = Some(Objective {
                        center,
                        radius: 4.0,
                        duration: 18.0,
                        elapsed: 0.0,
                        active: true,
                        contested: false,
                        require_player: true,
                        player_present: false,
                        verb: "REPAIR",
                        label: "SHIP SYSTEMS",
                        moving: false,
                        target: center,
                        speed: 0.0,
                    });
                }
                self.push_toast("REPAIR THE SHIP SYSTEMS");
            }
            MissionKind::Defend => {
                if let Some(o) = self.objective.as_mut() {
                    o.duration = 24.0;
                    o.elapsed = 0.0;
                    o.require_player = false;
                    o.player_present = true;
                    o.verb = "DEFEND";
                    o.label = "NAVIGATION CONSOLE";
                }
            }
            MissionKind::Rescue => {
                let center = self
                    .rescue_pos
                    .or(self.objective_anchor)
                    .unwrap_or(self.player.pos + vec3(0.0, 1.0, -4.0));
                self.spawn_queue = vec![
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Recon,
                    EnemyKind::Silver,
                    EnemyKind::Klingon,
                ];
                self.apply_faction_presence();
                self.objective = Some(Objective {
                    center,
                    radius: 3.2,
                    duration: 14.0,
                    elapsed: 0.0,
                    active: true,
                    contested: false,
                    require_player: true,
                    player_present: false,
                    verb: "RESCUE",
                    label: "TRAPPED CANARY",
                    moving: false,
                    target: center,
                    speed: 0.0,
                });
                self.rescue_freed = false;
                self.push_toast("CUT THE CANARY FREE");
            }
            MissionKind::Escort => {
                let (start, target) = self.escort_path.unwrap_or((
                    self.player.pos + Vec3::Y,
                    self.player.pos + vec3(0.0, 1.0, -10.0),
                ));
                let distance = ((target.x - start.x).powi(2) + (target.z - start.z).powi(2))
                    .sqrt()
                    .max(1.0);
                let speed = 0.9;
                let duration = (distance / speed).max(6.0);
                self.spawn_queue = vec![
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Recon,
                    EnemyKind::Silver,
                ];
                self.apply_faction_presence();
                self.objective = Some(Objective {
                    center: start,
                    radius: 5.0,
                    duration,
                    elapsed: 0.0,
                    active: true,
                    contested: false,
                    require_player: true,
                    player_present: true,
                    verb: "ESCORT",
                    label: "CARGO DRONE",
                    moving: true,
                    target,
                    speed,
                });
                self.push_toast("ESCORT THE CARGO DRONE");
            }
            MissionKind::Salvage => {
                self.start_salvage_phase(None);
            }
            MissionKind::Hack => {
                self.escape_started = false;
                self.escape_complete = false;
                self.escape_failed = false;
                self.escape_hold = 0.0;
                let center = self
                    .objective_anchor
                    .unwrap_or(self.player.pos + vec3(0.0, 1.0, -4.0));
                self.spawn_queue = vec![
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Recon,
                    EnemyKind::Silver,
                    EnemyKind::RomulanScout,
                ];
                self.apply_faction_presence();
                self.objective = Some(Objective {
                    center,
                    radius: 4.0,
                    duration: 18.0,
                    elapsed: 0.0,
                    active: true,
                    contested: false,
                    require_player: true,
                    player_present: false,
                    verb: "HACK",
                    label: "REACTOR CONTROLS",
                    moving: false,
                    target: center,
                    speed: 0.0,
                });
                self.push_toast("HACK THE REACTOR CONTROLS");
            }
            MissionKind::Escape => {
                let center = self.escape_exit;
                self.spawn_queue = vec![
                    EnemyKind::Recon,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Silver,
                    EnemyKind::Heavy,
                ];
                self.apply_faction_presence();
                self.objective = Some(Objective {
                    center,
                    radius: 3.4,
                    duration: 20.0,
                    elapsed: 0.0,
                    active: true,
                    contested: false,
                    require_player: true,
                    player_present: false,
                    verb: "ESCAPE",
                    label: "REACTOR LIFT",
                    moving: false,
                    target: center,
                    speed: 0.0,
                });
                self.escape_started = true;
                self.escape_hold = 0.0;
                self.push_toast("ESCAPE TO THE LIFT");
            }
            MissionKind::Survive | MissionKind::Boss | MissionKind::Stealth => {}
        }
    }

    pub fn heal_between_waves(&mut self) {
        self.player.health = (self.player.health + 22.0).min(self.player.max_health);
    }

    pub fn clear_toasts(&mut self) {
        self.toasts.clear();
    }

    pub fn clear_effects(&mut self) {
        self.enemies.clear();
        self.bolts.clear();
        self.ricochets.clear();
        self.beams.clear();
        self.pickups.clear();
        self.particles.clear();
        self.tribbles.reset();
        self.tribble_wave = 0;
    }

    pub fn bolt_count(&self) -> usize {
        self.bolts.len()
    }

    pub fn nearest_bolt_distance(&self) -> f32 {
        let p = self.player.pos + vec3(0.0, 1.1, 0.0);
        self.bolts
            .iter()
            .map(|b| (b.pos - p).length())
            .fold(f32::INFINITY, f32::min)
    }

    pub fn boss(&self) -> Option<&Enemy> {
        self.enemies
            .iter()
            .find(|e| matches!(e.kind, EnemyKind::Supreme | EnemyKind::Inquisitor))
    }

    pub fn update(
        &mut self,
        dt: f32,
        world: &World,
        audio: &Audio,
        input: Option<&InputState>,
    ) -> Outcome {
        self.time += dt;
        self.run_time += dt;
        self.wave_banner = (self.wave_banner - dt).max(0.0);
        self.combo_timer = (self.combo_timer - dt).max(0.0);
        self.shield_toast_cd = (self.shield_toast_cd - dt).max(0.0);
        self.ability_cd = (self.ability_cd - dt).max(0.0);
        let mut decoy_dead = false;
        if let Some(d) = &mut self.decoy {
            d.life -= dt;
            decoy_dead = d.life <= 0.0;
        }
        if decoy_dead {
            self.decoy = None;
        }
        let mut drone_dead = false;
        let mut drone_heal = 0.0;
        if let Some(d) = &mut self.drone {
            d.life -= dt;
            d.tick -= dt;
            if d.tick <= 0.0 {
                d.tick = 0.5;
                drone_heal = 2.5 + self.loadout.drone_bonus;
            }
            drone_dead = d.life <= 0.0;
        }
        if drone_heal > 0.0 && self.player.alive && !self.showcase {
            self.player.health = (self.player.health + drone_heal).min(self.player.max_health);
            self.spawn_burst(
                self.player.pos + vec3(0.0, 0.8, 0.0),
                Color::new(0.45, 1.0, 0.7, 1.0),
                3,
                0.8,
                0.03,
                0.5,
            );
        }
        if drone_dead {
            self.drone = None;
        }
        if self.engine_hazards && self.wave_active && !self.showcase {
            self.vent_timer -= dt;
            if let Some((pos, t)) = self.vent_warn {
                let next = t - dt;
                if next <= 0.0 {
                    self.vent_warn = None;
                    self.vent_timer = self.rng.range(7.0, 11.0);
                    self.spawn_burst(
                        pos + Vec3::Y * 0.2,
                        Color::new(0.82, 0.9, 0.95, 1.0),
                        24,
                        3.2,
                        0.12,
                        1.5,
                    );
                    if (self.player.pos - pos).length() < 1.8 {
                        self.damage_player(10.0, audio);
                    }
                    self.push_toast("HOLLY: COOLANT BURST");
                } else {
                    self.vent_warn = Some((pos, next));
                }
            } else if self.vent_timer <= 0.0 && !world.vents.is_empty() {
                let pos = world.vents[self.rng.usize(world.vents.len())];
                self.vent_warn = Some((pos, 1.2));
                self.push_toast("HOLLY: COOLANT VENT // CLEAR THE STEAM");
            }
        }
        if self.combo_timer <= 0.0 {
            self.combo = (self.combo - dt * 0.55).max(1.0);
        }
        self.player.fire_cd = (self.player.fire_cd - dt).max(0.0);
        self.player.recoil = (self.player.recoil - dt * 5.5).max(0.0);
        self.player.damage_flash = (self.player.damage_flash - dt * 1.7).max(0.0);
        self.player.hitmarker = (self.player.hitmarker - dt * 7.0).max(0.0);
        self.shake = (self.shake - dt * 2.6).max(0.0);
        self.shake_offset = if self.shake > 0.001 {
            vec3(
                self.rng.range(-1.0, 1.0),
                self.rng.range(-1.0, 1.0),
                self.rng.range(-1.0, 1.0),
            ) * self.shake
        } else {
            Vec3::ZERO
        };
        for t in &mut self.toasts {
            t.life -= dt;
        }
        self.toasts.retain(|t| t.life > 0.0);

        if let Some(input) = input {
            if input.ability {
                self.try_ability(world, audio);
            }
            if self.player.alive && !self.showcase {
                self.update_player(dt, world, audio, input);
            }
        }

        if !self.showcase {
            self.update_enemies(dt, world, audio);
            self.update_stealth(dt, world, audio);
            self.update_bolts(dt, world, audio);
            self.update_ricochets(dt, world);
            self.update_pickups(dt, audio);
            if let Some(outcome) = self.update_channel01(dt, world, audio) {
                return outcome;
            }
            self.update_tribbles(dt, world, audio);
            if self.mission == Some(MissionKind::Repair)
                && !self.holly_event_done
                && self.time > 6.0
            {
                self.holly_event_done = true;
                let spawned = self
                    .tribbles
                    .spawn_tide(world, self.player.pos, &mut self.rng, 4);
                if spawned > 0 {
                    self.push_toast("HOLLY: TRIBBLE INFESTATION // I'D SORT IT, BUT I'M BUSY");
                    audio.play_scaled(Sfx::Tribble, 1.0);
                }
            }
            if self.channel01.is_none() {
                self.update_spawning(dt, world, audio);
            }
        } else {
            let freeze_all = std::env::var("RD_MODEL_TEST").is_ok();
            for e in &mut self.enemies {
                e.spawn_t = (e.spawn_t + dt).min(2.0);
                // The rigged demo patrols hold the pose set up by the showcase.
                if !freeze_all
                    && !matches!(
                        e.kind,
                        EnemyKind::RomulanScout
                            | EnemyKind::RomulanCommander
                            | EnemyKind::Simulant
                            | EnemyKind::Inquisitor
                    )
                {
                    e.yaw += dt * 0.25;
                }
            }
        }

        // The Supreme Dalek calls in escorts as its shell degrades. Channel 01
        // has its own Inquisitor phase director and must not share this state.
        if !self.showcase && self.channel01.is_none() {
            let boss_state = self
                .enemies
                .iter()
                .find(|e| e.kind == EnemyKind::Supreme)
                .map(|e| (e.hp / e.max_hp, e.pos));
            if let Some((frac, pos)) = boss_state {
                let phase = if frac <= 0.33 {
                    2
                } else if frac <= 0.66 {
                    1
                } else {
                    0
                };
                while self.boss_phase < phase {
                    self.boss_phase += 1;
                    let kind = if self.boss_phase == 1 {
                        EnemyKind::Recon
                    } else {
                        EnemyKind::Heavy
                    };
                    for i in 0..(self.boss_phase as usize + 1) {
                        let mut spawn =
                            pos + vec3(self.rng.range(-3.2, 3.2), 0.0, self.rng.range(-3.2, 3.2));
                        spawn.y = 0.0;
                        world.collide(&mut spawn, 0.5);
                        // The enraged Supreme deploys one marksman among its
                        // heavy escort, giving the new sniper a boss-fight role.
                        let escort = if self.boss_phase == 2 && i == 1 {
                            EnemyKind::Marksman
                        } else {
                            kind
                        };
                        self.spawn_enemy_at(escort, spawn, audio);
                    }
                    self.push_toast(if self.boss_phase == 1 {
                        "SUPREME DALEK DEPLOYS ESCORTS"
                    } else {
                        "SUPREME DALEK ENRAGED"
                    });
                    audio.play(Sfx::DalekVoice);
                }
            } else if self.boss_phase > 0 {
                self.boss_phase = 0;
            }
        }

        // objective update: holdouts, escorts and timed escapes
        let mut objective_complete = false;
        if let Some(o) = &mut self.objective {
            if o.active {
                if o.verb == "ESCAPE" {
                    let p = self.player.pos - o.center;
                    let player_near = (p.x * p.x + p.z * p.z).sqrt() < o.radius;
                    o.player_present = player_near;
                    o.contested = false;
                    o.elapsed = (o.elapsed + dt).min(o.duration);
                    if player_near {
                        self.escape_hold += dt;
                        if self.escape_hold >= 3.0 {
                            o.active = false;
                            self.escape_complete = true;
                        }
                    } else {
                        self.escape_hold = 0.0;
                    }
                    if o.active && o.elapsed >= o.duration {
                        o.active = false;
                        self.escape_failed = true;
                    }
                } else {
                    let contested = self.enemies.iter().any(|e| {
                        if e.spawn_t < 0.8 {
                            return false;
                        }
                        let d = e.pos - o.center;
                        (d.x * d.x + d.z * d.z).sqrt() < o.radius
                    });
                    let p = self.player.pos - o.center;
                    let player_near = (p.x * p.x + p.z * p.z).sqrt() < o.radius;
                    o.contested = contested;
                    o.player_present = player_near;
                    if !o.require_player || player_near {
                        if o.moving {
                            let rate = if contested { 0.35 } else { 1.0 };
                            let to = o.target - o.center;
                            let dist = (to.x * to.x + to.z * to.z).sqrt();
                            if dist > 0.15 {
                                let step = (o.speed * rate * dt).min(dist);
                                o.center += to / dist * step;
                                o.elapsed = (o.elapsed + dt * rate).min(o.duration);
                            } else {
                                o.elapsed = o.duration;
                            }
                        } else {
                            let rate = if contested {
                                if self.mission == Some(MissionKind::Rescue) {
                                    0.5
                                } else {
                                    0.35
                                }
                            } else {
                                1.0
                            };
                            if rate > 0.0 {
                                o.elapsed = (o.elapsed + dt * rate).min(o.duration);
                            }
                        }
                    }
                    if o.elapsed >= o.duration {
                        o.active = false;
                        objective_complete = true;
                    }
                }
            }
        }
        if self.escape_complete {
            self.escape_complete = false;
            return Outcome::WaveCleared;
        }
        if self.escape_failed {
            self.escape_failed = false;
            self.push_toast("REACTOR BLAST // YOU DIDN'T MAKE IT");
            return Outcome::EscapeFailed;
        }
        if self.salvage_active {
            self.salvage_timer -= dt;
            if self.salvage_timer <= 0.0 {
                self.salvage_active = false;
                self.salvage_crates.clear();
                self.push_toast("CARGO DRONE EXTRACTS // SALVAGE PARTIAL");
                return Outcome::WaveCleared;
            }
            let mut i = 0;
            while i < self.salvage_crates.len() {
                let pos = self.salvage_crates[i];
                let d = pos - self.player.pos;
                if d.x * d.x + d.z * d.z < 1.6 * 1.6 {
                    self.salvage_crates.swap_remove(i);
                    self.salvage_collected += 1;
                    self.score += 200;
                    self.spawn_burst(
                        pos + Vec3::Y * 0.5,
                        Color::new(1.0, 0.8, 0.3, 1.0),
                        20,
                        2.6,
                        0.08,
                        1.0,
                    );
                    self.push_toast(format!(
                        "SALVAGE {}/{} +200",
                        self.salvage_collected, self.salvage_needed
                    ));
                    audio.play(Sfx::Pickup);
                } else {
                    i += 1;
                }
            }
            if self.salvage_crates.is_empty() {
                self.salvage_active = false;
                self.push_toast("CARGO RECOVERED // SALVAGE SECURED");
                return Outcome::WaveCleared;
            }
        }
        if objective_complete {
            if self.mission == Some(MissionKind::Stealth) {
                self.score += 1000;
                self.push_toast("DATA CORE SLICED // STEALTH COMPLETE");
                return Outcome::Victory;
            }
            if self.mission == Some(MissionKind::Escort) {
                self.start_salvage_phase(Some(world));
                audio.play(Sfx::Pickup);
            } else if self.mission == Some(MissionKind::Hack) && !self.escape_started {
                self.escape_started = true;
                self.mission = Some(MissionKind::Escape);
                let center = self.escape_exit;
                self.objective = Some(Objective {
                    center,
                    radius: 3.4,
                    duration: 20.0,
                    elapsed: 0.0,
                    active: true,
                    contested: false,
                    require_player: true,
                    player_present: false,
                    verb: "ESCAPE",
                    label: "REACTOR LIFT",
                    moving: false,
                    target: center,
                    speed: 0.0,
                });
                self.escape_hold = 0.0;
                self.spawn_queue = vec![
                    EnemyKind::Recon,
                    EnemyKind::Drone,
                    EnemyKind::Drone,
                    EnemyKind::Silver,
                    EnemyKind::Heavy,
                ];
                self.apply_faction_presence();
                self.spawn_timer = 0.3;
                self.wave_active = true;
                self.shake = (self.shake + 0.25).min(0.5);
                self.push_toast("REACTOR CONTROLS HACKED // MELTDOWN");
                self.push_toast("ESCAPE TO THE LIFT");
                audio.play(Sfx::Klaxon);
            } else {
                let label = self
                    .objective
                    .as_ref()
                    .map(|o| o.label)
                    .unwrap_or("NAVIGATION CONSOLE");
                let rescue = self.mission == Some(MissionKind::Rescue) && !self.rescue_freed;
                if rescue {
                    self.rescue_freed = true;
                    self.score += 300;
                    self.player.health = (self.player.health + 15.0).min(self.player.max_health);
                    if let Some(pos) = self.rescue_pos {
                        self.pickups.push(Pickup {
                            pos,
                            t: 0.0,
                            salvage: false,
                            fuse: false,
                        });
                        self.spawn_burst(
                            pos + Vec3::Y,
                            Color::new(1.0, 0.82, 0.3, 1.0),
                            18,
                            2.0,
                            0.08,
                            1.5,
                        );
                    }
                    self.push_toast(if self.enemies.is_empty() {
                        "CANARY FREED // +300 SCORE".to_string()
                    } else {
                        "CANARY FREED // CLEAR REMAINING DALEKS".to_string()
                    });
                } else {
                    self.push_toast(if self.enemies.is_empty() {
                        format!("{} SECURED", label)
                    } else {
                        format!("{} SECURED // CLEAR REMAINING DALEKS", label)
                    });
                }
                audio.play(Sfx::Pickup);
            }
        }

        self.update_particles(dt);
        for b in &mut self.beams {
            b.life -= dt;
        }
        self.beams.retain(|b| b.life > 0.0);

        // ambient steam from floor vents
        self.ambient_timer -= dt;
        if self.ambient_timer <= 0.0 {
            self.ambient_timer = self.rng.range(0.18, 0.45);
            if !world.vents.is_empty() {
                let v = world.vents[self.rng.usize(world.vents.len())];
                let p = v + vec3(self.rng.range(-0.4, 0.4), 0.1, self.rng.range(-0.4, 0.4));
                self.particles.push(Particle {
                    pos: p,
                    vel: vec3(
                        self.rng.range(-0.06, 0.06),
                        self.rng.range(0.16, 0.35),
                        self.rng.range(-0.06, 0.06),
                    ),
                    life: self.rng.range(1.8, 3.2),
                    max_life: 3.2,
                    size: self.rng.range(0.22, 0.45),
                    color: Color::new(0.55, 0.58, 0.6, 0.10),
                    gravity: -0.03,
                    drag: 0.8,
                });
            }
        }

        self.update_aim(world);

        if self.player.health <= 25.0 && self.player.alive {
            self.heartbeat_timer -= dt;
            if self.heartbeat_timer <= 0.0 {
                self.heartbeat_timer = 1.15;
                audio.play_scaled(Sfx::Heartbeat, 0.9);
            }
        }
        if self.player.health <= 30.0 && !self.low_health_barked && self.player.alive {
            self.low_health_barked = true;
            self.push_toast(self.crew.low_health_bark());
        } else if self.player.health > 50.0 {
            self.low_health_barked = false;
        }

        if !self.player.alive {
            return Outcome::PlayerDied;
        }
        let objective_done = self.objective.as_ref().map_or(true, |o| !o.active);
        if self.channel01.is_none()
            && self.wave_active
            && !self.salvage_active
            && objective_done
            && self.spawn_queue.is_empty()
            && self.enemies.is_empty()
        {
            self.wave_active = false;
            if self.wave >= MAX_WAVES {
                return Outcome::Victory;
            }
            return Outcome::WaveCleared;
        }
        Outcome::None
    }

    fn update_player(&mut self, dt: f32, world: &World, audio: &Audio, input: &InputState) {
        let should_fire;
        {
            let p = &mut self.player;
            p.yaw += input.look.x + input.look_keys.x * 1.9 * dt;
            p.pitch = (p.pitch + input.look.y + input.look_keys.y * 1.3 * dt).clamp(-1.42, 1.42);

            let fwd = vec3(p.yaw.sin(), 0.0, -p.yaw.cos());
            let right = vec3(p.yaw.cos(), 0.0, p.yaw.sin());
            let mut wish = fwd * input.forward + right * input.strafe;
            if wish.length_squared() > 1.0 {
                wish = wish.normalize();
            }
            let speed = if input.sprint { 6.2 } else { 4.15 } * self.loadout.speed;
            let blend = 1.0 - (-12.0 * dt).exp();
            p.vx += (wish.x * speed - p.vx) * blend;
            p.vz += (wish.z * speed - p.vz) * blend;
            p.pos.x += p.vx * dt;
            p.pos.z += p.vz * dt;
            world.collide(&mut p.pos, PLAYER_RADIUS);

            // Channel 01 is layered. Snap up shallow steps while grounded,
            // walk off high ledges into gravity, and land on the highest
            // walkable surface under the capsule. Other arenas resolve to the
            // original flat floor at y=0.
            let ground = world.ground_height(p.pos, PLAYER_RADIUS);
            if p.on_ground {
                if ground > p.pos.y && ground - p.pos.y <= crate::world::STEP_UP_HEIGHT {
                    p.pos.y = ground;
                } else if p.pos.y - ground > 0.16 {
                    p.on_ground = false;
                }
            }

            if input.jump && p.on_ground {
                p.vy = 4.6;
                p.on_ground = false;
            }
            if !p.on_ground {
                p.vy -= 13.0 * dt;
                p.pos.y += p.vy * dt;
                let land = world.ground_height(p.pos, PLAYER_RADIUS);
                if p.vy <= 0.0 && p.pos.y <= land {
                    p.pos.y = land;
                    p.vy = 0.0;
                    p.on_ground = true;
                }
                if p.pos.y < 0.0 {
                    p.pos.y = 0.0;
                    p.vy = 0.0;
                    p.on_ground = true;
                }
            }

            let planar_speed = (p.vx * p.vx + p.vz * p.vz).sqrt();
            p.moving = planar_speed > 0.6;
            let want_amp = if p.moving && p.on_ground { 1.0 } else { 0.0 };
            p.bob_amp += (want_amp - p.bob_amp) * (1.0 - (-8.0 * dt).exp());
            p.bob_phase += planar_speed * dt * 1.9;
            p.aim_spread += (planar_speed * 0.004 - p.aim_spread) * (1.0 - (-5.0 * dt).exp());
            should_fire = input.fire && p.fire_cd <= 0.0;
        }
        if should_fire {
            self.fire(world, audio);
        }
    }

    fn fire(&mut self, world: &World, audio: &Audio) {
        let origin = self.player.eye();
        let dir = self.player.forward();
        let max_t = 70.0;
        let wall_t = world.raycast(origin, dir, max_t);

        // every Dalek along the beam, nearest first; a head hit supersedes body
        let mut hits: Vec<(f32, usize, bool)> = Vec::new();
        for (i, e) in self.enemies.iter().enumerate() {
            if e.spawn_t < 0.55 {
                continue;
            }
            let spheres = enemy_hit_spheres(e);
            if let Some(t) = ray_sphere(origin, dir, spheres.body, spheres.body_radius) {
                if t < wall_t {
                    hits.push((t, i, false));
                }
            }
            if let Some(t) = ray_sphere(origin, dir, spheres.head, spheres.head_radius) {
                if t < wall_t {
                    if let Some(existing) = hits.iter_mut().find(|(_, idx, _)| *idx == i) {
                        if t < existing.0 {
                            *existing = (t, i, true);
                        }
                    } else {
                        hits.push((t, i, true));
                    }
                }
            }
        }
        hits.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));

        let crit = self.loadout.crit > 0.0 && self.rng.chance(self.loadout.crit);
        self.player.fire_cd = self.fire_interval();
        self.player.recoil = 1.0;
        self.player.shots += 1;
        self.player.aim_spread = (self.player.aim_spread + 0.01).min(0.05);
        let (shot_sfx, kick) = if self.weapon == PlayerWeapon::Bazookoid {
            (Sfx::Bazookoid, 0.075)
        } else {
            (Sfx::Phaser, 0.025)
        };
        self.shake = (self.shake + kick).min(0.22);
        audio.play(shot_sfx);

        let mut killed: Vec<usize> = Vec::new();
        let mut direct: Vec<usize> = Vec::new();
        let mut headshots = 0u32;
        let mut shield_blocks = 0u32;
        let mut hit_any = false;
        let mut end_t = wall_t;
        let radius = 2.3;
        let targets = 1 + self.loadout.pierce as usize;

        for &(t, idx, headshot) in hits.iter().take(targets) {
            if idx >= self.enemies.len() {
                continue;
            }
            let point = origin + dir * t;
            end_t = t;
            hit_any = true;
            direct.push(idx);
            if headshot {
                headshots += 1;
            }
            let shielded = !headshot
                && self.enemies.get(idx).map_or(false, |e| {
                    e.kind == EnemyKind::Sentinel && sentinel_shield_blocks(e, dir)
                });
            if shielded {
                shield_blocks += 1;
            }
            let mut damage = if headshot {
                self.weapon.head_damage()
            } else {
                self.weapon.body_damage()
            };
            damage *= self.loadout.damage;
            if crit {
                damage *= 2.2;
            }
            if shielded {
                damage *= 0.25;
            }
            if let Some(e) = self.enemies.get_mut(idx) {
                e.hp -= damage;
                if shielded {
                    e.shield_flash = 0.32;
                    e.hit_flash = 0.05;
                } else {
                    e.hit_flash = 0.16;
                }
                if e.hp <= 0.0 && !killed.contains(&idx) {
                    killed.push(idx);
                }
            }
            if let Some(f) = self
                .enemies
                .get(idx)
                .map(|e| e.kind.faction())
                .filter(|f| f.is_trek())
            {
                self.provoke_faction(f);
            }
            self.spawn_burst(
                point,
                if shielded {
                    Color::new(0.35, 0.85, 1.0, 1.0)
                } else if headshot {
                    Color::new(1.0, 0.9, 0.45, 1.0)
                } else {
                    Color::new(1.0, 0.55, 0.15, 1.0)
                },
                if shielded {
                    14
                } else if headshot {
                    16
                } else {
                    9
                },
                3.5,
                0.07,
                7.0,
            );

            let explosive = self.loadout.explosive + self.weapon.splash_damage();
            if explosive > 0.0 {
                let mut provoked: Vec<Faction> = Vec::new();
                for (j, e) in self.enemies.iter_mut().enumerate() {
                    if direct.contains(&j) || killed.contains(&j) {
                        continue;
                    }
                    let ep = e.pos + vec3(0.0, 0.8 * e.scale, 0.0);
                    let d = (ep - point).length();
                    if d < radius {
                        let falloff = (1.0 - d / radius).max(0.35);
                        e.hp -= explosive * falloff;
                        e.hit_flash = 0.12;
                        if e.kind.faction().is_trek() {
                            provoked.push(e.kind.faction());
                        }
                        if e.hp <= 0.0 {
                            killed.push(j);
                        }
                    }
                }
                for f in provoked {
                    self.provoke_faction(f);
                }
                self.spawn_burst(point, Color::new(1.0, 0.62, 0.2, 1.0), 14, 4.5, 0.10, 5.0);
                self.shake = (self.shake + 0.04).min(0.3);
            }
        }

        if hit_any {
            // one shot counts once for accuracy even when it pierces
            self.player.hits += 1;
            self.player.hitmarker = if crit { 0.32 } else { 0.2 };
            audio.play_scaled(Sfx::Hit, 0.55);
            if headshots > 0 {
                self.score += 20 * headshots;
                self.push_toast("EYESTALK HIT +20");
            }
            if shield_blocks > 0 {
                audio.play_scaled(Sfx::Ricochet, 0.55);
                if self.shield_toast_cd <= 0.0 {
                    self.push_toast("SENTINEL SHIELD // FLANK IT");
                    self.shield_toast_cd = 2.4;
                }
            }
        }

        killed.sort_unstable();
        killed.dedup();
        for idx in killed.into_iter().rev() {
            self.kill_enemy(idx, audio);
        }

        let start = self.muzzle_position();
        self.beams.push(Beam {
            start,
            end: origin + dir * end_t,
            life: 0.085,
            max_life: 0.085,
            color: if crit {
                Color::new(1.0, 0.78, 0.2, 1.0)
            } else {
                Color::new(1.0, 0.35, 0.06, 1.0)
            },
        });

        let popped = self.tribbles.pop_ray(origin, dir, end_t.max(0.1));
        if !popped.is_empty() {
            for pos in popped {
                self.spawn_burst(
                    pos + Vec3::Y * 0.22,
                    Color::new(0.82, 0.7, 0.52, 1.0),
                    16,
                    2.2,
                    0.06,
                    2.5,
                );
                self.push_toast("TRIBBLE DOWN // THAT WAS FLUFFY");
            }
            audio.play_scaled(Sfx::Tribble, 0.7);
        }

        // a miss that strikes the bay steels the beam off the surface
        if !hit_any && wall_t < max_t - 0.01 {
            let point = origin + dir * wall_t;
            let normal = surface_normal(world, point, dir);
            let mut bounce = dir - normal * (2.0 * dir.dot(normal));
            bounce = (bounce.normalize_or_zero()
                + normal * 0.04
                + vec3(
                    self.rng.range(-0.06, 0.06),
                    self.rng.range(0.0, 0.08),
                    self.rng.range(-0.06, 0.06),
                ))
            .normalize_or_zero();
            self.ricochets.push(Ricochet {
                pos: point + normal * 0.03,
                vel: bounce * self.rng.range(15.0, 21.0),
                life: 0.32,
                max_life: 0.32,
                color: Color::new(1.0, 0.76, 0.32, 1.0),
            });
            self.spawn_burst(point, Color::new(1.0, 0.8, 0.42, 1.0), 12, 3.4, 0.045, 5.5);
            audio.play_scaled(Sfx::Ricochet, 0.35);
        }
    }

    fn kill_enemy(&mut self, idx: usize, audio: &Audio) {
        self.kill_enemy_credit(idx, audio, true);
    }

    fn kill_enemy_uncredited(&mut self, idx: usize, audio: &Audio) {
        self.kill_enemy_credit(idx, audio, false);
    }

    fn kill_enemy_credit(&mut self, idx: usize, audio: &Audio, credit: bool) {
        if idx >= self.enemies.len() {
            return;
        }
        let e = self.enemies.swap_remove(idx);
        let stats = kind_stats(e.kind);
        if credit && e.kind.faction().is_trek() {
            self.provoke_faction(e.kind.faction());
        }
        if credit && e.kind.faction() == Faction::Dalek {
            let mut nearby = [false; 3];
            for other in &self.enemies {
                if let Some(slot) = Self::faction_slot(other.kind.faction()) {
                    if (other.pos - e.pos).length() < 12.0 {
                        nearby[slot] = true;
                    }
                }
            }
            for (slot, seen) in nearby.iter().enumerate() {
                if *seen {
                    let faction = match slot {
                        0 => Faction::Klingon,
                        1 => Faction::Romulan,
                        _ => Faction::Gorn,
                    };
                    self.add_favor(faction, 1.0);
                }
            }
        }
        if credit {
            self.kills += 1;
            self.combo = (self.combo + 0.15).min(5.0);
            self.combo_timer = 3.0;
            let gained = (stats.score as f32 * self.combo) as u32;
            self.score += gained;
            if self.loadout.lifesteal > 0.0 {
                self.player.health =
                    (self.player.health + self.loadout.lifesteal).min(self.player.max_health);
            }
            self.push_toast(format!("{} DESTROYED +{}", e.kind.name(), gained));
        } else {
            self.faction_kills += 1;
            if self.rng.chance(0.55) {
                self.pickups.push(Pickup {
                    pos: e.pos,
                    t: 0.0,
                    salvage: true,
                    fuse: false,
                });
            }
        }
        let dist = (e.pos - self.player.pos).length();
        if e.kind == EnemyKind::Inquisitor {
            self.boss_alive = false;
            self.push_toast("THE INQUISITOR FALLS");
            audio.play(Sfx::Victory);
        }
        audio.play_scaled(Sfx::Explosion, att(dist));
        if e.kind == EnemyKind::Supreme {
            self.boss_alive = false;
            self.boss_phase = 0;
            audio.play(Sfx::DalekVoice);
            self.shake = 0.5;
            for _ in 0..3 {
                self.spawn_burst(
                    e.pos + vec3(0.0, 1.0, 0.0),
                    Color::new(1.0, 0.55, 0.12, 1.0),
                    28,
                    6.0,
                    0.16,
                    5.0,
                );
            }
            for i in 0..2 {
                self.pickups.push(Pickup {
                    pos: e.pos + vec3(if i == 0 { -0.6 } else { 0.6 }, 0.0, 0.0),
                    t: i as f32,
                    salvage: false,
                    fuse: false,
                });
            }
        } else {
            self.spawn_burst(
                e.pos + vec3(0.0, 0.8, 0.0),
                Color::new(1.0, 0.5, 0.12, 1.0),
                30,
                5.0,
                0.14,
                6.0,
            );
            self.spawn_burst(
                e.pos + vec3(0.0, 0.9, 0.0),
                Color::new(0.3, 0.3, 0.32, 1.0),
                12,
                2.2,
                0.30,
                -0.4,
            );
            if self.rng.chance(0.28) {
                self.pickups.push(Pickup {
                    pos: e.pos,
                    t: 0.0,
                    salvage: false,
                    fuse: false,
                });
            }
        }
        self.shake = (self.shake + 0.12).min(0.4);
    }

    fn update_enemies(&mut self, dt: f32, world: &World, audio: &Audio) {
        let player_eye = self.player.eye();
        let mut detonations: Vec<usize> = Vec::new();
        for i in 0..self.enemies.len() {
            let (kind, spawn_t, mut pos, mut yaw, phase) = {
                let e = &self.enemies[i];
                (e.kind, e.spawn_t, e.pos, e.yaw, e.phase)
            };
            let stats = kind_stats(kind);
            let scale = stats.scale;
            let start_pos = pos;
            self.enemies[i].spawn_t = (spawn_t + dt).min(3.0);
            self.enemies[i].hit_flash = (self.enemies[i].hit_flash - dt * 5.0).max(0.0);
            self.enemies[i].shield_flash = (self.enemies[i].shield_flash - dt * 3.2).max(0.0);
            if spawn_t < 0.65 {
                continue;
            }
            if self.stealth && kind == EnemyKind::Sentinel {
                continue;
            }
            let faction_target =
                if kind.faction().is_trek() && !self.faction_hostile(kind.faction()) {
                    let mut best = 26.0f32;
                    let mut found = None;
                    for (j, other) in self.enemies.iter().enumerate() {
                        if j == i
                            || other.kind.faction() != Faction::Dalek
                            || other.kind == EnemyKind::Supreme
                            || other.spawn_t < 0.8
                        {
                            continue;
                        }
                        let d = (other.pos - pos).length();
                        if d < best {
                            best = d;
                            found = Some(j);
                        }
                    }
                    found
                } else {
                    None
                };
            let ai_target = faction_target
                .map(|j| self.enemies[j].pos)
                .unwrap_or(self.player.pos);
            let to = ai_target - pos;
            let dist = (to.x * to.x + to.z * to.z).sqrt();
            let target_yaw = if dist > 0.01 { to.x.atan2(to.z) } else { yaw };
            yaw = angle_lerp(yaw, target_yaw, 1.0 - (-5.5 * dt).exp());
            self.enemies[i].yaw = yaw;

            let los = world.line_of_sight(pos + vec3(0.0, 1.2 * scale, 0.0), player_eye);
            let ai_los = if faction_target.is_some() {
                world.line_of_sight(
                    pos + vec3(0.0, 1.2 * scale, 0.0),
                    ai_target + vec3(0.0, 0.9, 0.0),
                )
            } else {
                los
            };
            let player_delta = self.player.pos - pos;
            let player_dist =
                (player_delta.x * player_delta.x + player_delta.z * player_delta.z).sqrt();
            let target_delta = ai_target - pos;
            let target_dist =
                (target_delta.x * target_delta.x + target_delta.z * target_delta.z).sqrt();
            let is_recon = kind == EnemyKind::Recon;
            let is_sentinel = kind == EnemyKind::Sentinel;
            let is_marksman = kind == EnemyKind::Marksman;
            let is_klingon = kind == EnemyKind::Klingon;
            let is_gorn = kind == EnemyKind::GornWarrior;
            let is_romulan = matches!(kind, EnemyKind::RomulanScout | EnemyKind::RomulanCommander);

            // During a console defense Daleks push the objective unless the
            // player is close enough to pull them off it.
            let guard_target = if kind != EnemyKind::Supreme && player_dist > 6.5 {
                self.objective
                    .as_ref()
                    .filter(|o| o.active)
                    .map(|o| o.center)
            } else {
                None
            };

            let move_vec;
            if is_recon {
                if player_dist > 1.35 {
                    let desired = vec2(player_delta.x, player_delta.z).normalize_or_zero();
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else {
                    move_vec = Vec2::ZERO;
                }
            } else if is_sentinel {
                // Shielded assault Dalek: a steady, unsubtle advance.
                if player_dist > 3.2 {
                    let desired = vec2(player_delta.x, player_delta.z).normalize_or_zero();
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else {
                    move_vec = Vec2::ZERO;
                }
            } else if is_marksman {
                // Sniper: hold the 9-14 m band, strafe for a firing line and
                // close or back off when the player breaks the bracket.
                let desired = vec2(player_delta.x, player_delta.z).normalize_or_zero();
                if !los && player_dist > 3.0 {
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else if player_dist > 14.0 {
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else if player_dist < 9.0 {
                    move_vec = steer_around(world, pos, -desired, 0.55 * scale);
                } else {
                    let side = if self.enemies[i].strafe_dir >= 0.0 {
                        vec2(-player_delta.z, player_delta.x)
                    } else {
                        vec2(player_delta.z, -player_delta.x)
                    };
                    move_vec = side.normalize_or_zero() * 0.62;
                    if phase.sin() > 0.985 {
                        self.enemies[i].strafe_dir = -self.enemies[i].strafe_dir;
                    }
                }
            } else if is_klingon || is_gorn {
                // Melee bruisers: close the distance and fire at point-blank.
                let stop = if is_gorn { 2.3 } else { 1.8 };
                if target_dist > stop {
                    let desired = vec2(target_delta.x, target_delta.z).normalize_or_zero();
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else {
                    move_vec = Vec2::ZERO;
                }
            } else if is_romulan {
                // Romulan skirmishers keep a firing line and strafe hard.
                let desired = vec2(target_delta.x, target_delta.z).normalize_or_zero();
                if !ai_los && target_dist > 3.0 {
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else if target_dist < 6.0 {
                    move_vec = steer_around(world, pos, -desired, 0.55 * scale);
                } else {
                    let side = if self.enemies[i].strafe_dir >= 0.0 {
                        vec2(-target_delta.z, target_delta.x)
                    } else {
                        vec2(target_delta.z, -target_delta.x)
                    };
                    move_vec = side.normalize_or_zero() * 0.75;
                    if phase.sin() > 0.985 {
                        self.enemies[i].strafe_dir = -self.enemies[i].strafe_dir;
                    }
                }
            } else if let Some(center) = guard_target {
                let nav_delta = center - pos;
                let nav_dist = (nav_delta.x * nav_delta.x + nav_delta.z * nav_delta.z).sqrt();
                if nav_dist > 2.2 || (!los && nav_dist > 1.5) {
                    let desired = vec2(nav_delta.x, nav_delta.z).normalize_or_zero();
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else {
                    let side = if self.enemies[i].strafe_dir >= 0.0 {
                        vec2(-nav_delta.z, nav_delta.x)
                    } else {
                        vec2(nav_delta.z, -nav_delta.x)
                    };
                    move_vec = side.normalize_or_zero() * 0.45;
                    if phase.sin() > 0.985 {
                        self.enemies[i].strafe_dir = -self.enemies[i].strafe_dir;
                    }
                }
            } else {
                let preferred = stats.range;
                if player_dist > preferred || (!los && player_dist > 3.0) {
                    let desired = vec2(player_delta.x, player_delta.z).normalize_or_zero();
                    move_vec = steer_around(world, pos, desired, 0.55 * scale);
                } else if player_dist < 3.0 {
                    move_vec = vec2(-player_delta.x, -player_delta.z).normalize_or_zero();
                } else {
                    let side = if self.enemies[i].strafe_dir >= 0.0 {
                        vec2(-player_delta.z, player_delta.x)
                    } else {
                        vec2(player_delta.z, -player_delta.x)
                    };
                    move_vec = side.normalize_or_zero() * 0.7;
                    if phase.sin() > 0.985 {
                        self.enemies[i].strafe_dir = -self.enemies[i].strafe_dir;
                    }
                }
            }
            // keep a little distance between Daleks
            let speed = stats.speed
                * if kind == EnemyKind::Supreme && self.boss_phase >= 2 {
                    1.22
                } else {
                    1.0
                };
            pos.x += move_vec.x * speed * dt;
            pos.z += move_vec.y * speed * dt;
            if phase.sin() > 0.9 && !ai_los {
                pos.x += move_vec.y * speed * dt * 0.4;
                pos.z -= move_vec.x * speed * dt * 0.4;
            }
            world.collide(&mut pos, 0.42 * scale);
            let pd = pos - self.player.pos;
            let pd2 = pd.x * pd.x + pd.z * pd.z;
            if pd2 < 0.9 * 0.9 && pd2 > 1e-6 {
                let d = pd2.sqrt();
                pos.x += pd.x / d * (0.9 - d);
                pos.z += pd.z / d * (0.9 - d);
            }
            self.enemies[i].pos = pos;
            self.enemies[i].phase = phase + dt * 0.55;

            // Drive the rigid-body stride from actual ground movement. The
            // lateral component leans the torso into strafes.
            let moved = ((pos.x - start_pos.x).powi(2) + (pos.z - start_pos.z).powi(2)).sqrt();
            let lateral = move_vec.x * yaw.cos() - move_vec.y * yaw.sin();
            let speed_frac = (moved / dt.max(1e-4) / stats.speed).clamp(0.0, 1.0);
            {
                let e = &mut self.enemies[i];
                e.move_amt += (speed_frac - e.move_amt) * (1.0 - (-10.0 * dt).exp());
                e.lean += (lateral.clamp(-1.0, 1.0) - e.lean) * (1.0 - (-8.0 * dt).exp());
                e.walk_phase = (e.walk_phase + moved * 5.2) % std::f32::consts::TAU;
            }

            let is_melee = matches!(
                kind,
                EnemyKind::Polymorph | EnemyKind::Gelf | EnemyKind::WaxDroid | EnemyKind::Skutter
            );
            if is_melee {
                let mut hit = false;
                let mut hit_pos = Vec3::ZERO;
                if self.player.alive {
                    let e = &mut self.enemies[i];
                    e.fire_timer -= dt;
                    if player_dist < 1.8 && e.fire_timer <= 0.0 {
                        e.fire_timer = stats.fire_interval.max(0.4);
                        hit = true;
                        hit_pos = e.pos;
                    }
                }
                if hit {
                    audio.play_scaled(enemy_attack_sfx(kind), att(player_dist));
                    let dmg = stats.damage * self.difficulty.damage_mul();
                    self.damage_player(dmg, audio);
                    self.spawn_burst(
                        hit_pos + vec3(0.0, 0.8, 0.0),
                        Color::new(0.75, 0.35, 0.9, 1.0),
                        10,
                        2.4,
                        0.07,
                        0.0,
                    );
                    self.shake = (self.shake + 0.06).min(0.3);
                }
                continue;
            }

            // Recon Daleks are walking bombs: close in, prime, detonate.
            if is_recon {
                if player_dist < 2.9 && los {
                    let w = self.enemies[i].windup + dt;
                    if w >= 0.7 {
                        detonations.push(i);
                    } else {
                        self.enemies[i].windup = w;
                    }
                } else {
                    self.enemies[i].windup = 0.0;
                }
                continue;
            }

            // fire control
            if self.player.alive {
                let windup = self.enemies[i].windup;
                let mut timer = self.enemies[i].fire_timer;
                timer -= dt;
                let can_fire = match kind {
                    EnemyKind::Heavy => target_dist < 20.0,
                    EnemyKind::Marksman => ai_los && target_dist < 30.0,
                    _ => ai_los && target_dist < 27.0,
                };
                if can_fire {
                    if windup > 0.0 {
                        let w = windup + dt;
                        let windup_time = match kind {
                            EnemyKind::Heavy => 0.85,
                            EnemyKind::Marksman => 1.2,
                            EnemyKind::Sentinel => 0.55,
                            _ => 0.42,
                        };
                        if w >= windup_time {
                            if let Some(ti) = faction_target {
                                self.fire_faction_bolt(i, ti, audio);
                            } else {
                                self.fire_bolt(i, audio);
                            }
                            self.enemies[i].windup = 0.0;
                            let enrage = if kind == EnemyKind::Supreme {
                                match self.boss_phase {
                                    2 => 0.55,
                                    1 => 0.78,
                                    _ => 1.0,
                                }
                            } else {
                                1.0
                            };
                            let truce =
                                kind.faction().is_trek() && self.faction_truce(kind.faction());
                            self.enemies[i].fire_timer = stats.fire_interval
                                * self.difficulty.fire_mul()
                                * enrage
                                * if truce { 0.72 } else { 1.0 }
                                * self.rng.range(0.85, 1.3);
                        } else {
                            self.enemies[i].windup = w;
                            self.enemies[i].fire_timer = timer;
                        }
                    } else if timer <= 0.0 {
                        self.enemies[i].windup = 0.0001;
                        self.enemies[i].fire_timer = 0.0;
                    } else {
                        self.enemies[i].fire_timer = timer;
                    }
                } else {
                    self.enemies[i].windup = 0.0;
                    self.enemies[i].fire_timer = timer.max(0.5);
                }
            }

            let e = &mut self.enemies[i];
            let aim_target = if e.windup > 0.0 { 1.0 } else { 0.0 };
            e.aim_amt += (aim_target - e.aim_amt) * (1.0 - (-14.0 * dt).exp());
            e.recoil = (e.recoil - dt * 5.0).max(0.0);
        }

        // separation
        for i in 0..self.enemies.len() {
            for j in (i + 1)..self.enemies.len() {
                let a = self.enemies[i].pos;
                let b = self.enemies[j].pos;
                let dx = b.x - a.x;
                let dz = b.z - a.z;
                let d2 = dx * dx + dz * dz;
                let min_d = (self.enemies[i].scale + self.enemies[j].scale) * 0.38;
                if d2 < min_d * min_d && d2 > 1e-5 {
                    let d = d2.sqrt();
                    let push = (min_d - d) * 0.5;
                    let nx = dx / d;
                    let nz = dz / d;
                    self.enemies[i].pos.x -= nx * push;
                    self.enemies[i].pos.z -= nz * push;
                    self.enemies[j].pos.x += nx * push;
                    self.enemies[j].pos.z += nz * push;
                }
            }
        }

        detonations.sort_unstable();
        detonations.dedup();
        for idx in detonations.into_iter().rev() {
            if idx >= self.enemies.len() {
                continue;
            }
            let pos = self.enemies[idx].pos;
            let dist = (pos - self.player.pos).length();
            self.spawn_burst(
                pos + vec3(0.0, 0.8, 0.0),
                Color::new(1.0, 0.55, 0.12, 1.0),
                30,
                6.0,
                0.14,
                5.0,
            );
            self.shake = (self.shake + 0.18).min(0.45);
            if dist < 3.2 {
                let dmg = 26.0 * (1.0 - dist / 3.2).max(0.3);
                self.damage_player(dmg, audio);
            }
            self.kill_enemy(idx, audio);
        }
    }

    fn enemy_muzzle(&self, e: &Enemy) -> Vec3 {
        match e.kind {
            EnemyKind::RomulanScout | EnemyKind::RomulanCommander => self.romulan_muzzle(e),
            EnemyKind::Klingon | EnemyKind::GornWarrior => self.humanoid_muzzle(e),
            EnemyKind::Simulant | EnemyKind::Inquisitor => self.rdguard_muzzle(e),
            EnemyKind::Polymorph | EnemyKind::Gelf | EnemyKind::WaxDroid | EnemyKind::Skutter => {
                let rot = Mat4::from_rotation_y(e.yaw);
                e.pos + rot.transform_vector3(vec3(0.0, 0.9, 0.35) * e.scale)
            }
            _ => self.dalek_muzzle(e),
        }
    }

    fn fire_bolt(&mut self, enemy_idx: usize, audio: &Audio) {
        let (kind, pos) = {
            let e = &self.enemies[enemy_idx];
            (e.kind, e.pos)
        };
        let stats = kind_stats(kind);
        self.enemies[enemy_idx].recoil = 1.0;
        let muzzle = self.enemy_muzzle(&self.enemies[enemy_idx]);
        let flash = if kind == EnemyKind::Special {
            Color::new(1.0, 0.55, 0.2, 1.0)
        } else {
            Color::new(0.65, 0.9, 1.0, 1.0)
        };
        self.spawn_burst(muzzle, flash, 5, 1.4, 0.04, 0.0);
        let dist = (pos - self.player.pos).length();
        let decoy_target = self
            .decoy
            .as_ref()
            .filter(|d| d.life > 0.0)
            .map(|d| d.pos + Vec3::Y * 1.0)
            .filter(|p| (*p - muzzle).length() < 18.0);
        if kind == EnemyKind::Heavy {
            // lob a mortar onto the player's last known position
            let g = 9.8;
            let target = decoy_target.unwrap_or_else(|| {
                self.player.pos + vec3(self.player.vx * 0.35, 0.0, self.player.vz * 0.35)
            });
            let t = (dist / 11.0).clamp(0.75, 1.55);
            let mut vel = (target - muzzle) / t;
            vel.y += 0.5 * g * t;
            self.bolts.push(Bolt {
                pos: muzzle,
                vel,
                damage: stats.damage * self.difficulty.damage_mul(),
                color: Color::new(1.0, 0.5, 0.12, 1.0),
                life: 5.0,
                gravity: g,
                aoe: 2.4,
                trek: false,
                trek_faction: None,
            });
            audio.play_scaled(Sfx::DalekShot, att(dist));
            return;
        }
        if kind == EnemyKind::Marksman {
            // Fast, accurate sniper bolt; the telegraph has already shown the
            // line and the lead, so the player can step out of it.
            let e = &self.enemies[enemy_idx];
            let muzzle = self.dalek_muzzle(e);
            let target = self.marksman_target(e);
            let dir = (target - muzzle).normalize_or_zero();
            self.bolts.push(Bolt {
                pos: muzzle,
                vel: dir * stats.proj_speed,
                damage: stats.damage * self.difficulty.damage_mul(),
                color: Color::new(1.0, 0.24, 0.16, 1.0),
                life: 6.0,
                gravity: 0.0,
                aoe: 0.0,
                trek: false,
                trek_faction: None,
            });
            self.spawn_burst(muzzle, Color::new(1.0, 0.4, 0.2, 1.0), 9, 2.2, 0.045, 0.0);
            audio.play_scaled(Sfx::DalekShot, att(dist));
            return;
        }
        let flight = (dist / stats.proj_speed).clamp(0.0, 1.2);
        let target = decoy_target.unwrap_or_else(|| {
            self.player.eye() + vec3(self.player.vx, 0.0, self.player.vz) * flight * 0.65
        });
        let base = (target - muzzle).normalize_or_zero();
        let count = stats.burst;
        for shot in 0..count {
            let spread = if count == 1 {
                self.rng.range(-0.025, 0.025)
            } else {
                (shot as f32 - (count as f32 - 1.0) * 0.5) * 0.06
            };
            let right = base.cross(Vec3::Y).normalize_or_zero();
            let dir = (base + right * spread + Vec3::Y * self.rng.range(-0.012, 0.012)).normalize();
            self.bolts.push(Bolt {
                pos: muzzle,
                vel: dir * stats.proj_speed,
                damage: stats.damage * self.difficulty.damage_mul(),
                color: if kind == EnemyKind::Special {
                    Color::new(1.0, 0.35, 0.08, 1.0)
                } else {
                    Color::new(0.65, 0.9, 1.0, 1.0)
                },
                life: 6.0,
                gravity: 0.0,
                aoe: 0.0,
                trek: false,
                trek_faction: None,
            });
        }
        audio.play_scaled(enemy_attack_sfx(kind), att(dist));
    }

    /// A Klingon, Romulan or Gorn patrol firing on a Dalek. These bolts are
    /// marked as Trek so they damage Daleks and ignore the player.
    fn fire_faction_bolt(&mut self, enemy_idx: usize, target_idx: usize, audio: &Audio) {
        if enemy_idx >= self.enemies.len() || target_idx >= self.enemies.len() {
            return;
        }
        let kind = self.enemies[enemy_idx].kind;
        let stats = kind_stats(kind);
        self.enemies[enemy_idx].recoil = 1.0;
        let muzzle = self.enemy_muzzle(&self.enemies[enemy_idx]);
        self.spawn_burst(muzzle, kind.faction().accent(), 5, 1.4, 0.04, 0.0);
        let target =
            self.enemies[target_idx].pos + vec3(0.0, 0.9 * self.enemies[target_idx].scale, 0.0);
        let d = target - muzzle;
        let dist = d.length();
        let dir = d.normalize_or_zero();
        self.faction_shots += 1;
        self.bolts.push(Bolt {
            pos: muzzle,
            vel: dir * stats.proj_speed * 1.35,
            damage: stats.damage * 1.5,
            color: kind.faction().accent(),
            life: 4.0,
            gravity: 0.0,
            aoe: 0.0,
            trek: true,
            trek_faction: Some(kind.faction()),
        });
        audio.play_scaled(Sfx::DalekShot, att(dist));
    }

    fn marksman_target(&self, e: &Enemy) -> Vec3 {
        let stats = kind_stats(e.kind);
        let dist = (e.pos - self.player.pos).length();
        let flight = (dist / stats.proj_speed).clamp(0.0, 1.2);
        self.player.eye() + vec3(self.player.vx, 0.0, self.player.vz) * flight * 0.4
    }

    fn update_stealth(&mut self, dt: f32, world: &World, audio: &Audio) {
        if !self.stealth {
            return;
        }
        let Some(idx) = self
            .enemies
            .iter()
            .position(|e| e.kind == EnemyKind::Sentinel)
        else {
            return;
        };
        let (pos, mut yaw, scale, hp, max_hp) = {
            let e = &self.enemies[idx];
            (e.pos, e.yaw, e.scale, e.hp, e.max_hp)
        };
        yaw += dt * 0.7;
        self.enemies[idx].yaw = yaw;
        if hp < max_hp * 0.75 {
            self.trigger_stealth_alarm(audio);
            return;
        }
        let eye = pos + vec3(0.0, 1.15 * scale, 0.0);
        let player_eye = self.player.eye();
        let to = player_eye - eye;
        let dist = to.length();
        let flat = vec3(to.x, 0.0, to.z).normalize_or_zero();
        let fwd = vec3(yaw.sin(), 0.0, yaw.cos());
        let in_cone = dist < 18.0 && flat.dot(fwd) > 40.0f32.to_radians().cos();
        let seen = self.player.alive && in_cone && world.line_of_sight(eye, player_eye);
        if self.stealth_safe {
            self.stealth_detection = 0.0;
        } else if seen {
            let rate = (1.7 - (dist / 18.0) * 0.9).max(0.6);
            self.stealth_detection = (self.stealth_detection + dt * rate).min(100.0);
        } else {
            self.stealth_detection = (self.stealth_detection - dt * 0.45).max(0.0);
        }
        if self.stealth_detection >= 100.0 {
            self.trigger_stealth_alarm(audio);
        }
    }

    fn trigger_stealth_alarm(&mut self, audio: &Audio) {
        if !self.stealth {
            return;
        }
        self.stealth = false;
        self.stealth_detection = 100.0;
        self.objective = None;
        self.mission = Some(MissionKind::Survive);
        self.spawn_queue = vec![
            EnemyKind::Drone,
            EnemyKind::Drone,
            EnemyKind::Recon,
            EnemyKind::Silver,
        ];
        self.spawn_timer = 0.3;
        self.wave_active = true;
        self.push_toast("ALARM // DALEKS INBOUND");
        audio.play(Sfx::Klaxon);
    }

    fn update_bolts(&mut self, dt: f32, world: &World, audio: &Audio) {
        let mut damage_total = 0.0f32;
        let mut faction_kills: Vec<usize> = Vec::new();
        let mut i = 0;
        let player_center = self.player.pos + vec3(0.0, 0.95, 0.0);
        let player_head = self.player.pos + vec3(0.0, 1.55, 0.0);
        while i < self.bolts.len() {
            let (
                remove,
                end_pos,
                damage,
                aoe,
                color,
                prev,
                faction_hit,
                bolt_damage,
                faction_source,
            ) = {
                let b = &mut self.bolts[i];
                let prev = b.pos;
                b.vel.y -= b.gravity * dt;
                b.pos += b.vel * dt;
                b.life -= dt;
                let mut remove = b.life <= 0.0;
                let mut blocked = false;
                if b.pos.x.abs() > world.half_x + 0.1
                    || b.pos.z.abs() > world.half_z + 0.1
                    || b.pos.y < -0.1
                    || b.pos.y > world.wall_h + 0.1
                {
                    remove = true;
                    blocked = true;
                }
                if !remove {
                    for a in &world.obstacles {
                        if b.pos.x > a.min.x
                            && b.pos.x < a.max.x
                            && b.pos.z > a.min.z
                            && b.pos.z < a.max.z
                            && b.pos.y > a.min.y
                            && b.pos.y < a.max.y
                        {
                            remove = true;
                            blocked = true;
                            break;
                        }
                    }
                }
                if b.gravity > 0.0 && b.pos.y <= 0.06 {
                    remove = true;
                    blocked = true;
                    b.pos.y = 0.06;
                }
                let mut faction_hit = None;
                if !remove && b.trek {
                    let seg = b.pos - prev;
                    let seg_len = seg.length();
                    if seg_len > 1e-5 {
                        let dir = seg / seg_len;
                        for (j, e) in self.enemies.iter().enumerate() {
                            if e.kind.faction() != Faction::Dalek || e.spawn_t < 0.4 {
                                continue;
                            }
                            let center = e.pos + vec3(0.0, 0.9 * e.scale, 0.0);
                            if ray_sphere(prev, dir, center, 0.70 * e.scale)
                                .map_or(false, |t| t <= seg_len)
                            {
                                faction_hit = Some(j);
                                remove = true;
                                break;
                            }
                        }
                    }
                }
                let mut damage = 0.0;
                if !b.trek && b.aoe > 0.0 {
                    if self.player.alive && (blocked || b.life <= 0.0) {
                        let d = (b.pos - player_center).length();
                        if d < b.aoe {
                            damage = b.damage * (1.0 - d / b.aoe).max(0.35);
                        }
                    } else if self.player.alive
                        && b.vel.y < 0.0
                        && (b.pos - player_center).length() < 0.8
                    {
                        // airburst on a direct pass
                        remove = true;
                        damage = b.damage;
                    }
                } else if !b.trek && !remove && self.player.alive {
                    let seg = b.pos - prev;
                    let seg_len = seg.length();
                    if seg_len > 1e-5 {
                        let dir = seg / seg_len;
                        let body_hit =
                            ray_sphere(prev, dir, player_center, 0.55).filter(|t| *t <= seg_len);
                        let head_hit =
                            ray_sphere(prev, dir, player_head, 0.36).filter(|t| *t <= seg_len);
                        if body_hit.is_some() || head_hit.is_some() {
                            damage = b.damage;
                            remove = true;
                        }
                    }
                }
                (
                    remove,
                    b.pos,
                    damage,
                    b.aoe,
                    b.color,
                    prev,
                    faction_hit,
                    b.damage,
                    b.trek_faction,
                )
            };
            let mut remove = remove;
            let mut damage = damage;
            if let Some(j) = faction_hit {
                if j < self.enemies.len() {
                    self.enemies[j].hp -= bolt_damage;
                    self.enemies[j].hit_flash = 0.12;
                    self.spawn_burst(end_pos, color, 8, 1.6, 0.05, 0.0);
                    if self.enemies[j].hp <= 0.0 {
                        if let Some(f) = faction_source {
                            self.add_favor(f, 2.0);
                        }
                        faction_kills.push(j);
                    }
                }
                damage = 0.0;
            }
            let mut absorbed = false;
            // Tribbles are small furry flak: a passing plasma bolt pops one
            // instead of reaching the player. Mortar rounds still explode.
            if !remove && aoe <= 0.0 {
                if let Some(pos) = self.tribbles.absorb_bolt(prev, end_pos) {
                    remove = true;
                    absorbed = true;
                    damage = 0.0;
                    self.spawn_burst(
                        pos + Vec3::Y * 0.2,
                        Color::new(0.82, 0.7, 0.52, 1.0),
                        12,
                        2.0,
                        0.055,
                        2.2,
                    );
                    audio.play_scaled(Sfx::Tribble, 0.35);
                }
            }
            if remove {
                if absorbed {
                    // The fluff burst above is the whole show.
                } else if faction_hit.is_some() {
                    // The faction impact burst is already on screen.
                } else if aoe > 0.0 {
                    self.spawn_burst(end_pos, color, 26, 5.0, 0.14, 4.0);
                    self.spawn_burst(
                        end_pos + Vec3::Y * 0.4,
                        Color::new(0.3, 0.3, 0.32, 1.0),
                        10,
                        2.0,
                        0.28,
                        -0.3,
                    );
                    self.shake = (self.shake + 0.10).min(0.4);
                } else {
                    self.spawn_burst(end_pos, Color::new(0.7, 0.9, 1.0, 1.0), 6, 2.4, 0.07, 3.0);
                }
                self.bolts.swap_remove(i);
                damage_total += damage;
            } else {
                i += 1;
            }
        }
        faction_kills.sort_unstable();
        faction_kills.dedup();
        for idx in faction_kills.into_iter().rev() {
            self.kill_enemy_uncredited(idx, audio);
        }
        if damage_total > 0.0 {
            self.damage_player(damage_total, audio);
        }
    }

    fn update_ricochets(&mut self, dt: f32, world: &World) {
        let mut bounce_sites: Vec<Vec3> = Vec::new();
        let mut i = 0;
        while i < self.ricochets.len() {
            let dead;
            {
                let r = &mut self.ricochets[i];
                r.vel.y -= 12.0 * dt;
                r.pos += r.vel * dt;
                r.life -= dt;
                dead = r.life <= 0.0 || r.vel.length_squared() < 0.5;
                if r.pos.y < 0.04 {
                    r.pos.y = 0.04;
                    r.vel.y = r.vel.y.abs() * 0.38;
                    r.vel.x *= 0.62;
                    r.vel.z *= 0.62;
                    r.life = r.life.min(0.16);
                    bounce_sites.push(r.pos);
                }
                let lim_x = world.half_x - 0.05;
                if r.pos.x > lim_x {
                    r.pos.x = lim_x;
                    r.vel.x = -r.vel.x.abs() * 0.45;
                } else if r.pos.x < -lim_x {
                    r.pos.x = -lim_x;
                    r.vel.x = r.vel.x.abs() * 0.45;
                }
                let lim_z = world.half_z - 0.05;
                if r.pos.z > lim_z {
                    r.pos.z = lim_z;
                    r.vel.z = -r.vel.z.abs() * 0.45;
                } else if r.pos.z < -lim_z {
                    r.pos.z = -lim_z;
                    r.vel.z = r.vel.z.abs() * 0.45;
                }
            }
            if dead {
                self.ricochets.swap_remove(i);
            } else {
                i += 1;
            }
        }
        for site in bounce_sites {
            self.spawn_burst(site, Color::new(1.0, 0.78, 0.4, 1.0), 4, 1.9, 0.032, 3.0);
        }
    }

    fn update_pickups(&mut self, dt: f32, audio: &Audio) {
        let mut i = 0;
        while i < self.pickups.len() {
            self.pickups[i].t += dt;
            let d = self.pickups[i].pos - self.player.pos;
            let salvage = self.pickups[i].salvage;
            let fuse = self.pickups[i].fuse;
            if (d.x * d.x + d.z * d.z).sqrt() < 1.2 && self.player.alive {
                let pos = self.pickups[i].pos;
                if fuse {
                    self.pickups.swap_remove(i);
                    self.score += 100;
                    self.spawn_burst(
                        pos + vec3(0.0, 0.4, 0.0),
                        Color::new(0.35, 0.95, 1.0, 1.0),
                        22,
                        2.8,
                        0.08,
                        1.0,
                    );
                    let mut count = 0;
                    if let Some(ch) = &mut self.channel01 {
                        ch.fuses_collected = (ch.fuses_collected + 1).min(3);
                        count = ch.fuses_collected;
                    }
                    self.push_toast(format!("DECODER FUSE {count}/3 RECOVERED"));
                    self.push_toast(match count {
                        1 => "HOLLY: ONE DOWN. TRY NOT TO LOSE IT.",
                        2 => "HOLLY: TWO. THE SHIP IS STILL HUMMING.",
                        _ => "HOLLY: ALL THREE. BACK TO THE DRIVE ROOM.",
                    });
                    self.shake = (self.shake + 0.08).min(0.3);
                    audio.play(Sfx::Pickup);
                } else if salvage || self.player.health < self.player.max_health {
                    if salvage {
                        self.score += 150;
                        self.spawn_burst(
                            pos + vec3(0.0, 0.4, 0.0),
                            Color::new(1.0, 0.8, 0.3, 1.0),
                            20,
                            2.6,
                            0.08,
                            1.0,
                        );
                        self.pickups.swap_remove(i);
                        self.push_toast("STARFLEET SALVAGE +150");
                    } else {
                        self.player.health =
                            (self.player.health + 28.0).min(self.player.max_health);
                        self.spawn_burst(
                            pos + vec3(0.0, 0.4, 0.0),
                            Color::new(0.4, 1.0, 0.55, 1.0),
                            18,
                            2.5,
                            0.09,
                            1.0,
                        );
                        self.pickups.swap_remove(i);
                        self.push_toast("HULL PATCH +28");
                    }
                    audio.play(Sfx::Pickup);
                } else {
                    i += 1;
                }
            } else {
                i += 1;
            }
        }
    }

    fn update_tribbles(&mut self, dt: f32, world: &World, audio: &Audio) {
        if self.wave < 2 {
            return;
        }
        if self.wave_active && self.tribble_wave != self.wave {
            self.tribble_wave = self.wave;
            let count = match self.wave {
                2 | 4 => 2,
                3 => 4,
                5 => 2,
                _ => 0,
            };
            if count > 0 {
                let spawned =
                    self.tribbles
                        .spawn_tide(world, self.player.pos, &mut self.rng, count);
                if self.wave == 3 && spawned > 0 {
                    self.push_toast("TRIBBLE INFESTATION // THEY'RE MULTIPLYING");
                    audio.play_scaled(Sfx::Tribble, 1.0);
                }
            }
        }

        let events = self
            .tribbles
            .update(dt, world, self.player.pos, &mut self.rng);
        for ev in events {
            match ev {
                TribbleEvent::Petted(pos) => {
                    self.score += 10;
                    self.combo = (self.combo + 0.02).min(5.0);
                    self.spawn_burst(
                        pos + Vec3::Y * 0.2,
                        Color::new(1.0, 0.86, 0.62, 1.0),
                        8,
                        1.2,
                        0.035,
                        1.0,
                    );
                    self.push_toast("TRIBBLE PURR // +10");
                    audio.play_scaled(Sfx::Tribble, 1.0);
                }
                TribbleEvent::Popped(pos) => {
                    self.spawn_burst(
                        pos + Vec3::Y * 0.22,
                        Color::new(0.82, 0.7, 0.52, 1.0),
                        16,
                        2.2,
                        0.06,
                        2.5,
                    );
                    self.push_toast("TRIBBLE DOWN // THAT WAS FLUFFY");
                }
                TribbleEvent::Coo(_) => {
                    audio.play_scaled(Sfx::Tribble, 0.45);
                }
                TribbleEvent::Spawned(pos) | TribbleEvent::Bred(pos) => {
                    self.spawn_burst(
                        pos + Vec3::Y * 0.18,
                        Color::new(0.9, 0.8, 0.6, 0.8),
                        4,
                        0.8,
                        0.03,
                        0.6,
                    );
                }
            }
        }
    }

    fn update_spawning(&mut self, dt: f32, world: &World, audio: &Audio) {
        // Channel 01 owns its own fuse/install/boss spawn pressure.
        if self.channel01.is_some() || !self.wave_active {
            return;
        }
        if self.spawn_queue.is_empty() {
            let reinforce = self.objective.as_ref().map_or(false, |o| {
                o.active && o.remaining() > 8.0 && self.enemies.len() < 3
            });
            if reinforce {
                let kind = if self.rng.chance(0.4) {
                    EnemyKind::Recon
                } else {
                    EnemyKind::Drone
                };
                self.spawn_queue.push(kind);
                self.spawn_queue.push(EnemyKind::Drone);
            } else {
                return;
            }
        }
        let active_limit = 4 + (self.wave / 3) as usize;
        if self.enemies.len() >= active_limit.min(6) {
            return;
        }
        self.spawn_timer -= dt;
        if self.spawn_timer > 0.0 {
            return;
        }
        self.spawn_timer = if self.wave >= 4 { 0.85 } else { 1.15 };
        let kind = self.spawn_queue.remove(0);
        let spawn = world.spawn_position(&mut self.rng, self.player.pos);
        self.spawn_enemy_at(kind, spawn, audio);
    }

    fn spawn_enemy_at(&mut self, kind: EnemyKind, spawn: Vec3, audio: &Audio) {
        let stats = kind_stats(kind);
        let hp = stats.hp * self.difficulty.hp_mul();
        self.enemies.push(Enemy {
            kind,
            pos: spawn,
            yaw: 0.0,
            hp,
            max_hp: hp,
            fire_timer: self.rng.range(1.2, 2.6),
            windup: 0.0,
            spawn_t: 0.0,
            phase: self.rng.range(0.0, 10.0),
            hit_flash: 0.0,
            shield_flash: 0.0,
            scale: stats.scale,
            strafe_dir: self.rng.sign(),
            walk_phase: self.rng.range(0.0, std::f32::consts::TAU),
            move_amt: 0.0,
            aim_amt: 0.0,
            recoil: 0.0,
            lean: 0.0,
        });
        let dist = (spawn - self.player.pos).length();
        audio.play_scaled(Sfx::Spawn, att(dist));
        self.spawn_burst(
            spawn + vec3(0.0, 1.0, 0.0),
            Color::new(0.4, 0.75, 1.0, 1.0),
            22,
            3.0,
            0.12,
            0.0,
        );
        if kind == EnemyKind::Supreme {
            self.boss_alive = true;
            audio.play(Sfx::DalekVoice);
            self.push_toast("WARNING: SUPREME DALEK DETECTED");
        } else if kind == EnemyKind::Inquisitor {
            self.boss_alive = true;
            audio.play(Sfx::DalekVoice);
            self.push_toast("WARNING: THE INQUISITOR");
        }
        if !self.intro_seen[kind.index()] {
            let intro = match kind {
                EnemyKind::Sentinel => Some("SENTINEL DALEK // FLANK ITS SHIELD"),
                EnemyKind::Marksman => Some("MARKSMAN DALEK // WATCH THE LASER"),
                EnemyKind::Klingon => Some(if self.faction_hostile(Faction::Klingon) {
                    "KLINGON PATROL // HOSTILE"
                } else if self.faction_truce(Faction::Klingon) {
                    "KLINGON PATROL // TRUCE"
                } else {
                    "KLINGON PATROL // HOLD YOUR FIRE"
                }),
                EnemyKind::RomulanScout | EnemyKind::RomulanCommander => {
                    Some(if self.faction_hostile(Faction::Romulan) {
                        "ROMULAN PATROL // HOSTILE"
                    } else if self.faction_truce(Faction::Romulan) {
                        "ROMULAN PATROL // TRUCE"
                    } else {
                        "ROMULAN PATROL // CLOAK SIGNATURE"
                    })
                }
                EnemyKind::GornWarrior => Some(if self.faction_hostile(Faction::Gorn) {
                    "GORN WARRIOR // HOSTILE"
                } else if self.faction_truce(Faction::Gorn) {
                    "GORN WARRIOR // TRUCE"
                } else {
                    "GORN WARRIOR // HEAVY CONTACT"
                }),
                EnemyKind::Polymorph => Some("POLYMORPH // PURPLE MIMIC // IT'S WEARING A CRATE"),
                EnemyKind::Simulant => Some("SIMULANT MERCENARY // HEAVY CONTACT"),
                EnemyKind::Gelf => Some("GELF // ACID CONTACT"),
                EnemyKind::WaxDroid => Some("WAX DROID // MELT IT"),
                EnemyKind::Skutter => Some("ROGUE SKUTTER // MAINTENANCE SWARM"),
                EnemyKind::Inquisitor => Some("THE INQUISITOR // JUDGEMENT DAY"),
                _ => None,
            };
            if let Some(text) = intro {
                self.intro_seen[kind.index()] = true;
                self.push_toast(text);
            }
        }
    }

    fn damage_player(&mut self, amount: f32, audio: &Audio) {
        if self.showcase || !self.player.alive {
            return;
        }
        if std::env::var("RD_AUTOPLAY_GOD").is_ok() {
            return;
        }
        let amount = amount * (1.0 - self.loadout.resist);
        self.player.health = (self.player.health - amount).max(0.0);
        self.player.damage_flash = (self.player.damage_flash + amount * 0.035).min(1.0);
        self.shake = (self.shake + amount * 0.008).min(0.3);
        self.combo = (self.combo - 0.4).max(1.0);
        audio.play_scaled(Sfx::Hurt, 0.8);
        if self.player.health <= 0.0 {
            self.player.alive = false;
            audio.play(Sfx::DalekVoice);
        }
    }

    fn update_particles(&mut self, dt: f32) {
        for p in &mut self.particles {
            p.life -= dt;
            p.vel.y -= p.gravity * dt;
            let drag = (1.0 - p.drag * dt).clamp(0.0, 1.0);
            p.vel *= drag;
            p.pos += p.vel * dt;
        }
        self.particles.retain(|p| p.life > 0.0);
    }

    fn spawn_burst(
        &mut self,
        pos: Vec3,
        color: Color,
        count: usize,
        speed: f32,
        size: f32,
        gravity: f32,
    ) {
        for _ in 0..count {
            let dir = vec3(
                self.rng.range(-1.0, 1.0),
                self.rng.range(-0.35, 1.0),
                self.rng.range(-1.0, 1.0),
            )
            .normalize_or_zero();
            let s = speed * self.rng.range(0.25, 1.0);
            let life = self.rng.range(0.35, 1.0);
            self.particles.push(Particle {
                pos,
                vel: dir * s,
                life,
                max_life: life,
                size: size * self.rng.range(0.5, 1.4),
                color,
                gravity,
                drag: 1.8,
            });
        }
    }

    fn update_aim(&mut self, world: &World) {
        self.aim_enemy = false;
        self.aim_head = false;
        if !self.player.alive {
            return;
        }
        let origin = self.player.eye();
        let dir = self.player.forward();
        let wall_t = world.raycast(origin, dir, 70.0);
        for e in &self.enemies {
            if e.spawn_t < 0.55 {
                continue;
            }
            let spheres = enemy_hit_spheres(e);
            if let Some(t) = ray_sphere(origin, dir, spheres.body, spheres.body_radius) {
                if t < wall_t {
                    self.aim_enemy = true;
                }
            }
            if let Some(t) = ray_sphere(origin, dir, spheres.head, spheres.head_radius) {
                if t < wall_t {
                    self.aim_enemy = true;
                    self.aim_head = true;
                }
            }
        }
    }

    fn push_toast(&mut self, text: impl Into<String>) {
        self.toasts.push(Toast {
            text: text.into(),
            life: 3.8,
        });
        if self.toasts.len() > 4 {
            self.toasts.remove(0);
        }
    }

    pub fn camera(&self) -> Camera3D {
        let eye = self.player.eye() + self.shake_offset;
        let f = self.player.forward();
        Camera3D {
            position: eye,
            target: eye + f,
            up: Vec3::Y,
            fovy: 74.0f32.to_radians(),
            z_near: 0.035,
            z_far: 140.0,
            ..Default::default()
        }
    }

    pub fn gun_transform(&self) -> Mat4 {
        let p = &self.player;
        let f = p.forward();
        let r = f.cross(Vec3::Y).normalize_or_zero();
        let u = r.cross(f);
        let eye = p.eye();
        let bob_x = (p.bob_phase).sin() * 0.006 * p.bob_amp;
        let bob_y = (p.bob_phase * 2.0).cos() * 0.005 * p.bob_amp;
        let recoil = p.recoil;
        let offset = self.weapon.view_offset();
        let pos = eye
            + r * (offset.x + bob_x)
            + u * (offset.y + bob_y)
            + f * (offset.z - recoil * self.weapon.recoil_kick());
        let rot = Mat4::from_cols(
            r.extend(0.0),
            u.extend(0.0),
            (-f).extend(0.0),
            vec4(0.0, 0.0, 0.0, 1.0),
        );
        let local = Mat4::from_rotation_y(-0.035)
            * Mat4::from_rotation_x(recoil * 0.10)
            * Mat4::from_rotation_z(0.025)
            * Mat4::from_scale(Vec3::splat(self.weapon.view_scale()));
        Mat4::from_translation(pos) * rot * local
    }

    pub fn muzzle_position(&self) -> Vec3 {
        self.gun_transform()
            .transform_point3(self.weapon.muzzle_offset())
    }

    fn look_at_player(&self, e: &Enemy, eye_height: f32) -> (f32, f32) {
        let head = e.pos + vec3(0.0, eye_height * e.scale, 0.0);
        let to = self.player.eye() - head;
        let yaw = wrap_angle(to.x.atan2(to.z) - e.yaw);
        let pitch = (to.y / to.length().max(0.001)).atan();
        (yaw, pitch)
    }

    fn romulan_anim(&self, e: &Enemy) -> romulan::Anim {
        let (look_yaw, look_pitch) = self.look_at_player(e, 1.55);
        romulan::Anim {
            walk_phase: e.walk_phase,
            move_amt: e.move_amt,
            aim: e.aim_amt,
            recoil: e.recoil,
            hit: e.hit_flash.min(1.0),
            lean: e.lean,
            look_yaw,
            look_pitch,
            time: self.time,
            phase: e.phase,
        }
    }

    fn romulan_bob(&self, e: &Enemy) -> f32 {
        let stride = (e.walk_phase * 2.0).sin().abs() * 0.020 * e.move_amt;
        let idle = (self.time * 2.3 + e.phase).sin() * 0.012 * (1.0 - 0.5 * e.move_amt);
        idle + stride
    }

    fn romulan_rig(&self, e: &Enemy) -> romulan::Rig {
        let scale_anim = smoothstep(0.0, 0.65, e.spawn_t);
        let base = romulan::base(e.pos, e.yaw, e.scale * scale_anim, self.romulan_bob(e));
        let pose = romulan::pose(&self.romulan_anim(e));
        romulan::Rig::new(base, &pose)
    }

    fn romulan_muzzle(&self, e: &Enemy) -> Vec3 {
        self.romulan_rig(e).muzzle()
    }

    fn dalek_spec(e: &Enemy) -> dalek::Spec {
        match e.kind {
            EnemyKind::Drone
            | EnemyKind::Silver
            | EnemyKind::Special
            | EnemyKind::Supreme
            | EnemyKind::Recon
            | EnemyKind::Heavy
            | EnemyKind::Sentinel
            | EnemyKind::Marksman => dalek::SPECS[e.kind.index()],
            _ => dalek::SPECS[0],
        }
    }

    fn dalek_anim(&self, e: &Enemy) -> dalek::Anim {
        let (look_yaw, look_pitch) = self.look_at_player(e, 1.42);
        dalek::Anim {
            walk_phase: e.walk_phase,
            move_amt: e.move_amt,
            aim: e.aim_amt,
            recoil: e.recoil,
            hit: e.hit_flash.min(1.0),
            lean: e.lean,
            look_yaw,
            look_pitch,
            time: self.time,
            phase: e.phase,
        }
    }

    fn dalek_hover(&self, e: &Enemy) -> f32 {
        let idle = (self.time * 2.1 + e.phase).sin() * 0.010;
        let stride = (e.walk_phase * 2.0).sin().abs() * 0.012 * e.move_amt;
        0.006 + idle + stride
    }

    fn dalek_rig(&self, e: &Enemy) -> dalek::Rig {
        let scale_anim = smoothstep(0.0, 0.65, e.spawn_t);
        let root = dalek::base(e.pos, e.yaw, e.scale * scale_anim, self.dalek_hover(e));
        dalek::Rig::new(root, &dalek::pose(&self.dalek_anim(e)), Self::dalek_spec(e))
    }

    fn dalek_muzzle(&self, e: &Enemy) -> Vec3 {
        self.dalek_rig(e).muzzle()
    }

    fn humanoid_spec(kind: EnemyKind) -> humanoid::Spec {
        match kind {
            EnemyKind::Klingon => humanoid::KLINGON,
            EnemyKind::GornWarrior => humanoid::GORN,
            _ => humanoid::GORN,
        }
    }

    fn humanoid_anim(&self, e: &Enemy) -> humanoid::Anim {
        let eye = if e.kind == EnemyKind::GornWarrior {
            1.88
        } else {
            1.58
        };
        let (look_yaw, look_pitch) = self.look_at_player(e, eye);
        humanoid::Anim {
            walk_phase: e.walk_phase,
            move_amt: e.move_amt,
            aim: e.aim_amt,
            recoil: e.recoil,
            hit: e.hit_flash.min(1.0),
            lean: e.lean,
            look_yaw,
            look_pitch,
            time: self.time,
            phase: e.phase,
        }
    }

    fn humanoid_bob(&self, e: &Enemy) -> f32 {
        let stride = (e.walk_phase * 2.0).sin().abs() * 0.022 * e.move_amt * e.scale;
        let idle = (self.time * 2.2 + e.phase).sin() * 0.012 * e.scale * (1.0 - 0.5 * e.move_amt);
        idle + stride
    }

    fn humanoid_rig(&self, e: &Enemy) -> humanoid::Rig {
        let scale_anim = smoothstep(0.0, 0.65, e.spawn_t);
        let root = humanoid::base(e.pos, e.yaw, e.scale * scale_anim, self.humanoid_bob(e));
        let pose = humanoid::pose(&self.humanoid_anim(e));
        humanoid::Rig::new(root, &pose, Self::humanoid_spec(e.kind))
    }

    fn humanoid_muzzle(&self, e: &Enemy) -> Vec3 {
        self.humanoid_rig(e).muzzle()
    }

    fn rdguard_spec(kind: EnemyKind) -> crate::rdguard::Spec {
        match kind {
            EnemyKind::Inquisitor => crate::rdguard::INQUISITOR,
            _ => crate::rdguard::SIMULANT,
        }
    }

    fn rdguard_anim(&self, e: &Enemy) -> crate::rdguard::Anim {
        let eye = if e.kind == EnemyKind::Inquisitor {
            2.10
        } else {
            1.55
        };
        let (look_yaw, look_pitch) = self.look_at_player(e, eye);
        crate::rdguard::Anim {
            walk_phase: e.walk_phase,
            move_amt: e.move_amt,
            aim: e.aim_amt,
            recoil: e.recoil,
            lean: e.lean,
            look_yaw,
            look_pitch,
        }
    }

    fn rdguard_bob(&self, e: &Enemy) -> f32 {
        let stride = (e.walk_phase * 2.0).sin().abs() * 0.024 * e.move_amt * e.scale;
        let idle = (self.time * 2.2 + e.phase).sin() * 0.012 * e.scale * (1.0 - 0.5 * e.move_amt);
        idle + stride
    }

    fn rdguard_rig(&self, e: &Enemy) -> crate::rdguard::Rig {
        let scale_anim = smoothstep(0.0, 0.65, e.spawn_t);
        let root = crate::rdguard::base(e.pos, e.yaw, e.scale * scale_anim, self.rdguard_bob(e));
        crate::rdguard::Rig::new(root, Self::rdguard_spec(e.kind), self.rdguard_anim(e))
    }

    fn rdguard_muzzle(&self, e: &Enemy) -> Vec3 {
        self.rdguard_rig(e).muzzle()
    }

    pub fn draw_world(&self, assets: &Assets, world: &World) {
        let cam = self.camera();
        let view_dir = (cam.target - cam.position).normalize_or_zero();
        for e in &self.enemies {
            let scale_anim = smoothstep(0.0, 0.65, e.spawn_t);
            if scale_anim <= 0.001 {
                continue;
            }
            // Skip models well behind the camera; they would only burn CPU
            // transforming vertices.
            if (e.pos - cam.position).dot(view_dir) < -2.2 * e.scale {
                continue;
            }
            let tint = if e.shield_flash > 0.0 {
                Color::new(1.2, 2.4, 2.8, 1.0)
            } else if e.hit_flash > 0.0 {
                Color::new(2.2, 2.2, 2.0, 1.0)
            } else {
                WHITE
            };
            let cam_dist = (e.pos - cam.position).length();
            if matches!(
                e.kind,
                EnemyKind::RomulanScout | EnemyKind::RomulanCommander
            ) {
                let rig = self.romulan_rig(e);
                let parts = if self.showcase || cam_dist <= 7.5 {
                    &assets.romulan_hd
                } else {
                    &assets.romulan_lod
                };
                let model = match e.kind {
                    EnemyKind::RomulanCommander => &parts[1],
                    _ => &parts[0],
                };
                let draws: Vec<(&Mesh, Mat4)> = model
                    .parts
                    .iter()
                    .map(|(part, mesh)| (mesh, rig.part(*part)))
                    .collect();
                gfx::draw_model_parts(&draws, tint);
                continue;
            }
            if e.kind.faction() == Faction::Dalek {
                let idx = e.kind.index();
                let near = match e.kind {
                    EnemyKind::Supreme => 26.0,
                    EnemyKind::Heavy | EnemyKind::Sentinel => 12.0,
                    _ => 9.5,
                };
                if self.showcase || cam_dist <= near {
                    let rig = self.dalek_rig(e);
                    let model = &assets.daleks_hd[idx];
                    let draws: Vec<(&Mesh, Mat4)> = model
                        .parts
                        .iter()
                        .map(|(part, mesh)| (mesh, rig.part(*part)))
                        .collect();
                    gfx::draw_model_parts(&draws, tint);
                } else {
                    let bob = (self.time * 2.3 + e.phase).sin() * 0.012;
                    let model = Mat4::from_translation(e.pos + vec3(0.0, bob, 0.0))
                        * Mat4::from_rotation_y(e.yaw)
                        * Mat4::from_scale(Vec3::splat(e.scale * scale_anim));
                    gfx::draw_model(&assets.enemy_lod[idx], model, tint);
                }
                continue;
            }
            if matches!(e.kind, EnemyKind::Simulant | EnemyKind::Inquisitor) {
                let idx = if e.kind == EnemyKind::Inquisitor {
                    1
                } else {
                    0
                };
                let rig = self.rdguard_rig(e);
                let near = if e.kind == EnemyKind::Inquisitor {
                    20.0
                } else {
                    9.0
                };
                let model = if self.showcase || cam_dist <= near {
                    &assets.rd_guards_hd[idx]
                } else {
                    &assets.rd_guards_lod[idx]
                };
                let draws: Vec<(&Mesh, Mat4)> = model
                    .parts
                    .iter()
                    .map(|(part, mesh)| (mesh, rig.part(*part)))
                    .collect();
                gfx::draw_model_parts(&draws, tint);
                continue;
            }
            if e.kind.faction() == Faction::RedDwarf {
                let idx = e.kind.index().saturating_sub(12).min(5);
                let bob = (self.time * 2.4 + e.phase).sin() * 0.015;
                let model = Mat4::from_translation(e.pos + vec3(0.0, bob, 0.0))
                    * Mat4::from_rotation_y(e.yaw)
                    * Mat4::from_scale(Vec3::splat(e.scale * scale_anim));
                let mesh = if self.showcase || cam_dist <= 6.5 {
                    &assets.rd_enemies_hd[idx]
                } else {
                    &assets.rd_enemies_lod[idx]
                };
                gfx::draw_model(mesh, model, tint);
                continue;
            }
            if matches!(e.kind, EnemyKind::Klingon | EnemyKind::GornWarrior) {
                let rig = self.humanoid_rig(e);
                let near = if e.kind == EnemyKind::GornWarrior {
                    12.0
                } else {
                    9.5
                };
                let hd = self.showcase || cam_dist <= near;
                let model = match e.kind {
                    EnemyKind::Klingon => {
                        if hd {
                            &assets.klingon_hd
                        } else {
                            &assets.klingon_lod
                        }
                    }
                    _ => {
                        if hd {
                            &assets.gorn_hd
                        } else {
                            &assets.gorn_lod
                        }
                    }
                };
                let draws: Vec<(&Mesh, Mat4)> = model
                    .parts
                    .iter()
                    .map(|(part, mesh)| (mesh, rig.part(*part)))
                    .collect();
                gfx::draw_model_parts(&draws, tint);
                continue;
            }
            let bob = (self.time * 2.3 + e.phase).sin() * 0.012;
            let model = Mat4::from_translation(e.pos + vec3(0.0, bob, 0.0))
                * Mat4::from_rotation_y(e.yaw)
                * Mat4::from_scale(Vec3::splat(e.scale * scale_anim));
            let idx = e.kind.index();
            let near = match e.kind {
                EnemyKind::Supreme => 26.0,
                EnemyKind::Heavy | EnemyKind::Sentinel => 12.0,
                _ => 9.5,
            };
            let mesh = if self.showcase || cam_dist <= near {
                &assets.enemies[idx]
            } else {
                &assets.enemy_lod[idx]
            };
            gfx::draw_model(mesh, model, tint);
        }

        for c in &world.crates {
            let center = c.pos + vec3(0.0, c.size.y * 0.5, 0.0);
            if (center - cam.position).dot(view_dir) < -2.0 {
                continue;
            }
            let d = (center - cam.position).length();
            let idx = c.model as usize % 3;
            let mesh = if d < 10.0 {
                &assets.crates_hd[idx]
            } else {
                &assets.crates_lod[idx]
            };
            let model = Mat4::from_translation(c.pos) * Mat4::from_scale(c.size);
            gfx::draw_model_baked(mesh, model);
        }

        // Marksman laser sight: a thin red telegraph line that tracks the
        // player for the full 1.2 s wind-up.
        for e in &self.enemies {
            if e.kind != EnemyKind::Marksman || e.windup <= 0.0 || e.spawn_t < 0.65 {
                continue;
            }
            let target = self.marksman_target(e);
            let muzzle = self.dalek_muzzle(e);
            let pulse = 0.55 + 0.35 * (self.time * 22.0).sin().abs();
            let mut mb = MeshBuilder::new();
            mb.cylinder_between(
                muzzle,
                target,
                0.010,
                5,
                Color::new(1.0, 0.08, 0.05, 0.16 * pulse),
                true,
            );
            mb.cylinder_between(
                muzzle,
                target,
                0.0035,
                4,
                Color::new(1.0, 0.30, 0.20, 0.70 * pulse),
                true,
            );
            let mesh = mb.dynamic_mesh(None);
            draw_mesh(&mesh);
        }

        for p in &self.pickups {
            let bob = (self.time * 2.0 + p.t).sin() * 0.05;
            let model = Mat4::from_translation(p.pos + vec3(0.0, 0.22 + bob, 0.0))
                * Mat4::from_rotation_y(self.time * 1.8 + p.t * 2.0)
                * Mat4::from_scale(Vec3::splat(1.0));
            let (mesh, tint) = if p.fuse {
                (&assets.fuse, Color::new(0.5, 1.0, 1.0, 1.0))
            } else if p.salvage {
                (&assets.salvage, WHITE)
            } else {
                (&assets.medkit, WHITE)
            };
            gfx::draw_model(mesh, model, tint);
        }

        if self.salvage_active {
            for pos in &self.salvage_crates {
                let bob = (self.time * 2.0 + pos.x * 1.7).sin() * 0.05;
                let model = Mat4::from_translation(*pos + vec3(0.0, 0.22 + bob, 0.0))
                    * Mat4::from_rotation_y(self.time * 1.3 + pos.z)
                    * Mat4::from_scale(Vec3::splat(1.0));
                gfx::draw_model(&assets.salvage, model, WHITE);
            }
        }

        self.tribbles.draw(self.time, cam.position);

        if let Some(d) = &self.decoy {
            let flicker = 0.78 + (self.time * 31.0).sin() * 0.14;
            let bob = (self.time * 4.0).sin() * 0.01;
            let model = Mat4::from_translation(d.pos + vec3(0.0, 0.03 + bob, 0.0))
                * Mat4::from_rotation_y(self.player.yaw)
                * Mat4::from_scale(Vec3::splat(1.0));
            gfx::draw_model(
                &assets.rimmer_decoy,
                model,
                Color::new(flicker, 1.0, 1.0, 0.9),
            );
        }

        if self.drone.is_some() {
            let t = self.time * 3.0;
            let f = self.player.forward();
            let flat = vec3(f.x, 0.0, f.z).normalize_or_zero();
            let right = vec3(-flat.z, 0.0, flat.x);
            let offset = flat * 2.2 + right * 1.0 + vec3(0.0, 1.35 + (t * 2.0).sin() * 0.06, 0.0);
            let model = Mat4::from_translation(self.player.pos + offset)
                * Mat4::from_rotation_y(t)
                * Mat4::from_scale(Vec3::splat(0.38));
            gfx::draw_model(
                &assets.kryten_drone,
                model,
                Color::new(0.45, 1.0, 0.75, 1.0),
            );
        }

        if let Some(o) = self.objective.as_ref().filter(|o| o.active && o.moving) {
            let bob = (self.time * 2.4).sin() * 0.05;
            let model = Mat4::from_translation(o.center + vec3(0.0, 0.25 + bob, 0.0))
                * Mat4::from_rotation_y(self.time * 1.2)
                * Mat4::from_scale(Vec3::splat(0.55));
            gfx::draw_model(&assets.escort_drone, model, Color::new(1.0, 0.72, 0.2, 1.0));
        }

        if let Some(pos) = self.rescue_pos.filter(|_| !self.rescue_freed) {
            if self.mission == Some(MissionKind::Rescue)
                && self.objective.as_ref().map_or(false, |o| o.active)
            {
                let bob = (self.time * 2.2).sin() * 0.015;
                let to_player = self.player.pos - pos;
                let yaw = to_player.x.atan2(to_player.z);
                let model = Mat4::from_translation(pos + vec3(0.0, 0.02 + bob, 0.0))
                    * Mat4::from_rotation_y(yaw)
                    * Mat4::from_scale(Vec3::splat(1.0));
                gfx::draw_model(&assets.canary, model, WHITE);
            }
        }

        for b in &self.bolts {
            let mut mb = MeshBuilder::new();
            let tail = b.pos - b.vel * 0.035;
            mb.cylinder_between(
                tail,
                b.pos,
                0.045,
                6,
                Color::new(b.color.r, b.color.g, b.color.b, 0.28),
                true,
            );
            mb.cylinder_between(tail, b.pos, 0.018, 6, b.color, true);
            let mesh = mb.dynamic_mesh(None);
            draw_mesh(&mesh);
        }

        for b in &self.beams {
            let a = (b.life / b.max_life).clamp(0.0, 1.0);
            let mut mb = MeshBuilder::new();
            mb.cylinder_between(
                b.start,
                b.end,
                0.022,
                8,
                Color::new(b.color.r, b.color.g, b.color.b, a * 0.12),
                true,
            );
            mb.cylinder_between(
                b.start,
                b.end,
                0.006,
                6,
                Color::new(1.0, 0.92, 0.72, a),
                true,
            );
            let mesh = mb.dynamic_mesh(None);
            draw_mesh(&mesh);
        }

        for r in &self.ricochets {
            let a = (r.life / r.max_life).clamp(0.0, 1.0);
            let tail = r.pos - r.vel.normalize_or_zero() * (0.16 + 0.30 * a);
            let mut mb = MeshBuilder::new();
            mb.cylinder_between(
                tail,
                r.pos,
                0.009,
                5,
                Color::new(r.color.r, r.color.g, r.color.b, a * 0.85),
                true,
            );
            let mesh = mb.dynamic_mesh(None);
            draw_mesh(&mesh);
        }

        let weapon_mesh = match self.weapon {
            PlayerWeapon::Phaser => &assets.phaser,
            PlayerWeapon::Bazookoid => &assets.bazookoid,
        };
        gfx::draw_model(weapon_mesh, self.gun_transform(), WHITE);

        // Holly install pad: a pulsing floor disc in front of the nav console
        // so the player has a visible, walkable place to stand.
        if let Some(ch) = &self.channel01 {
            if ch.stage == ChannelStage::Install {
                let pulse = 0.55 + 0.25 * (self.time * 3.2).sin();
                let mut mb = MeshBuilder::new();
                mb.cylinder_between(
                    ch.install + Vec3::Y * 0.012,
                    ch.install + Vec3::Y * 0.024,
                    0.95,
                    28,
                    Color::new(0.22, 0.78, 1.0, 0.16 + pulse * 0.10),
                    true,
                );
                mb.cylinder_between(
                    ch.install + Vec3::Y * 0.025,
                    ch.install + Vec3::Y * 0.032,
                    0.34,
                    20,
                    Color::new(0.55, 0.95, 1.0, 0.22 + pulse * 0.10),
                    true,
                );
                let pad = mb.dynamic_mesh(None);
                draw_mesh(&pad);
            }
        }

        let mut items = world.glow_billboards(self.time);
        for e in &self.enemies {
            if e.spawn_t < 0.55 {
                continue;
            }
            let rot = Mat4::from_rotation_y(e.yaw);
            if self.stealth && e.kind == EnemyKind::Sentinel {
                let origin = e.pos + rot.transform_point3(vec3(0.0, 1.35, 0.28) * e.scale);
                let dir = vec3(e.yaw.sin(), 0.0, e.yaw.cos());
                let hit = world.raycast(origin, dir, 18.0);
                let end = origin + dir * hit;
                let floor = vec3(end.x, 0.04, end.z);
                let mut mb = MeshBuilder::new();
                mb.cylinder_between(
                    origin,
                    floor,
                    0.10,
                    6,
                    Color::new(1.0, 0.86, 0.3, 0.17),
                    true,
                );
                draw_mesh(&mb.dynamic_mesh(None));
                items.push(Billboard {
                    pos: floor,
                    size: 2.3,
                    color: Color::new(1.0, 0.85, 0.3, 0.14),
                });
            }
            let eye = e.pos
                + rot.transform_point3(vec3(0.0, 1.42, 0.32) * e.scale)
                + vec3(0.0, (self.time * 2.3 + e.phase).sin() * 0.012, 0.0);
            let charge_rate = match e.kind {
                EnemyKind::Recon => 0.7,
                EnemyKind::Heavy => 0.85,
                EnemyKind::Sentinel => 0.55,
                EnemyKind::Marksman => 1.2,
                _ => 0.42,
            };
            let charge = (e.windup / charge_rate).clamp(0.0, 1.0);
            let eye_color = match e.kind {
                EnemyKind::Recon => Color::new(1.0, 0.3, 0.15, 0.35 + charge * 0.55),
                EnemyKind::Heavy => Color::new(1.0, 0.55, 0.15, 0.35 + charge * 0.55),
                EnemyKind::Supreme => Color::new(0.4, 1.0, 0.5, 0.35 + charge * 0.5),
                EnemyKind::Sentinel => Color::new(0.3, 0.85, 1.0, 0.30 + charge * 0.55),
                EnemyKind::Marksman => Color::new(1.0, 0.2, 0.12, 0.32 + charge * 0.6),
                _ => Color::new(0.4, 0.85, 1.0, 0.28 + charge * 0.55),
            };
            items.push(Billboard {
                pos: eye,
                size: 0.10 + charge * 0.10,
                color: eye_color,
            });
            if e.kind == EnemyKind::Sentinel {
                let shield = e.pos
                    + rot.transform_point3(vec3(0.0, 1.05, 0.40) * e.scale)
                    + vec3(0.0, (self.time * 2.3 + e.phase).sin() * 0.012, 0.0);
                items.push(Billboard {
                    pos: shield,
                    size: 0.18 + e.shield_flash * 0.55,
                    color: Color::new(0.30, 0.80, 1.0, 0.22 + e.shield_flash * 1.1),
                });
            }
            if e.kind == EnemyKind::Marksman && e.windup > 0.0 {
                items.push(Billboard {
                    pos: self.marksman_target(e),
                    size: 0.16,
                    color: Color::new(1.0, 0.18, 0.12, 0.55),
                });
            }
        }
        for p in &self.pickups {
            items.push(Billboard {
                pos: p.pos + vec3(0.0, 0.05, 0.0),
                size: 0.55,
                color: if p.fuse {
                    Color::new(0.3, 0.95, 1.0, 0.24)
                } else if p.salvage {
                    Color::new(1.0, 0.8, 0.3, 0.18)
                } else {
                    Color::new(0.3, 1.0, 0.45, 0.16)
                },
            });
        }
        if self.salvage_active {
            for pos in &self.salvage_crates {
                for k in 0..3 {
                    items.push(Billboard {
                        pos: *pos + Vec3::Y * (0.35 + k as f32 * 0.55),
                        size: 0.50,
                        color: Color::new(1.0, 0.78, 0.25, 0.20),
                    });
                }
            }
        }
        if let Some(d) = &self.decoy {
            items.push(Billboard {
                pos: d.pos + Vec3::Y * 1.15,
                size: 0.40,
                color: Color::new(0.3, 0.9, 1.0, 0.24),
            });
        }
        if let Some(o) = self.objective.as_ref().filter(|o| o.active && o.moving) {
            items.push(Billboard {
                pos: o.center + Vec3::Y * 0.55,
                size: 0.45,
                color: Color::new(1.0, 0.72, 0.2, 0.28),
            });
        }
        if let Some(pos) = self.rescue_pos.filter(|_| !self.rescue_freed) {
            if self.mission == Some(MissionKind::Rescue)
                && self.objective.as_ref().map_or(false, |o| o.active)
            {
                items.push(Billboard {
                    pos: pos + Vec3::Y * 1.95,
                    size: 0.34,
                    color: Color::new(1.0, 0.82, 0.25, 0.30),
                });
            }
        }
        if let Some(o) = self
            .objective
            .as_ref()
            .filter(|o| o.active && o.verb == "ESCAPE")
        {
            for y in [0.4f32, 1.3, 2.2] {
                items.push(Billboard {
                    pos: o.center + Vec3::Y * y,
                    size: 0.55,
                    color: Color::new(1.0, 0.28, 0.12, 0.30),
                });
            }
        }
        if let Some((pos, t)) = self.vent_warn {
            let pulse = (t * 8.0).sin().abs() * 0.25 + 0.45;
            items.push(Billboard {
                pos: pos + Vec3::Y * 0.25,
                size: 0.55,
                color: Color::new(1.0, 0.35, 0.15, pulse),
            });
        }
        for b in &self.bolts {
            items.push(Billboard {
                pos: b.pos,
                size: 0.16,
                color: with_alpha(b.color, 0.55),
            });
        }
        if self.player.recoil > 0.45 {
            items.push(Billboard {
                pos: self.muzzle_position(),
                size: 0.16,
                color: Color::new(1.0, 0.65, 0.2, 0.85),
            });
        }
        for b in &self.beams {
            items.push(Billboard {
                pos: b.end,
                size: 0.30,
                color: Color::new(1.0, 0.5, 0.12, 0.4),
            });
        }
        for r in &self.ricochets {
            let a = (r.life / r.max_life).clamp(0.0, 1.0);
            items.push(Billboard {
                pos: r.pos,
                size: 0.11,
                color: Color::new(r.color.r, r.color.g, r.color.b, a * 0.55),
            });
        }
        if let Some((target, _label, urgent)) = self.channel_target() {
            let col = if urgent {
                crate::gfx::pal::RED
            } else {
                crate::gfx::pal::CYAN
            };
            let pulse = 0.5 + 0.5 * (self.time * 2.6).sin().abs();
            for k in 0..5 {
                items.push(Billboard {
                    pos: target + Vec3::Y * (1.25 + k as f32 * 0.78),
                    size: 0.34 + k as f32 * 0.045,
                    color: with_alpha(col, 0.12 + k as f32 * 0.025),
                });
            }
            items.push(Billboard {
                pos: target + Vec3::Y * 3.55,
                size: 0.82,
                color: with_alpha(col, 0.18 + pulse * 0.24),
            });
        }

        if let Some(o) = &self.objective {
            if o.active {
                let col = if o.contested || o.verb == "ESCAPE" {
                    crate::gfx::pal::RED
                } else {
                    crate::gfx::pal::CYAN
                };
                for k in 0..28 {
                    let a = k as f32 / 28.0 * std::f32::consts::TAU + self.time * 0.35;
                    items.push(Billboard {
                        pos: o.center + vec3(a.cos() * o.radius, 0.10, a.sin() * o.radius),
                        size: 0.10,
                        color: with_alpha(col, 0.22),
                    });
                }
                // A tall beacon makes the console findable over crates,
                // consoles and the reactor housing.
                let pulse = 0.5 + 0.5 * (self.time * 2.6).sin().abs();
                for k in 0..5 {
                    items.push(Billboard {
                        pos: o.center + Vec3::Y * (1.25 + k as f32 * 0.78),
                        size: 0.32 + k as f32 * 0.045,
                        color: with_alpha(col, 0.10 + k as f32 * 0.025),
                    });
                }
                items.push(Billboard {
                    pos: o.center + Vec3::Y * 3.55,
                    size: 0.78,
                    color: with_alpha(col, 0.16 + pulse * 0.22),
                });
                for k in 0..12 {
                    let a = k as f32 / 12.0 * std::f32::consts::TAU - self.time * 0.8;
                    items.push(Billboard {
                        pos: vec3(
                            o.center.x + a.cos() * 0.82,
                            0.14,
                            o.center.z + a.sin() * 0.82,
                        ),
                        size: 0.09,
                        color: with_alpha(col, 0.30),
                    });
                }
                items.push(Billboard {
                    pos: o.center + vec3(0.0, 1.1, 0.0),
                    size: 0.48 + (self.time * 2.0).sin() * 0.05,
                    color: with_alpha(col, 0.22),
                });
            }
        }
        gfx::draw_billboards(&items, cam.position, cam.target, &assets.tex.glow);

        self.draw_particles(cam.position, cam.target, assets);
    }

    fn draw_particles(&self, cam_pos: Vec3, cam_target: Vec3, assets: &Assets) {
        let mut items = Vec::with_capacity(self.particles.len());
        for p in &self.particles {
            let a = (p.life / p.max_life).clamp(0.0, 1.0);
            let c = p.color;
            items.push(Billboard {
                pos: p.pos,
                size: p.size * (0.6 + 0.4 * a),
                color: Color::new(c.r, c.g, c.b, c.a * a),
            });
        }
        gfx::draw_billboards(&items, cam_pos, cam_target, &assets.tex.glow);
    }

    pub fn draw_enemy_bars(&self, cam: &Camera3D) {
        let mat = cam.matrix();
        for e in &self.enemies {
            if e.spawn_t < 0.8 || (e.hp >= e.max_hp && e.kind != EnemyKind::Supreme) {
                continue;
            }
            let world_pos = e.pos + vec3(0.0, 1.85 * e.scale, 0.0);
            let clip = mat * vec4(world_pos.x, world_pos.y, world_pos.z, 1.0);
            if clip.w <= 0.02 {
                continue;
            }
            let ndc = vec3(clip.x / clip.w, clip.y / clip.w, clip.z / clip.w);
            if ndc.x < -1.0
                || ndc.x > 1.0
                || ndc.y < -1.0
                || ndc.y > 1.0
                || ndc.z < -1.0
                || ndc.z > 1.0
            {
                continue;
            }
            let (vw, vh) = crate::ui::dimensions();
            let x = (ndc.x * 0.5 + 0.5) * vw;
            let y = (1.0 - (ndc.y * 0.5 + 0.5)) * vh;
            let w = 54.0f32;
            let h = 4.0f32;
            let frac = (e.hp / e.max_hp).clamp(0.0, 1.0);
            draw_rectangle(
                x - w / 2.0 - 1.0,
                y - 1.0,
                w + 2.0,
                h + 2.0,
                Color::new(0.0, 0.0, 0.0, 0.65),
            );
            draw_rectangle(
                x - w / 2.0,
                y,
                w * frac,
                h,
                if frac > 0.5 {
                    crate::gfx::pal::AMBER
                } else {
                    crate::gfx::pal::RED
                },
            );
        }
    }

    /// Level 1 reads its smaller HUD labels 25% larger without changing the
    /// menus or the other arenas.
    pub fn hud_scale(&self, size: f32) -> f32 {
        if self.channel01.is_some() && size < 3.5 {
            size * 1.25
        } else {
            size
        }
    }

    fn hud_text(&self, text: &str, x: f32, y: f32, size: f32, color: Color) {
        crate::font::stencil_text(text, x, y, self.hud_scale(size), color);
    }

    fn hud_text_centered(&self, text: &str, cx: f32, y: f32, size: f32, color: Color) {
        crate::font::stencil_text_centered(text, cx, y, self.hud_scale(size), color);
    }

    fn hud_width(&self, text: &str, size: f32) -> f32 {
        crate::font::stencil_width(text, self.hud_scale(size))
    }

    pub fn draw_hud(&self, assets: &Assets) {
        let (w, h) = crate::ui::dimensions();
        let p = &self.player;

        // HUD backing plates keep the readouts legible against the dark bay
        draw_rectangle(
            24.0,
            h - 136.0,
            500.0,
            118.0,
            Color::new(0.0, 0.008, 0.012, 0.30),
        );
        draw_rectangle(
            w - 540.0,
            h - 136.0,
            516.0,
            118.0,
            Color::new(0.0, 0.008, 0.012, 0.30),
        );
        draw_rectangle(
            24.0,
            22.0,
            330.0,
            100.0,
            Color::new(0.0, 0.008, 0.012, 0.26),
        );
        draw_rectangle(
            w - 300.0,
            22.0,
            276.0,
            100.0,
            Color::new(0.0, 0.008, 0.012, 0.26),
        );

        // crosshair
        let cx = w * 0.5;
        let cy = h * 0.5;
        let spread = 7.0 + p.aim_spread * 220.0 + if p.moving { 3.0 } else { 0.0 };
        let col = if self.aim_enemy {
            if self.aim_head {
                crate::gfx::pal::AMBER
            } else {
                crate::gfx::pal::RED
            }
        } else {
            Color::new(0.85, 0.9, 0.85, 0.75)
        };
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            let sx = cx + dx * (spread + 6.0);
            let sy = cy + dy * (spread + 6.0);
            draw_line(
                sx,
                sy,
                sx + dx * 8.0,
                sy + dy * 8.0,
                4.0,
                Color::new(0.0, 0.0, 0.0, 0.55),
            );
            draw_line(sx, sy, sx + dx * 8.0, sy + dy * 8.0, 2.0, col);
        }
        draw_circle(cx, cy, 2.4, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_circle(cx, cy, 1.5, col);
        if p.hitmarker > 0.0 {
            let a = (p.hitmarker / 0.2).clamp(0.0, 1.0);
            let c = Color::new(1.0, 0.85, 0.45, a);
            for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                draw_line(
                    cx + dx * 8.0,
                    cy + dy * 8.0,
                    cx + dx * 16.0,
                    cy + dy * 16.0,
                    4.0,
                    Color::new(0.0, 0.0, 0.0, a * 0.5),
                );
                draw_line(
                    cx + dx * 8.0,
                    cy + dy * 8.0,
                    cx + dx * 16.0,
                    cy + dy * 16.0,
                    2.0,
                    c,
                );
            }
        }

        if self.campaign_total > 0 {
            let (text, col) = if self.crew == Crew::Lister {
                (
                    format!("PASSIVE // {}", self.crew.ability_name()),
                    with_alpha(crate::gfx::pal::AMBER, 0.6),
                )
            } else if self.ability_cd <= 0.0 {
                (
                    format!("Q // {} READY", self.crew.ability_name()),
                    self.crew.accent(),
                )
            } else {
                (
                    format!("Q // {} {:.1}s", self.crew.ability_name(), self.ability_cd),
                    with_alpha(crate::gfx::pal::WHITE, 0.5),
                )
            };
            self.hud_text(&text, 48.0, h - 152.0, 1.4, col);
        }

        // health
        let bx = 48.0;
        let by = h - 86.0;
        let bw = 360.0;
        let bh = 24.0;
        self.hud_text("HULL INTEGRITY", bx, by - 30.0, 3.0, crate::gfx::pal::AMBER);
        draw_rectangle(
            bx - 2.0,
            by - 2.0,
            bw + 4.0,
            bh + 4.0,
            Color::new(0.01, 0.02, 0.02, 0.8),
        );
        draw_rectangle(bx, by, bw, bh, Color::new(0.12, 0.03, 0.03, 0.9));
        let frac = (p.health / p.max_health).clamp(0.0, 1.0);
        let hc = if frac > 0.6 {
            crate::gfx::pal::GREEN
        } else if frac > 0.3 {
            crate::gfx::pal::AMBER
        } else {
            crate::gfx::pal::RED
        };
        draw_rectangle(bx, by, bw * frac, bh, hc);
        for i in 1..10 {
            let x = bx + bw * i as f32 / 10.0;
            draw_line(x, by, x, by + bh, 1.0, Color::new(0.0, 0.0, 0.0, 0.4));
        }
        self.hud_text(
            &format!("{:03}", p.health.ceil() as i32),
            bx + bw + 18.0,
            by - 4.0,
            3.8,
            hc,
        );

        // weapon
        let wx = w - 470.0;
        let wy = h - 86.0;
        self.hud_text(
            self.weapon.name(),
            wx,
            wy - 30.0,
            3.0,
            crate::gfx::pal::AMBER,
        );
        let ready = 1.0 - (p.fire_cd / self.fire_interval()).clamp(0.0, 1.0);
        draw_rectangle(wx, wy, 360.0, 14.0, Color::new(0.02, 0.03, 0.04, 0.85));
        draw_rectangle(wx, wy, 360.0 * ready, 14.0, crate::gfx::pal::CYAN);
        self.hud_text(
            if ready > 0.995 {
                self.weapon.ready_label()
            } else {
                "CHARGING"
            },
            wx,
            wy + 26.0,
            2.1,
            crate::gfx::pal::CYAN,
        );
        self.hud_text(
            "LMB FIRE",
            wx + 360.0 - self.hud_width("LMB FIRE", 1.8),
            wy + 26.0,
            1.8,
            with_alpha(crate::gfx::pal::WHITE, 0.5),
        );

        // score / wave
        self.hud_text("SCORE", 44.0, 42.0, 2.3, Color::new(0.55, 0.6, 0.56, 0.9));
        self.hud_text(
            &format!("{:06}", self.score),
            44.0,
            68.0,
            5.2,
            crate::gfx::pal::WHITE,
        );
        if self.combo > 1.05 {
            let score_w = self.hud_width(&format!("{:06}", self.score), 5.2);
            self.hud_text(
                &format!("x{:.1}", self.combo),
                44.0 + score_w + 18.0,
                76.0,
                2.4,
                if self.combo >= 3.0 {
                    crate::gfx::pal::RED
                } else {
                    crate::gfx::pal::AMBER
                },
            );
        }
        if self.module_count() > 0 {
            let label = format!("MODULES {:02}", self.module_count());
            self.hud_text(
                &label,
                44.0,
                130.0,
                1.6,
                with_alpha(crate::gfx::pal::CYAN, 0.8),
            );
            if let Some(up) = self.last_upgrade {
                let lw = self.hud_width(&label, 1.6);
                self.hud_text(
                    up.name(),
                    44.0 + lw + 14.0,
                    130.0,
                    1.6,
                    with_alpha(crate::gfx::pal::WHITE, 0.5),
                );
            }
        }
        if self.channel01.is_some() {
            let label = format!(
                "SECRETS {:02}/{:02}",
                self.secrets_found, self.secrets_total
            );
            self.hud_text(
                &label,
                44.0,
                if self.module_count() > 0 {
                    152.0
                } else {
                    130.0
                },
                1.5,
                Color::new(0.82, 0.68, 0.32, 0.8),
            );
        }
        let boss_channel = self
            .channel01
            .as_ref()
            .map_or(false, |c| c.stage == ChannelStage::Boss);
        if !boss_channel {
            let wave_label = if self.channel01.is_some() {
                self.channel_wave_label.to_string()
            } else if self.campaign_total > 0 {
                format!(
                    "NODE {}/{}",
                    self.campaign_node.min(self.campaign_total),
                    self.campaign_total
                )
            } else {
                format!("WAVE {}/{}", self.wave.min(MAX_WAVES), MAX_WAVES)
            };
            self.hud_text(
                &wave_label,
                w * 0.5 - self.hud_width(&wave_label, 3.8) * 0.5,
                42.0,
                3.8,
                crate::gfx::pal::AMBER,
            );
        }
        if self.campaign_total > 0 && self.objective.is_none() && !self.salvage_active {
            if let Some(mission) = self.mission {
                let label = format!("MISSION // {}", mission.title());
                self.hud_text(
                    &label,
                    w * 0.5 - self.hud_width(&label, 1.5) * 0.5,
                    80.0,
                    1.5,
                    with_alpha(crate::gfx::pal::WHITE, 0.5),
                );
            }
        }
        let rem = self.enemies.len() + self.spawn_queue.len();
        let hostile_label = if self.channel01.is_some() {
            "HOSTILES"
        } else if self.enemies.iter().any(|e| e.kind.faction().is_trek())
            || self.spawn_queue.iter().any(|k| k.faction().is_trek())
        {
            "CONTACTS"
        } else {
            "DALEKS"
        };
        self.hud_text(
            hostile_label,
            w - 270.0,
            42.0,
            2.3,
            Color::new(0.55, 0.6, 0.56, 0.9),
        );
        self.hud_text(
            &format!("{:02}", rem),
            w - 270.0,
            68.0,
            5.2,
            crate::gfx::pal::RED,
        );
        let mut hostile_y = 112.0;
        for (i, name) in ["KLINGON", "ROMULAN", "GORN"].iter().enumerate() {
            let label = if self.trek_hostile[i] {
                Some((format!("{} HOSTILE", name), crate::gfx::pal::RED))
            } else if self.faction_favor[i] >= 5.0 {
                Some((format!("{} TRUCE", name), Color::new(0.45, 1.0, 0.55, 1.0)))
            } else {
                None
            };
            if let Some((label, color)) = label {
                self.hud_text(&label, w - 270.0, hostile_y, 1.3, color);
                hostile_y += 18.0;
            }
        }
        let arena_y = if self.channel01.is_some() {
            h - 150.0
        } else {
            h - 124.0
        };
        self.hud_text(
            self.arena_label,
            44.0,
            arena_y,
            1.8,
            Color::new(0.45, 0.52, 0.5, 0.8),
        );

        // toasts
        for (i, t) in self.toasts.iter().enumerate() {
            let a = (t.life / 0.6).clamp(0.0, 1.0).min(0.95);
            self.hud_text(
                &t.text,
                w - 44.0 - self.hud_width(&t.text, 2.2),
                h * 0.32 + i as f32 * 30.0,
                2.2,
                Color::new(1.0, 0.75, 0.35, a),
            );
        }

        // Channel 01: fuse hunt, Holly install, Inquisitor and reality door.
        if let Some(ch) = &self.channel01 {
            if ch.stage != ChannelStage::Done {
                let (title, sub, progress, urgent) = match ch.stage {
                    ChannelStage::Fuses => (
                        format!("DECODER FUSES {}/3", ch.fuses_collected),
                        "RECOVER THE DECODER FUSES".to_string(),
                        ch.fuses_collected as f32 / 3.0,
                        false,
                    ),
                    ChannelStage::Install => {
                        let d = ch.install - self.player.pos;
                        let near = (d.x * d.x + d.z * d.z).sqrt() < CHANNEL_INSTALL_RADIUS;
                        (
                            "INSTALL DECODER FUSES".to_string(),
                            if near {
                                format!("INSTALLING // {:.0}s", (20.0 - ch.hold).max(0.0))
                            } else {
                                "MOVE WITHIN 4 M OF HOLLY".to_string()
                            },
                            ch.hold / 20.0,
                            false,
                        )
                    }
                    ChannelStage::Boss => (
                        "THE INQUISITOR".to_string(),
                        "DEFEAT THE INQUISITOR".to_string(),
                        0.0,
                        true,
                    ),
                    ChannelStage::Exit => (
                        "REALITY DOOR UNLOCKED".to_string(),
                        "REACH THE MAINTENANCE LIFT".to_string(),
                        1.0,
                        false,
                    ),
                    ChannelStage::Done => unreachable!(),
                };
                let ow = 470.0;
                let ox = (w - ow) * 0.5;
                let oy = if ch.stage == ChannelStage::Boss {
                    160.0
                } else {
                    88.0
                };
                let col = if urgent {
                    crate::gfx::pal::RED
                } else {
                    crate::gfx::pal::CYAN
                };
                draw_rectangle(ox, oy, ow, 58.0, Color::new(0.0, 0.008, 0.012, 0.88));
                draw_rectangle_lines(ox, oy, ow, 58.0, 1.0, with_alpha(col, 0.5));
                self.hud_text(&title, ox + 14.0, oy + 8.0, 1.9, col);
                self.hud_text(
                    &sub,
                    ox + 14.0,
                    oy + 25.0,
                    1.25,
                    with_alpha(crate::gfx::pal::WHITE, 0.65),
                );
                let bar_w = ow - 28.0;
                draw_rectangle(
                    ox + 14.0,
                    oy + 42.0,
                    bar_w,
                    7.0,
                    Color::new(0.02, 0.03, 0.04, 0.9),
                );
                draw_rectangle(
                    ox + 14.0,
                    oy + 42.0,
                    bar_w * progress.clamp(0.0, 1.0),
                    7.0,
                    col,
                );
                if let Some((target, label, target_urgent)) = self.channel_target() {
                    let d = target - self.player.pos;
                    let dist = (d.x * d.x + d.z * d.z).sqrt();
                    let target_yaw = d.x.atan2(-d.z);
                    let rel = wrap_angle(target_yaw - self.player.yaw);
                    let c = if target_urgent {
                        crate::gfx::pal::RED
                    } else {
                        crate::gfx::pal::CYAN
                    };
                    let bearing = format!("{label}  {dist:.0} m");
                    let aw = (self.hud_width(&bearing, 1.35) + 58.0).max(220.0);
                    let ax = (w - aw) * 0.5;
                    let ay = oy + 66.0;
                    draw_rectangle(ax, ay, aw, 30.0, Color::new(0.0, 0.008, 0.012, 0.6));
                    draw_rectangle_lines(ax, ay, aw, 30.0, 1.0, with_alpha(c, 0.45));
                    let acx = ax + 22.0;
                    let acy = ay + 15.0;
                    draw_circle(acx, acy, 11.0, Color::new(0.01, 0.03, 0.04, 0.9));
                    let dir = vec2(rel.sin(), -rel.cos());
                    let tip = vec2(acx, acy) + dir * 8.0;
                    let base = vec2(acx, acy) - dir * 3.0;
                    let perp = vec2(-dir.y, dir.x);
                    draw_line(base.x, base.y, tip.x, tip.y, 2.0, c);
                    draw_triangle(tip, base + perp * 4.5, base - perp * 4.5, c);
                    self.hud_text(&bearing, ax + 42.0, ay + 7.0, 1.35, c);
                }
            }
        }

        // objective (console defense)
        if let Some(o) = &self.objective {
            if o.active {
                let escape = o.verb == "ESCAPE";
                let urgent = o.contested || (o.require_player && !o.player_present) || escape;
                let ow = 470.0;
                let ox = (w - ow) * 0.5;
                let oy = 88.0;
                draw_rectangle(ox, oy, ow, 58.0, Color::new(0.0, 0.008, 0.012, 0.55));
                draw_rectangle_lines(
                    ox,
                    oy,
                    ow,
                    58.0,
                    1.0,
                    with_alpha(
                        if urgent {
                            crate::gfx::pal::RED
                        } else {
                            crate::gfx::pal::CYAN
                        },
                        0.5,
                    ),
                );
                self.hud_text(
                    &format!("{} {}", o.verb, o.label),
                    ox + 14.0,
                    oy + 8.0,
                    1.9,
                    if urgent {
                        crate::gfx::pal::RED
                    } else {
                        crate::gfx::pal::CYAN
                    },
                );
                let time_text = format!(
                    "{:02}:{:02}",
                    (o.remaining() as u32) / 60,
                    (o.remaining() as u32) % 60
                );
                let tw = self.hud_width(&time_text, 1.9);
                self.hud_text(
                    &time_text,
                    ox + ow - tw - 14.0,
                    oy + 8.0,
                    1.9,
                    if urgent {
                        crate::gfx::pal::RED
                    } else {
                        crate::gfx::pal::WHITE
                    },
                );
                let bar_w = ow - 28.0;
                draw_rectangle(
                    ox + 14.0,
                    oy + 32.0,
                    bar_w,
                    8.0,
                    Color::new(0.02, 0.03, 0.04, 0.9),
                );
                let progress = if escape {
                    1.0 - o.progress()
                } else {
                    o.progress()
                };
                draw_rectangle(
                    ox + 14.0,
                    oy + 32.0,
                    bar_w * progress,
                    8.0,
                    if urgent {
                        crate::gfx::pal::RED
                    } else {
                        crate::gfx::pal::CYAN
                    },
                );
                if o.require_player && !o.player_present {
                    if crate::ui::blinking(self.time) {
                        self.hud_text_centered(
                            if escape {
                                "REACH THE REACTOR LIFT"
                            } else if o.verb == "SLICE" {
                                "REACH THE DATA CORE"
                            } else if o.moving {
                                "RETURN TO THE CARGO DRONE"
                            } else {
                                "RETURN TO THE CONSOLE"
                            },
                            w * 0.5,
                            oy + 44.0,
                            1.6,
                            crate::gfx::pal::RED,
                        );
                    }
                } else if o.contested {
                    if crate::ui::blinking(self.time) {
                        self.hud_text_centered(
                            "OBJECTIVE CONTESTED // CLEAR THE DALEKS",
                            w * 0.5,
                            oy + 44.0,
                            1.6,
                            crate::gfx::pal::RED,
                        );
                    }
                } else {
                    self.hud_text_centered(
                        if o.moving {
                            "ESCORTING"
                        } else if o.verb == "REPAIR" {
                            "REPAIRING"
                        } else if o.verb == "HACK" {
                            "HACKING"
                        } else if o.verb == "SLICE" {
                            "SLICING"
                        } else if escape {
                            if o.player_present {
                                "LIFT ARRIVING // HOLD"
                            } else {
                                "REACH THE LIFT"
                            }
                        } else {
                            "HOLD POSITION"
                        },
                        w * 0.5,
                        oy + 44.0,
                        1.6,
                        with_alpha(crate::gfx::pal::WHITE, 0.55),
                    );
                }

                // Always-visible objective bearing and distance. This matters
                // most after the room is cleared, when the player has to walk
                // back to a console that may be behind the reactor or cover.
                let d = o.center - self.player.pos;
                let dist = (d.x * d.x + d.z * d.z).sqrt();
                let target_yaw = d.x.atan2(-d.z);
                let rel = wrap_angle(target_yaw - self.player.yaw);
                let col = if urgent {
                    crate::gfx::pal::RED
                } else {
                    crate::gfx::pal::CYAN
                };
                let aw = 190.0;
                let ax = (w - aw) * 0.5;
                let ay = oy + 66.0 + if self.stealth { 50.0 } else { 0.0 };
                draw_rectangle(ax, ay, aw, 30.0, Color::new(0.0, 0.008, 0.012, 0.6));
                draw_rectangle_lines(ax, ay, aw, 30.0, 1.0, with_alpha(col, 0.45));
                let acx = ax + 22.0;
                let acy = ay + 15.0;
                draw_circle(acx, acy, 11.0, Color::new(0.01, 0.03, 0.04, 0.9));
                let dir = vec2(rel.sin(), -rel.cos());
                let tip = vec2(acx, acy) + dir * 8.0;
                let base = vec2(acx, acy) - dir * 3.0;
                let perp = vec2(-dir.y, dir.x);
                draw_line(base.x, base.y, tip.x, tip.y, 2.0, col);
                draw_triangle(tip, base + perp * 4.5, base - perp * 4.5, col);
                self.hud_text(
                    &format!("OBJECTIVE  {:.0} m", dist),
                    ax + 42.0,
                    ay + 7.0,
                    1.6,
                    col,
                );
            }
        }

        if self.stealth {
            let dw = 420.0;
            let dx = (w - dw) * 0.5;
            let dy = 154.0;
            let p = (self.stealth_detection / 100.0).clamp(0.0, 1.0);
            let col = Color::new(1.0, 1.0 - p * 0.8, 0.18, 1.0);
            draw_rectangle(dx, dy, dw, 50.0, Color::new(0.0, 0.008, 0.012, 0.55));
            draw_rectangle_lines(dx, dy, dw, 50.0, 1.0, with_alpha(col, 0.5));
            self.hud_text("DETECTION", dx + 14.0, dy + 6.0, 1.7, col);
            let pct = format!("{:03}%", self.stealth_detection as u32);
            let tw = self.hud_width(&pct, 1.7);
            self.hud_text(&pct, dx + dw - tw - 14.0, dy + 6.0, 1.7, col);
            draw_rectangle(
                dx + 14.0,
                dy + 28.0,
                dw - 28.0,
                7.0,
                Color::new(0.02, 0.03, 0.04, 0.9),
            );
            draw_rectangle(dx + 14.0, dy + 28.0, (dw - 28.0) * p, 7.0, col);
            self.hud_text_centered(
                "HOLD FIRE // STAY OUT OF THE SEARCHLIGHT",
                w * 0.5,
                dy + 38.0,
                1.3,
                with_alpha(crate::gfx::pal::WHITE, 0.45),
            );
        }
        if self.salvage_active {
            let ow = 470.0;
            let ox = (w - ow) * 0.5;
            let oy = 88.0;
            draw_rectangle(ox, oy, ow, 58.0, Color::new(0.0, 0.008, 0.012, 0.55));
            draw_rectangle_lines(
                ox,
                oy,
                ow,
                58.0,
                1.0,
                with_alpha(crate::gfx::pal::AMBER, 0.55),
            );
            self.hud_text(
                &format!("SALVAGE {}/{}", self.salvage_collected, self.salvage_needed),
                ox + 14.0,
                oy + 8.0,
                1.9,
                crate::gfx::pal::AMBER,
            );
            let secs = self.salvage_timer.ceil() as u32;
            let time_text = format!("{:02}:{:02}", secs / 60, secs % 60);
            let tw = self.hud_width(&time_text, 1.9);
            self.hud_text(
                &time_text,
                ox + ow - tw - 14.0,
                oy + 8.0,
                1.9,
                crate::gfx::pal::WHITE,
            );
            let bar_w = ow - 28.0;
            let progress = if self.salvage_needed == 0 {
                1.0
            } else {
                self.salvage_collected as f32 / self.salvage_needed as f32
            };
            draw_rectangle(
                ox + 14.0,
                oy + 32.0,
                bar_w,
                8.0,
                Color::new(0.02, 0.03, 0.04, 0.9),
            );
            draw_rectangle(
                ox + 14.0,
                oy + 32.0,
                bar_w * progress,
                8.0,
                crate::gfx::pal::AMBER,
            );
            self.hud_text_centered(
                "COLLECT THE SALVAGE CRATES",
                w * 0.5,
                oy + 44.0,
                1.6,
                with_alpha(crate::gfx::pal::WHITE, 0.55),
            );
        }

        // boss bar
        if !self.showcase {
            if let Some(boss) = self.boss() {
                let bw = w * 0.5;
                let bx = (w - bw) * 0.5;
                let by = 92.0;
                let label = if boss.kind == EnemyKind::Inquisitor {
                    "THE INQUISITOR".to_string()
                } else {
                    match self.boss_phase {
                        0 => "SUPREME DALEK".to_string(),
                        1 => "SUPREME DALEK // ESCORTS DEPLOYED".to_string(),
                        _ => "SUPREME DALEK // ENRAGED".to_string(),
                    }
                };
                self.hud_text_centered(&label, w * 0.5, by - 32.0, 2.8, crate::gfx::pal::RED);
                draw_rectangle(bx, by, bw, 12.0, Color::new(0.08, 0.01, 0.01, 0.9));
                draw_rectangle(
                    bx,
                    by,
                    bw * (boss.hp / boss.max_hp).clamp(0.0, 1.0),
                    12.0,
                    crate::gfx::pal::RED,
                );
            }
        }

        // damage + vignette
        if p.damage_flash > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                w,
                h,
                Color::new(0.75, 0.02, 0.01, p.damage_flash * 0.25),
            );
        }
        if p.health < 30.0 && p.alive {
            let pulse = 0.45 + 0.25 * (self.time * 5.0).sin();
            crate::ui::draw_vignette(
                &assets.tex.vignette,
                Color::new(1.0, 0.05, 0.02, 0.55 * pulse),
            );
        }

        if self.wave_banner > 0.0 && self.wave_active {
            let a = (self.wave_banner / 0.6).clamp(0.0, 1.0).min(1.0);
            let title = if self.channel01.is_some() {
                "CHANNEL 01".to_string()
            } else if self.campaign_total > 0 {
                format!("NODE {}", self.campaign_node)
            } else {
                format!("WAVE {}", self.wave)
            };
            let tw = self.hud_width(&title, 7.0);
            self.hud_text(
                &title,
                (w - tw) * 0.5,
                h * 0.22,
                7.0,
                Color::new(1.0, 0.4, 0.15, a),
            );
            let subtitle = if self.channel01.is_some() {
                self.channel_subtitle.to_string()
            } else if let Some(o) = self.objective.as_ref().filter(|o| o.active) {
                format!("{} {}", o.verb, o.label)
            } else if self.campaign_total > 0 {
                format!(
                    "MISSION // {}",
                    self.mission.map(|m| m.title()).unwrap_or("DEPLOY")
                )
            } else if self.wave == MAX_WAVES {
                "SUPREME DALEK SIGNATURE DETECTED".to_string()
            } else {
                "DALEK INCURSION // HOLD THE BAY".to_string()
            };
            self.hud_text_centered(
                &subtitle,
                w * 0.5,
                h * 0.22 + 72.0,
                2.4,
                Color::new(0.85, 0.85, 0.8, a * 0.8),
            );
        }
    }

    /// Developer hook for screenshots: all eight Dalek variants plus the
    /// Klingon and Gorn warriors in two rows, facing the camera. `RD_MODEL_POSE`
    /// can be `walk` or `aim` to force a readable animation pose.
    pub fn setup_model_showcase(&mut self, world: &World) {
        self.showcase = true;
        self.wave = 5;
        self.wave_active = false;
        self.spawn_queue.clear();
        self.enemies.clear();
        self.player.health = 100.0;
        self.player.pitch = 0.0;
        let pose_mode = std::env::var("RD_MODEL_POSE").unwrap_or_default();
        let f = self.player.forward();
        let r = f.cross(Vec3::Y).normalize_or_zero();
        let base = self.player.pos;

        let daleks = [
            EnemyKind::Drone,
            EnemyKind::Silver,
            EnemyKind::Special,
            EnemyKind::Supreme,
            EnemyKind::Recon,
            EnemyKind::Heavy,
            EnemyKind::Sentinel,
            EnemyKind::Marksman,
        ];
        for (i, kind) in daleks.into_iter().enumerate() {
            let stats = kind_stats(kind);
            let col = (i % 4) as f32 - 1.5;
            let row = (i / 4) as f32;
            let offset = r * (col * 3.5) + f * (8.2 - row * 2.6);
            let mut pos = base + offset;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            let (move_amt, aim_amt, recoil) = match pose_mode.as_str() {
                "walk" => (1.0, 0.0, 0.0),
                "aim" => (0.0, 1.0, if i % 3 == 2 { 1.0 } else { 0.0 }),
                _ => (0.0, 0.0, 0.0),
            };
            let mut yaw = (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z);
            if pose_mode == "walk" {
                yaw += 0.35;
            } else if pose_mode == "aim" {
                yaw += 0.25;
            }
            self.enemies.push(Enemy {
                kind,
                pos,
                yaw,
                hp: stats.hp,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: 0.0,
                spawn_t: 2.0,
                phase: i as f32 * 1.9,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase: 0.5 + i as f32 * 1.3,
                move_amt,
                aim_amt,
                recoil,
                lean: 0.0,
            });
        }

        for (i, kind) in [EnemyKind::GornWarrior, EnemyKind::Klingon]
            .into_iter()
            .enumerate()
        {
            let stats = kind_stats(kind);
            let side = if i == 0 { -3.5 } else { 3.5 };
            let offset = r * side + f * 3.4;
            let mut pos = base + offset;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            let (move_amt, aim_amt, recoil, walk_phase) = match pose_mode.as_str() {
                "walk" => (1.0, 0.0, 0.0, if i == 0 { 4.55 } else { 1.62 }),
                "aim" => (0.0, 1.0, if i == 0 { 1.0 } else { 0.0 }, 0.0),
                _ => (0.0, 0.0, 0.0, 0.0),
            };
            let mut yaw = (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z);
            if pose_mode == "walk" {
                yaw += 0.65;
            } else if pose_mode == "aim" {
                yaw += 0.35;
            }
            self.enemies.push(Enemy {
                kind,
                pos,
                yaw,
                hp: stats.hp,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: 0.0,
                spawn_t: 2.0,
                phase: i as f32 * 2.4 + 1.0,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase,
                move_amt,
                aim_amt,
                recoil,
                lean: 0.0,
            });
        }
    }

    /// Developer hook for animation captures of the two gun-firing Red Dwarf
    /// guards. Set RD_RD_GUARD_POSE=walk, aim or fire.
    pub fn setup_rd_guard_showcase(&mut self, world: &World) {
        self.showcase = true;
        self.wave_active = false;
        self.spawn_queue.clear();
        self.enemies.clear();
        self.player.health = 100.0;
        self.player.pitch = 0.0;
        let pose = std::env::var("RD_RD_GUARD_POSE").unwrap_or_default();
        let f = self.player.forward();
        let r = f.cross(Vec3::Y).normalize_or_zero();
        let base = self.player.pos;
        for (i, kind) in [EnemyKind::Simulant, EnemyKind::Inquisitor]
            .into_iter()
            .enumerate()
        {
            let stats = kind_stats(kind);
            let (side, ahead) = if i == 0 { (-1.9, 4.2) } else { (1.6, 5.8) };
            let mut pos = base + r * side + f * ahead;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            let yaw = (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z);
            let (move_amt, aim_amt, recoil, walk_phase) = match pose.as_str() {
                "walk" => (1.0, 0.0, 0.0, if i == 0 { 0.8 } else { 3.9 }),
                "fire" => (0.0, 1.0, 1.0, 0.0),
                _ => (0.0, 1.0, 0.0, 0.0),
            };
            self.enemies.push(Enemy {
                kind,
                pos,
                yaw,
                hp: stats.hp,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: 0.0,
                spawn_t: 2.0,
                phase: i as f32 * 1.7,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase,
                move_amt,
                aim_amt,
                recoil,
                lean: 0.0,
            });
        }
    }

    /// Developer hook for screenshots: three high-detail Romulans in front of
    /// the player, facing the camera and holding fire. `RD_ROMULAN_POSE` can be
    /// `walk` or `aim` to force a readable animation pose for captures.
    pub fn setup_romulan_showcase(&mut self, world: &World) {
        self.showcase = true;
        self.wave = 1;
        self.wave_active = false;
        self.spawn_queue.clear();
        self.enemies.clear();
        self.player.health = 100.0;
        self.player.pitch = 0.0;
        let pose_mode = std::env::var("RD_ROMULAN_POSE").unwrap_or_default();
        let f = self.player.forward();
        let r = f.cross(Vec3::Y).normalize_or_zero();
        let base = self.player.pos + f * 4.4;
        for (i, (kind, offset)) in [
            (EnemyKind::RomulanScout, r * -1.35),
            (EnemyKind::RomulanCommander, r * 1.35),
            (EnemyKind::RomulanScout, f * 1.15),
        ]
        .into_iter()
        .enumerate()
        {
            let stats = kind_stats(kind);
            let mut pos = base + offset;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            let mut yaw = (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z);
            if pose_mode == "walk" {
                // Three-quarter view so the forward/back stride is readable.
                yaw += 0.85;
            } else if pose_mode == "aim" {
                // Show the raised arm and levelled disruptor in profile.
                yaw += 0.45;
            }
            let (move_amt, aim_amt, recoil, walk_phase) = match pose_mode.as_str() {
                // Freeze near the widest stride so captures read as walking.
                "walk" => (1.0, 0.0, 0.0, [4.55, 1.62, 4.85][i]),
                "aim" => (0.0, 1.0, if i == 1 { 1.0 } else { 0.0 }, i as f32 * 1.7),
                _ => (0.0, 0.0, 0.0, i as f32 * 1.7),
            };
            self.enemies.push(Enemy {
                kind,
                pos,
                yaw,
                hp: stats.hp,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: 0.0,
                spawn_t: 2.0,
                phase: i as f32 * 2.2,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase,
                move_amt,
                aim_amt,
                recoil,
                lean: 0.0,
            });
        }
    }

    pub fn setup_showcase(&mut self, world: &World) {
        self.showcase = true;
        self.wave = 2;
        self.wave_active = false;
        self.spawn_queue.clear();
        self.score = 1450;
        self.kills = 7;
        self.player.health = 71.0;
        self.player.shots = 48;
        self.player.hits = 33;
        self.player.fire_cd = 0.0;
        self.player.pitch = 0.01;
        self.wave_banner = 0.0;
        self.enemies.clear();
        let base = self.player.pos + vec3(0.0, 0.0, -8.0);
        for (i, (kind, offset)) in [
            (EnemyKind::Drone, vec3(-3.0, 0.0, 0.0)),
            (EnemyKind::Special, vec3(2.6, 0.0, -1.7)),
            (EnemyKind::Silver, vec3(5.3, 0.0, 1.4)),
        ]
        .iter()
        .enumerate()
        {
            let stats = kind_stats(*kind);
            let pos = base + *offset;
            let mut pos = pos;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            self.enemies.push(Enemy {
                kind: *kind,
                pos,
                yaw: (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z),
                hp: stats.hp * 0.72 + i as f32 * 8.0,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: if i == 0 { 0.2 } else { 0.0 },
                spawn_t: 2.0,
                phase: i as f32 * 2.2,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase: i as f32 * 2.3,
                move_amt: 0.0,
                aim_amt: 0.0,
                recoil: 0.0,
                lean: 0.0,
            });
        }
        // Showcase the newer variants and the tribble infestation too.
        for (kind, offset, phase) in [
            (EnemyKind::Sentinel, vec3(-5.6, 0.0, -2.8), 5.1),
            (EnemyKind::Marksman, vec3(7.8, 0.0, -3.2), 3.3),
            (EnemyKind::Klingon, vec3(2.2, 0.0, 4.6), 4.4),
            (EnemyKind::RomulanScout, vec3(-8.2, 0.0, -4.5), 5.8),
            (EnemyKind::GornWarrior, vec3(8.2, 0.0, -5.0), 2.7),
        ] {
            let stats = kind_stats(kind);
            let mut pos = base + offset;
            pos.y = 0.0;
            world.collide(&mut pos, 0.5);
            self.enemies.push(Enemy {
                kind,
                pos,
                yaw: (self.player.pos.x - pos.x).atan2(self.player.pos.z - pos.z),
                hp: stats.hp * 0.85,
                max_hp: stats.hp,
                fire_timer: 999.0,
                windup: 0.0,
                spawn_t: 2.0,
                phase,
                hit_flash: 0.0,
                shield_flash: 0.0,
                scale: stats.scale,
                strafe_dir: 1.0,
                walk_phase: phase,
                move_amt: 0.0,
                aim_amt: 0.0,
                recoil: 0.0,
                lean: 0.0,
            });
        }
        for pos in [
            vec3(-1.4, 0.0, 2.6),
            vec3(1.8, 0.0, 3.2),
            vec3(-4.2, 0.0, 4.0),
            vec3(4.8, 0.0, 3.4),
        ] {
            self.tribbles.spawn_at(pos, world, &mut self.rng);
        }
        // a couple of deliberately placed effects, frozen for the screenshot
        self.particles.clear();
        self.spawn_burst(
            base + vec3(-3.0, 1.0, 0.0),
            Color::new(1.0, 0.55, 0.15, 1.0),
            18,
            2.0,
            0.10,
            2.0,
        );
        self.beams.push(Beam {
            start: self.muzzle_position(),
            end: base + vec3(-3.0, 1.0, 0.0),
            life: 20.0,
            max_life: 20.0,
            color: Color::new(1.0, 0.35, 0.06, 1.0),
        });
        self.bolts.push(Bolt {
            pos: self.player.pos + vec3(2.7, 1.25, -4.4),
            vel: Vec3::ZERO,
            damage: 0.0,
            color: Color::new(0.65, 0.9, 1.0, 1.0),
            life: 30.0,
            gravity: 0.0,
            aoe: 0.0,
            trek: false,
            trek_faction: None,
        });
        for k in 0..26 {
            let a = k as f32 / 26.0 * std::f32::consts::TAU;
            let life = 4.0 + (k % 5) as f32 * 0.4;
            self.particles.push(Particle {
                pos: base + vec3(-3.0, 1.0, 0.0),
                vel: vec3(a.cos() * 0.9, 0.4 + (k % 3) as f32 * 0.35, a.sin() * 0.9),
                life,
                max_life: life,
                size: 0.09 + (k % 4) as f32 * 0.03,
                color: Color::new(1.0, 0.55, 0.15, 1.0),
                gravity: 0.2,
                drag: 0.5,
            });
        }
        self.player.recoil = 0.9;
        self.player.damage_flash = 0.15;
        self.push_toast("SPECIAL WEAPONS DALEK DESTROYED +350");
    }
}

fn composition(wave: u32) -> Vec<EnemyKind> {
    let mut v = Vec::new();
    match wave {
        1 => v.extend([EnemyKind::Drone; 3]),
        2 => {
            v.extend([EnemyKind::Drone; 6]);
            v.extend([EnemyKind::Recon; 2]);
            v.push(EnemyKind::Silver);
        }
        3 => {
            v.extend([EnemyKind::Drone; 4]);
            v.extend([EnemyKind::Silver; 2]);
            v.extend([EnemyKind::Recon; 2]);
            v.push(EnemyKind::Sentinel);
            v.push(EnemyKind::Marksman);
            v.push(EnemyKind::RomulanScout);
        }
        4 => {
            v.extend([EnemyKind::Drone; 4]);
            v.extend([EnemyKind::Silver; 2]);
            v.push(EnemyKind::Special);
            v.extend([EnemyKind::Recon; 2]);
            v.push(EnemyKind::Heavy);
            v.push(EnemyKind::Sentinel);
            v.push(EnemyKind::Klingon);
            v.push(EnemyKind::RomulanScout);
            v.push(EnemyKind::GornWarrior);
        }
        _ => {
            v.extend([EnemyKind::Drone; 3]);
            v.extend([EnemyKind::Silver; 2]);
            v.push(EnemyKind::Special);
            v.extend([EnemyKind::Recon; 2]);
            v.push(EnemyKind::Heavy);
            v.push(EnemyKind::Sentinel);
            v.push(EnemyKind::Marksman);
            v.push(EnemyKind::Klingon);
            v.push(EnemyKind::RomulanCommander);
            v.push(EnemyKind::GornWarrior);
            v.push(EnemyKind::Supreme);
        }
    }
    v
}

fn steer_around(world: &World, pos: Vec3, desired: Vec2, radius: f32) -> Vec2 {
    if desired.length_squared() < 1e-6 {
        return desired;
    }
    let probe = pos + vec3(desired.x, 0.0, desired.y) * 1.5;
    if !world.point_blocked(probe, radius + 0.2) {
        return desired;
    }
    for step in 1..=6 {
        let a = step as f32 * 0.28;
        for sign in [1.0f32, -1.0] {
            let (s, c) = (a * sign).sin_cos();
            let cand = vec2(desired.x * c - desired.y * s, desired.x * s + desired.y * c);
            let probe = pos + vec3(cand.x, 0.0, cand.y) * 1.5;
            if !world.point_blocked(probe, radius + 0.2) {
                return cand;
            }
        }
    }
    desired
}

/// The Sentinel's shield covers a 70-degree frontal cone (35 degrees either
/// side of its facing). `shot_dir` is the travel direction of the player's
/// beam, so the incoming direction is its opposite.
fn sentinel_shield_blocks(e: &Enemy, shot_dir: Vec3) -> bool {
    let incoming = vec3(-shot_dir.x, 0.0, -shot_dir.z).normalize_or_zero();
    if incoming.length_squared() < 1e-6 {
        return false;
    }
    let forward = vec3(e.yaw.sin(), 0.0, e.yaw.cos());
    incoming.dot(forward) > 35.0f32.to_radians().cos()
}

fn install_hold_progress(hold: f32, dist: f32, dt: f32) -> f32 {
    if dist < CHANNEL_INSTALL_RADIUS {
        (hold + dt).min(20.0)
    } else {
        0.0
    }
}

struct HitSpheres {
    body: Vec3,
    body_radius: f32,
    head: Vec3,
    head_radius: f32,
}

/// Per-kind hit volumes. The tall Red Dwarf guards need head/body spheres
/// higher than the Dalek defaults, otherwise shots at their visible upper
/// bodies pass straight through.
fn enemy_hit_spheres(e: &Enemy) -> HitSpheres {
    let s = e.scale;
    let (body_y, body_r, head_y, head_z, head_r) = match e.kind {
        EnemyKind::Simulant => (1.00, 0.62, 1.80, 0.02, 0.34),
        EnemyKind::Inquisitor => (1.45, 1.10, 2.20, 0.00, 0.48),
        _ => (0.80, 0.52, 1.40, 0.22, 0.24),
    };
    let rot = Mat4::from_rotation_y(e.yaw);
    HitSpheres {
        body: e.pos + Vec3::Y * (body_y * s),
        body_radius: body_r * s,
        head: e.pos + rot.transform_vector3(vec3(0.0, head_y * s, head_z * s)),
        head_radius: head_r * s,
    }
}

fn enemy_attack_sfx(kind: EnemyKind) -> Sfx {
    match kind {
        EnemyKind::Polymorph => Sfx::PolymorphAttack,
        EnemyKind::Simulant => Sfx::SimulantAttack,
        EnemyKind::Gelf => Sfx::GelfAttack,
        EnemyKind::WaxDroid => Sfx::WaxDroidAttack,
        EnemyKind::Skutter => Sfx::SkutterAttack,
        EnemyKind::Inquisitor => Sfx::InquisitorAttack,
        _ => Sfx::DalekShot,
    }
}

fn att(dist: f32) -> f32 {
    (1.0 / (1.0 + dist * 0.10)).clamp(0.18, 1.0)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Approximate outward normal of whatever surface a hitscan struck.
fn surface_normal(world: &World, point: Vec3, dir: Vec3) -> Vec3 {
    let eps = 0.12;
    if point.x <= -world.half_x + eps {
        return Vec3::X;
    }
    if point.x >= world.half_x - eps {
        return -Vec3::X;
    }
    if point.z <= -world.half_z + eps {
        return Vec3::Z;
    }
    if point.z >= world.half_z - eps {
        return -Vec3::Z;
    }
    if point.y <= eps {
        return Vec3::Y;
    }
    if point.y >= world.wall_h - eps {
        return -Vec3::Y;
    }

    let mut best: Option<(f32, Vec3)> = None;
    for a in &world.obstacles {
        let clamped = point.clamp(a.min, a.max);
        if (point - clamped).length() > 0.45 {
            continue;
        }
        let faces = [
            ((point.x - a.min.x).abs(), -Vec3::X),
            ((a.max.x - point.x).abs(), Vec3::X),
            ((point.y - a.min.y).abs(), -Vec3::Y),
            ((a.max.y - point.y).abs(), Vec3::Y),
            ((point.z - a.min.z).abs(), -Vec3::Z),
            ((a.max.z - point.z).abs(), Vec3::Z),
        ];
        for (dist, n) in faces {
            if best.map_or(true, |(bd, _)| dist < bd) {
                best = Some((dist, n));
            }
        }
    }
    if let Some((_, n)) = best {
        return n;
    }
    -dir
}

fn angle_lerp(a: f32, b: f32, t: f32) -> f32 {
    let mut d =
        (b - a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI;
    if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    a + d * t.clamp(0.0, 1.0)
}

fn wrap_angle(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Aabb, DeckStyle};

    fn test_world() -> World {
        World {
            half_x: 18.5,
            half_z: 12.5,
            wall_h: 4.8,
            obstacles: vec![Aabb {
                min: vec3(-1.0, 0.0, -1.0),
                max: vec3(1.0, 2.0, 1.0),
            }],
            meshes: Vec::new(),
            glows: Vec::new(),
            vents: Vec::new(),
            crates: Vec::new(),
            player_spawn: Vec3::ZERO,
            nav_console: None,
            enemy_spawn_markers: Vec::new(),
            channel: None,
            deck_style: DeckStyle::Original,
            landmarks: Vec::new(),
            secrets: Vec::new(),
        }
    }

    #[test]
    fn truce_requires_favor_and_hostility_overrides_it() {
        let mut g = Game::new(Vec3::ZERO, Difficulty::Standard, 1);
        g.add_favor(Faction::Klingon, 6.0);
        assert!(g.faction_truce(Faction::Klingon));
        assert!(!g.faction_truce(Faction::Romulan));
        g.provoke_faction(Faction::Klingon);
        assert!(!g.faction_truce(Faction::Klingon));
        assert!(g.favor_factions()[0] < 0.01);
    }

    #[test]
    fn provoking_a_patrol_makes_that_faction_hostile() {
        let mut g = Game::new(Vec3::ZERO, Difficulty::Standard, 1);
        assert!(!g.faction_hostile(Faction::Klingon));
        assert!(!g.faction_hostile(Faction::Romulan));
        g.provoke_faction(Faction::Klingon);
        assert!(g.faction_hostile(Faction::Klingon));
        assert!(!g.faction_hostile(Faction::Romulan));
        assert!(!g.faction_hostile(Faction::Gorn));
    }

    #[test]
    fn wall_and_crate_normals_face_outward() {
        let w = test_world();
        assert_eq!(surface_normal(&w, vec3(-18.5, 1.0, 0.0), Vec3::X), Vec3::X);
        assert_eq!(surface_normal(&w, vec3(18.5, 1.0, 0.0), -Vec3::X), -Vec3::X);
        assert_eq!(surface_normal(&w, vec3(0.0, 0.1, 0.0), Vec3::Y), Vec3::Y);
        assert_eq!(surface_normal(&w, vec3(0.0, 4.8, 0.0), -Vec3::Y), -Vec3::Y);
        // crate side and top faces
        assert_eq!(surface_normal(&w, vec3(-1.0, 1.0, 0.0), Vec3::X), -Vec3::X);
        assert_eq!(surface_normal(&w, vec3(0.0, 2.0, 0.0), Vec3::Y), Vec3::Y);
    }

    #[test]
    fn ricochet_reflects_across_the_surface_normal() {
        let normal = -Vec3::X;
        let dir = Vec3::X;
        let bounce = dir - normal * (2.0 * dir.dot(normal));
        assert!((bounce - Vec3::NEG_X).length() < 1e-5);
    }

    fn test_enemy(kind: EnemyKind, yaw: f32) -> Enemy {
        Enemy {
            kind,
            pos: Vec3::ZERO,
            yaw,
            hp: 100.0,
            max_hp: 100.0,
            fire_timer: 0.0,
            windup: 0.0,
            spawn_t: 1.0,
            phase: 0.0,
            hit_flash: 0.0,
            shield_flash: 0.0,
            scale: 1.0,
            strafe_dir: 1.0,
            walk_phase: 0.0,
            move_amt: 0.0,
            aim_amt: 0.0,
            recoil: 0.0,
            lean: 0.0,
        }
    }

    #[test]
    fn sentinel_shield_covers_the_front_cone_only() {
        // Facing +Z. The player's beam travels the opposite way when the
        // player stands in front.
        let sentinel = test_enemy(EnemyKind::Sentinel, 0.0);
        assert!(sentinel_shield_blocks(&sentinel, -Vec3::Z));
        assert!(sentinel_shield_blocks(&sentinel, -vec3(0.5, 0.0, 0.866)));
        assert!(!sentinel_shield_blocks(&sentinel, Vec3::X));
        assert!(!sentinel_shield_blocks(&sentinel, Vec3::Z));
        assert!(!sentinel_shield_blocks(&sentinel, -vec3(0.707, 0.0, 0.707)));
    }

    #[test]
    fn red_dwarf_enemies_have_distinct_attack_sounds() {
        let expected = [
            (EnemyKind::Polymorph, Sfx::PolymorphAttack),
            (EnemyKind::Simulant, Sfx::SimulantAttack),
            (EnemyKind::Gelf, Sfx::GelfAttack),
            (EnemyKind::WaxDroid, Sfx::WaxDroidAttack),
            (EnemyKind::Skutter, Sfx::SkutterAttack),
            (EnemyKind::Inquisitor, Sfx::InquisitorAttack),
        ];
        for (kind, sfx) in expected {
            assert_eq!(enemy_attack_sfx(kind) as usize, sfx as usize);
        }
        assert_eq!(
            enemy_attack_sfx(EnemyKind::Drone) as usize,
            Sfx::DalekShot as usize
        );
    }

    #[test]
    fn channel_install_guidance_points_at_the_walkable_pad() {
        let install = vec3(0.0, 0.0, -4.2);
        let mut g = Game::new(Vec3::ZERO, Difficulty::Standard, 1);
        g.channel01 = Some(Channel01 {
            stage: ChannelStage::Install,
            install,
            exit: vec3(0.0, 0.0, -20.0),
            fuses_collected: 3,
            hold: 0.0,
            install_started: false,
            boss_spawned: false,
            spawn_timer: 0.0,
        });
        assert_eq!(g.channel_target().unwrap().0, install);
        let near = |p: Vec3| {
            let d = install - p;
            (d.x * d.x + d.z * d.z).sqrt() < CHANNEL_INSTALL_RADIUS
        };
        // The console collider stops the player around z=-4.9, and the pad is
        // reachable from both the north and south sides.
        assert!(near(vec3(0.0, 0.0, -4.9)));
        assert!(near(vec3(0.0, 0.0, -7.2)));
        assert!(!near(vec3(0.0, 0.0, -10.0)));
    }

    #[test]
    fn tall_guards_have_hit_spheres_at_visible_height() {
        let mut simulant = test_enemy(EnemyKind::Simulant, 0.0);
        simulant.scale = kind_stats(EnemyKind::Simulant).scale;
        let simulant_hit = enemy_hit_spheres(&simulant);
        let simulant_top = simulant_hit.head.y + simulant_hit.head_radius;
        assert!(
            simulant_top > 2.30,
            "Simulant hit spheres stop at {simulant_top}"
        );
        let mut inquisitor = test_enemy(EnemyKind::Inquisitor, 0.0);
        inquisitor.scale = kind_stats(EnemyKind::Inquisitor).scale;
        let inquisitor_hit = enemy_hit_spheres(&inquisitor);
        let inquisitor_top = inquisitor_hit.head.y + inquisitor_hit.head_radius;
        assert!(
            inquisitor_top > 3.95,
            "Inquisitor hit spheres stop at {inquisitor_top}"
        );
        let dalek = test_enemy(EnemyKind::Drone, 0.0);
        let dalek_hit = enemy_hit_spheres(&dalek);
        assert!((dalek_hit.head.y - 1.40).abs() < 1e-5);
        assert!((dalek_hit.head_radius - 0.24).abs() < 1e-5);
    }

    #[test]
    fn install_hold_resets_when_the_player_leaves_holly() {
        assert!((install_hold_progress(4.0, 2.0, 0.5) - 4.5).abs() < 1e-5);
        assert_eq!(install_hold_progress(4.0, 9.0, 0.5), 0.0);
        assert!((install_hold_progress(19.8, 2.0, 0.5) - 20.0).abs() < 1e-5);
    }

    #[test]
    fn channel_one_selects_the_bazookoid_and_scales_small_hud_text() {
        let mut g = Game::new(Vec3::ZERO, Difficulty::Standard, 1);
        assert_eq!(g.weapon, PlayerWeapon::Phaser);
        assert_eq!(PlayerWeapon::for_channel(1), PlayerWeapon::Bazookoid);
        assert_eq!(PlayerWeapon::for_channel(2), PlayerWeapon::Phaser);
        assert!((g.hud_scale(2.0) - 2.0).abs() < 1e-6);
        g.channel01 = Some(Channel01 {
            stage: ChannelStage::Fuses,
            install: Vec3::ZERO,
            exit: Vec3::ZERO,
            fuses_collected: 0,
            hold: 0.0,
            install_started: false,
            boss_spawned: false,
            spawn_timer: 0.0,
        });
        assert!((g.hud_scale(2.0) - 2.5).abs() < 1e-6);
        assert!((g.hud_scale(5.0) - 5.0).abs() < 1e-6);
    }

    #[test]
    fn new_variants_enter_after_the_opening_waves() {
        for wave in 1..=2 {
            let comp = composition(wave);
            assert!(!comp.contains(&EnemyKind::Sentinel));
            assert!(!comp.contains(&EnemyKind::Marksman));
        }
        assert!(composition(3).contains(&EnemyKind::Sentinel));
        assert!(composition(3).contains(&EnemyKind::Marksman));
        assert!(composition(4).contains(&EnemyKind::Sentinel));
        assert!(composition(5).contains(&EnemyKind::Sentinel));
        assert!(composition(5).contains(&EnemyKind::Marksman));
    }
}
