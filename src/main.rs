mod assets;
mod audio;
mod campaign;
mod dalek;
mod font;
mod game;
mod gfx;
mod humanoid;
mod models;
mod obj;
mod rdguard;
mod rng;
mod romulan;
mod settings;
mod textures;
mod tribbles;
mod ui;
mod upgrades;
mod world;

use macroquad::prelude::*;

use assets::Assets;
use audio::{Audio, Sfx};
use campaign::{Branch, Campaign, CampaignArena, Crew, MissionKind};
use game::{ChannelStage, Game, InputState, MAX_WAVES, Outcome};
use gfx::{pal, with_alpha};
use models::EnemyKind;
use rng::Rng;
use settings::{Difficulty, FactionPresence, RunStats, ScoreEntry, Scores, Settings};
use ui::Menu;
use world::{DeckStyle, World};

fn window_conf() -> macroquad::conf::Conf {
    let (mut width, mut height) = (1280, 720);
    if let Ok(size) = std::env::var("RD_WINDOW_SIZE") {
        if let Some((w, h)) = size.split_once('x') {
            if let (Ok(w), Ok(h)) = (w.parse::<i32>(), h.parse::<i32>()) {
                width = w.clamp(640, 7680);
                height = h.clamp(360, 4320);
            }
        }
    }
    let mut platform = macroquad::miniquad::conf::Platform::default();
    if std::env::var("RD_NO_VSYNC").is_ok() {
        platform.swap_interval = Some(0);
    }
    macroquad::conf::Conf {
        miniquad_conf: Conf {
            window_title: "RED DWARF // DALEK INCURSION".to_owned(),
            window_width: width,
            window_height: height,
            high_dpi: false,
            window_resizable: true,
            sample_count: 4,
            platform,
            ..Default::default()
        },
        update_on: None,
        default_filter_mode: FilterMode::Linear,
        draw_call_vertex_capacity: 262_144,
        draw_call_index_capacity: 393_216,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Screen {
    Welcome,
    DeckStyles,
    CrewSelect,
    DeckMap,
    Briefing,
    Help,
    Settings,
    Scores,
    Playing,
    Paused,
    Intermission,
    GameOver,
    Victory,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Arena {
    CargoBay,
    DriveRoom,
    ObservationDeck,
    EngineRoom,
    DieselDecks,
}

impl Arena {
    fn label(self) -> &'static str {
        match self {
            Arena::CargoBay => "CARGO BAY 3",
            Arena::DriveRoom => "DRIVE ROOM",
            Arena::ObservationDeck => "OBSERVATION DECK",
            Arena::EngineRoom => "ENGINE ROOM",
            Arena::DieselDecks => "DIESEL DECKS",
        }
    }

    fn hud(self) -> &'static str {
        match self {
            Arena::CargoBay => "DECK 3 // CARGO BAY",
            Arena::DriveRoom => "DECK 2 // DRIVE ROOM",
            Arena::ObservationDeck => "DECK 1 // OBSERVATION DECK",
            Arena::EngineRoom => "DECK 6 // ENGINE ROOM",
            Arena::DieselDecks => "CHANNEL 01 // RED DWARF",
        }
    }
}

struct CaptureScript {
    step: usize,
    timer: f32,
    waiting: bool,
    dir: String,
}

struct RoomShotScript {
    step: usize,
    timer: f32,
    waiting: bool,
    dir: String,
}

const ROOM_SHOTS: [(&str, Vec3, f32, f32); 9] = [
    ("cargo_bay", vec3(2.6, 0.0, 15.1), -2.35, 0.10),
    (
        "cargo_claw",
        vec3(0.0, 0.0, 15.2),
        std::f32::consts::PI,
        0.52,
    ),
    ("cargo_gantry", vec3(3.8, 4.4, 20.9), 0.0, -0.28),
    ("bunk_room", vec3(-9.0, 0.0, 16.5), -1.30, -0.03),
    (
        "observation_deck",
        vec3(0.0, 0.0, 5.1),
        std::f32::consts::PI,
        -0.02,
    ),
    (
        "laundry",
        vec3(12.0, 0.0, 8.5),
        std::f32::consts::FRAC_PI_2,
        -0.02,
    ),
    ("galley", vec3(-10.0, 0.0, -4.5), -1.57, -0.02),
    ("drive_room", vec3(0.0, 0.0, -0.8), 0.0, -0.04),
    ("engine_room", vec3(-4.5, 0.0, -13.3), 1.15, -0.02),
];

struct App {
    assets: Assets,
    audio: Audio,
    settings: Settings,
    scores: Scores,
    world: World,
    game: Game,
    arena: Arena,
    campaign: Option<Campaign>,
    campaign_has_save: bool,
    crew_choice: usize,
    crew_rects: Vec<Rect>,
    deck_choice: usize,
    deck_rects: Vec<Rect>,
    rng: Rng,
    screen: Screen,
    return_screen: Screen,
    welcome_menu: Menu,
    deck_styles_menu: Menu,
    deck_style: DeckStyle,
    pause_menu: Menu,
    over_menu: Menu,
    over_title: &'static str,
    victory_menu: Menu,
    scores_menu: Menu,
    briefing_t: f32,
    settings_index: usize,
    settings_rects: Vec<Rect>,
    intermission_timer: f32,
    draft_index: usize,
    draft_rects: Vec<Rect>,
    last_stats: RunStats,
    new_high_score: bool,
    time: f32,
    mouse_locked: bool,
    mouse_skip: i32,
    capture: Option<CaptureScript>,
    room_shots: Option<RoomShotScript>,
    pending_shot: Option<String>,
    autoplay: bool,
    autoplay_timer: f32,
    autoplay_log: f32,
    autoplay_fps_samples: Vec<f32>,
    autoplay_path: Vec<Vec3>,
    autoplay_goal: Vec3,
    autoplay_path_timer: f32,
    patrol_index: usize,
    scene_target: Option<RenderTarget>,
    scene_target_size: (u32, u32),
    fps: f32,
    fps_window: f32,
    fps_frames: u32,
}

impl App {
    fn new(assets: Assets, audio: Audio, mut settings: Settings, scores: Scores) -> Self {
        if std::env::var("RD_SHOW_FPS").is_ok() {
            settings.show_fps = true;
        }
        if let Ok(v) = std::env::var("RD_RENDER_SCALE") {
            if let Ok(v) = v.parse::<f32>() {
                settings.render_scale = v.clamp(0.5, 1.0);
            }
        }
        if std::env::var("RD_MUTE_AUDIO").is_ok() {
            settings.music = 0.0;
            settings.sfx = 0.0;
        }
        if let Ok(v) = std::env::var("RD_FACTION_PRESENCE") {
            settings.faction_presence = match v.to_ascii_lowercase().as_str() {
                "off" => FactionPresence::Off,
                "full" => FactionPresence::Full,
                _ => FactionPresence::Cameo,
            };
        }
        let mut rng = std::env::var("RD_SEED")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .map(Rng::new)
            .unwrap_or_else(Rng::from_entropy);
        let deck_style = std::env::var("RD_DECK_STYLE")
            .ok()
            .and_then(|value| DeckStyle::parse(&value))
            .unwrap_or_default();
        let world = World::generate(&assets.tex, &mut rng);
        let game = Game::new(world.player_spawn, settings.difficulty, rng.next_u64());
        let campaign_has_save = Campaign::exists();
        Self {
            assets,
            audio,
            settings,
            scores,
            world,
            game,
            arena: Arena::CargoBay,
            campaign: None,
            campaign_has_save,
            crew_choice: 0,
            crew_rects: Vec::new(),
            deck_choice: 0,
            deck_rects: Vec::new(),
            rng,
            screen: Screen::Welcome,
            return_screen: Screen::Welcome,
            welcome_menu: Menu::new(&[
                "CHANNEL 01",
                "STYLE LAB",
                "MINI-SEASON",
                "FREE PLAY",
                "FIELD MANUAL",
                "SETTINGS",
                "SERVICE RECORD",
                "QUIT",
            ]),
            deck_styles_menu: Menu::new(&[
                DeckStyle::Original.label(),
                DeckStyle::Doom.label(),
                DeckStyle::Portal.label(),
                "BACK",
            ]),
            deck_style,
            pause_menu: Menu::new(&[
                "RESUME",
                "SETTINGS",
                "FIELD MANUAL",
                "RESTART MISSION",
                "ABORT TO TITLE",
            ]),
            over_menu: Menu::new(&["RETRY MISSION", "SERVICE RECORD", "TITLE SCREEN"]),
            over_title: "EXTERMINATED",
            victory_menu: Menu::new(&["NEW MISSION", "SERVICE RECORD", "TITLE SCREEN"]),
            scores_menu: Menu::new(&["BACK"]),
            briefing_t: 0.0,
            settings_index: 0,
            settings_rects: Vec::new(),
            intermission_timer: 0.0,
            draft_index: 0,
            draft_rects: Vec::new(),
            last_stats: RunStats::default(),
            new_high_score: false,
            time: 0.0,
            mouse_locked: false,
            mouse_skip: 0,
            capture: None,
            room_shots: None,
            pending_shot: None,
            autoplay: std::env::var("RD_CHANNEL01_PATROL").is_ok(),
            autoplay_timer: 0.0,
            autoplay_log: 0.0,
            autoplay_fps_samples: Vec::new(),
            autoplay_path: Vec::new(),
            autoplay_goal: Vec3::ZERO,
            autoplay_path_timer: 0.0,
            patrol_index: 0,
            scene_target: None,
            scene_target_size: (0, 0),
            fps: 0.0,
            fps_window: 0.0,
            fps_frames: 0,
        }
    }

    fn apply_volumes(&mut self) {
        self.audio.set_music_volume(self.settings.music);
        self.audio.set_sfx_volume(self.settings.sfx);
    }

    fn autoplay_fps_summary(&self) -> String {
        if self.autoplay_fps_samples.is_empty() {
            return "n/a".to_owned();
        }
        let mut v = self.autoplay_fps_samples.clone();
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        format!(
            "min {:.0} / median {:.0} / max {:.0}",
            v[0],
            v[v.len() / 2],
            v[v.len() - 1]
        )
    }

    fn lock_mouse(&mut self) {
        if !self.mouse_locked {
            set_cursor_grab(true);
            show_mouse(false);
            self.mouse_locked = true;
            self.mouse_skip = 2;
        }
    }

    fn unlock_mouse(&mut self) {
        if self.mouse_locked {
            set_cursor_grab(false);
            show_mouse(true);
            self.mouse_locked = false;
        }
    }

    fn choose_arena(&mut self) -> Arena {
        match std::env::var("RD_ARENA").ok().as_deref() {
            Some("drive") => Arena::DriveRoom,
            Some("cargo") => Arena::CargoBay,
            Some("observation") | Some("obs") => Arena::ObservationDeck,
            Some("engine") | Some("engine_room") => Arena::EngineRoom,
            Some("diesel") | Some("channel01") => Arena::DieselDecks,
            _ => match self.rng.usize(4) {
                0 => Arena::CargoBay,
                1 => Arena::DriveRoom,
                2 => Arena::ObservationDeck,
                _ => Arena::EngineRoom,
            },
        }
    }

    fn generate_world(&mut self, arena: Arena) -> World {
        match arena {
            Arena::CargoBay => World::generate(&self.assets.tex, &mut self.rng),
            Arena::DriveRoom => World::generate_drive_room(&self.assets.tex, &mut self.rng),
            Arena::ObservationDeck => {
                World::generate_observation_deck(&self.assets.tex, &mut self.rng)
            }
            Arena::EngineRoom => World::generate_engine_room(&self.assets.tex, &mut self.rng),
            Arena::DieselDecks => World::generate_diesel_decks(&self.assets.tex, &mut self.rng),
        }
    }

    fn start_channel01(&mut self) {
        self.start_channel01_style(self.deck_style);
    }

    fn start_channel01_style(&mut self, style: DeckStyle) {
        self.deck_style = style;
        self.campaign = None;
        self.arena = Arena::DieselDecks;
        self.world =
            World::generate_diesel_decks_with_style(&self.assets.tex, &mut self.rng, style);
        self.game = Game::new(
            self.world.player_spawn,
            self.settings.difficulty,
            self.rng.next_u64(),
        );
        self.game.set_faction_presence(FactionPresence::Off);
        self.game.start_channel01(&self.world, &self.audio);
        self.game.set_arena_label(style.hud());
        if std::env::var("RD_SKIP_INTRO").is_ok() {
            // Skip the intro cards, not the objective state: Channel 01's
            // fuse pickups are part of start_channel01 and must survive.
            self.game.clear_toasts();
            self.game.wave_banner = 0.0;
        }
        if let Ok(spec) = std::env::var("RD_CAMERA_AT") {
            let v: Vec<f32> = spec
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter_map(|s| s.parse().ok())
                .collect();
            if v.len() >= 5 {
                self.game.player.pos = vec3(v[0], v[1], v[2]);
                self.game.player.yaw = v[3];
                self.game.player.pitch = v[4];
                self.game.player.on_ground = true;
            }
        }
        if std::env::var("RD_RD_GUARD_TEST").is_ok() {
            self.game.setup_rd_guard_showcase(&self.world);
        }
        self.last_stats = RunStats::default();
        self.new_high_score = false;
        self.briefing_t = 0.0;
        self.intermission_timer = 0.0;
        self.screen = Screen::Playing;
        self.lock_mouse();
    }

    fn start_new_run(&mut self, briefing: bool) {
        self.campaign = None;
        self.arena = self.choose_arena();
        self.world = self.generate_world(self.arena);
        self.game = Game::new(
            self.world.player_spawn,
            self.settings.difficulty,
            self.rng.next_u64(),
        );
        self.game.set_arena_label(self.arena.hud());
        self.game.set_objective_anchor(self.world.nav_console);
        self.game
            .set_faction_presence(self.settings.faction_presence);
        if let Ok(spec) = std::env::var("RD_CAMERA_AT") {
            let v: Vec<f32> = spec
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter_map(|s| s.parse().ok())
                .collect();
            if v.len() >= 5 {
                self.game.player.pos = vec3(v[0], v[1], v[2]);
                self.game.player.yaw = v[3];
                self.game.player.pitch = v[4];
                self.game.player.on_ground = true;
            }
        }
        if std::env::var("RD_TRIBBLE_TEST").is_ok() {
            for i in 0..10 {
                let a = i as f32 / 10.0 * std::f32::consts::TAU;
                let pos = self.world.player_spawn + vec3(a.cos() * 2.8, 0.0, -4.0 + a.sin() * 2.2);
                self.game.tribbles.spawn_at(pos, &self.world, &mut self.rng);
            }
        }
        if std::env::var("RD_ROMULAN_TEST").is_ok() {
            self.game.setup_romulan_showcase(&self.world);
        }
        if std::env::var("RD_MODEL_TEST").is_ok() {
            self.game.setup_model_showcase(&self.world);
        }
        self.last_stats = RunStats::default();
        self.new_high_score = false;
        self.intermission_timer = 0.0;
        self.briefing_t = 0.0;
        if briefing {
            self.screen = Screen::Briefing;
            self.unlock_mouse();
        } else {
            self.game.start_wave(1, &self.audio);
            self.screen = Screen::Playing;
            self.lock_mouse();
        }
    }

    fn start_stealth_run(&mut self) {
        self.campaign = None;
        self.arena = Arena::ObservationDeck;
        self.world = self.generate_world(self.arena);
        self.game = Game::new(
            self.world.player_spawn,
            self.settings.difficulty,
            self.rng.next_u64(),
        );
        self.game.set_arena_label(self.arena.hud());
        self.game.set_faction_presence(FactionPresence::Off);
        self.game.start_stealth(&self.audio);
        self.last_stats = RunStats::default();
        self.new_high_score = false;
        self.intermission_timer = 0.0;
        self.briefing_t = 0.0;
        self.screen = Screen::Playing;
        self.lock_mouse();
    }

    fn start_or_resume_campaign(&mut self) {
        if let Some(campaign) = Campaign::load() {
            self.campaign = Some(campaign);
            self.campaign_has_save = true;
            self.open_deck_map();
        } else {
            self.campaign = Some(Campaign::new(self.rng.next_u64()));
            self.campaign_has_save = false;
            self.deck_choice = 0;
            self.screen = Screen::CrewSelect;
            self.unlock_mouse();
        }
    }

    fn start_campaign_autoplay(&mut self) {
        let mut campaign = Campaign::new(self.rng.next_u64());
        let crew = match std::env::var("RD_CAMPAIGN_CREW").ok().as_deref() {
            Some("rimmer") => Crew::Rimmer,
            Some("cat") => Crew::Cat,
            Some("kryten") => Crew::Kryten,
            _ => Crew::Lister,
        };
        campaign.crew = crew;
        campaign.max_health = 100.0 + crew.max_hull_bonus();
        campaign.health = campaign.max_health;
        if let Ok(step) = std::env::var("RD_CAMPAIGN_STEP") {
            if let Ok(step) = step.parse::<u8>() {
                campaign.step = step.min(4);
                if campaign.step >= 1 {
                    campaign.branch = Some(Branch::DriveRoom);
                }
            }
        }
        if std::env::var("RD_ESCAPE_TEST").is_ok() {
            campaign.step = 3;
            campaign.branch = Some(Branch::DriveRoom);
        }
        if std::env::var("RD_SALVAGE_TEST").is_ok() {
            campaign.step = 2;
            campaign.branch = Some(Branch::DriveRoom);
        }
        self.campaign = Some(campaign);
        self.campaign_has_save = false;
        self.open_deck_map();
    }

    fn confirm_crew(&mut self) {
        let crew = Crew::from_index(self.crew_choice);
        if let Some(campaign) = &mut self.campaign {
            campaign.crew = crew;
            campaign.max_health = 100.0 + crew.max_hull_bonus();
            campaign.health = campaign.max_health;
            campaign.save();
        }
        self.campaign_has_save = true;
        self.open_deck_map();
    }

    fn open_deck_map(&mut self) {
        self.deck_choice = 0;
        self.deck_rects.clear();
        self.screen = Screen::DeckMap;
        self.unlock_mouse();
    }

    fn commit_campaign_from_game(&mut self) {
        if let Some(c) = &mut self.campaign {
            c.score = self.game.score;
            c.kills = self.game.kills;
            c.health = self.game.player.health;
            c.max_health = self.game.player.max_health;
            c.run_time = self.game.run_time;
            c.picks = self.game.loadout.picked;
            c.tribbles_petted = self.game.tribbles.petted;
            c.tribbles_popped = self.game.tribbles.popped;
            c.tribbles_absorbed = self.game.tribbles.absorbed;
            c.hostile = self.game.hostile_factions();
            c.favor = self.game.favor_factions();
        }
    }

    fn start_campaign_node(&mut self) {
        let Some(campaign) = self.campaign.as_ref() else {
            self.screen = Screen::Welcome;
            return;
        };
        if campaign.step == 1 && campaign.branch.is_none() {
            self.open_deck_map();
            return;
        }
        let step = campaign.step;
        let branch = campaign.branch;
        let total = campaign.total;
        let seed = campaign.seed;
        let score = campaign.score;
        let kills = campaign.kills;
        let run_time = campaign.run_time;
        let picks = campaign.picks;
        let max_health = campaign.max_health;
        let health = campaign.health;
        let crew = campaign.crew;
        let tribbles_petted = campaign.tribbles_petted;
        let tribbles_popped = campaign.tribbles_popped;
        let tribbles_absorbed = campaign.tribbles_absorbed;
        let hostile = campaign.hostile;
        let favor = campaign.favor;
        let node = campaign::CampaignNode::for_step(step, branch);
        let arena = match node.arena {
            CampaignArena::CargoBay => Arena::CargoBay,
            CampaignArena::DriveRoom => Arena::DriveRoom,
            CampaignArena::ObservationDeck => Arena::ObservationDeck,
            CampaignArena::EngineRoom => Arena::EngineRoom,
        };
        self.arena = arena;
        self.world = self.generate_world(arena);
        let mut game = Game::new(
            self.world.player_spawn,
            self.settings.difficulty,
            seed ^ step as u64,
        );
        game.score = score;
        game.kills = kills;
        game.run_time = run_time;
        game.restore_picks(&picks);
        if step == 0 && picks.iter().all(|v| *v == 0) {
            game.apply_upgrade_silent(crew.starter_upgrade());
        }
        game.player.max_health = max_health.max(100.0);
        game.player.health = health.clamp(1.0, game.player.max_health);
        game.set_crew(crew);
        game.tribbles.petted = tribbles_petted;
        game.tribbles.popped = tribbles_popped;
        game.tribbles.absorbed = tribbles_absorbed;
        game.set_hostile_factions(hostile);
        game.set_favor_factions(favor);
        let label = arena.hud();
        game.set_arena_label(label);
        game.set_campaign_progress(step + 1, total);
        game.set_faction_presence(self.settings.faction_presence);
        game.set_engine_hazards(node.arena == CampaignArena::EngineRoom);
        let anchor = match node.arena {
            CampaignArena::ObservationDeck => Some(vec3(0.0, 1.0, 3.0)),
            CampaignArena::EngineRoom => Some(vec3(0.0, 1.0, 5.0)),
            _ => self.world.nav_console,
        };
        game.set_objective_anchor(anchor);
        game.set_rescue_pos(if node.mission == MissionKind::Rescue {
            Some(vec3(0.0, 0.0, 2.0))
        } else {
            None
        });
        game.set_escape_exit(vec3(0.0, 0.0, -11.8));
        if node.mission == MissionKind::Escort {
            let start = self.world.player_spawn + Vec3::Y;
            let target = vec3(0.0, 1.0, -self.world.half_z + 2.0);
            game.set_escort_path(start, target);
        }
        let mission = if std::env::var("RD_ESCAPE_TEST").is_ok()
            && node.mission == MissionKind::Hack
        {
            MissionKind::Escape
        } else if std::env::var("RD_SALVAGE_TEST").is_ok() && node.mission == MissionKind::Escort {
            MissionKind::Salvage
        } else {
            node.mission
        };
        game.start_campaign_mission(node.wave, mission, &self.audio);
        self.game = game;
        self.last_stats = RunStats::default();
        self.new_high_score = false;
        self.intermission_timer = 0.0;
        if let Some(c) = &mut self.campaign {
            c.save();
        }
        self.campaign_has_save = true;
        self.screen = Screen::Playing;
        self.lock_mouse();
    }

    fn advance_campaign_after_intermission(&mut self) {
        self.commit_campaign_from_game();
        if let Some(c) = &mut self.campaign {
            c.advance();
            c.save();
        }
        self.campaign_has_save = true;
        self.open_deck_map();
    }

    fn deploy(&mut self) {
        if self.game.wave == 0 {
            self.game.start_wave(1, &self.audio);
        }
        self.screen = Screen::Playing;
        self.lock_mouse();
        self.audio.play(Sfx::UiSelect);
    }

    fn enter_pause(&mut self) {
        if self.screen == Screen::Playing {
            self.screen = Screen::Paused;
            self.pause_menu.selected = 0;
            self.unlock_mouse();
            self.audio.play(Sfx::UiSelect);
        }
    }

    fn resume(&mut self) {
        self.screen = Screen::Playing;
        self.lock_mouse();
        self.audio.play(Sfx::UiBack);
    }

    fn go_title(&mut self) {
        self.screen = Screen::Welcome;
        self.unlock_mouse();
        self.welcome_menu.selected = 0;
    }

    fn open_help(&mut self, from: Screen) {
        self.return_screen = from;
        self.screen = Screen::Help;
        self.unlock_mouse();
    }

    fn open_settings(&mut self, from: Screen) {
        self.return_screen = from;
        self.screen = Screen::Settings;
        self.settings_index = 0;
        self.unlock_mouse();
    }

    fn open_scores(&mut self, from: Screen) {
        self.return_screen = from;
        self.screen = Screen::Scores;
        self.scores_menu.selected = 0;
        self.unlock_mouse();
    }

    fn open_deck_styles(&mut self) {
        self.deck_styles_menu.selected = match self.deck_style {
            DeckStyle::Original => 0,
            DeckStyle::Doom => 1,
            DeckStyle::Portal => 2,
        };
        self.screen = Screen::DeckStyles;
        self.unlock_mouse();
    }

    fn go_back(&mut self) {
        self.screen = self.return_screen;
        if self.screen == Screen::Playing {
            self.lock_mouse();
        } else {
            self.unlock_mouse();
        }
    }

    fn enter_intermission(&mut self) {
        self.game.heal_between_waves();
        self.game.roll_draft();
        self.draft_index = 0;
        self.draft_rects.clear();
        self.screen = Screen::Intermission;
        self.intermission_timer = 0.0;
        self.unlock_mouse();
        self.audio.play(Sfx::Pickup);
    }

    fn next_wave(&mut self) {
        if self.campaign.is_some() {
            self.advance_campaign_after_intermission();
            return;
        }
        if self.game.wave < MAX_WAVES {
            self.game.start_wave(self.game.wave + 1, &self.audio);
            self.screen = Screen::Playing;
            self.lock_mouse();
        }
    }

    fn enter_game_over(&mut self) {
        self.over_title = "EXTERMINATED";
        self.last_stats = self.game.stats();
        self.new_high_score = if self.autoplay || self.capture.is_some() {
            false
        } else {
            self.scores.record(self.last_stats).is_some()
        };
        self.screen = Screen::GameOver;
        self.over_menu.selected = 0;
        self.unlock_mouse();
        self.audio.play(Sfx::DalekVoice);
        self.audio.play(Sfx::Explosion);
    }

    fn enter_victory(&mut self) {
        self.last_stats = self.game.stats();
        self.new_high_score = if self.autoplay || self.capture.is_some() {
            false
        } else {
            self.scores.record(self.last_stats).is_some()
        };
        self.screen = Screen::Victory;
        self.victory_menu.selected = 0;
        self.unlock_mouse();
        self.audio.play(Sfx::Victory);
    }

    fn adjust_setting(&mut self, row: usize, dir: f32) {
        match row {
            0 => {
                self.settings.sensitivity = (self.settings.sensitivity + dir * 0.1).clamp(0.2, 3.0);
            }
            1 => {
                self.settings.music = (self.settings.music + dir * 0.05).clamp(0.0, 1.0);
                self.audio.set_music_volume(self.settings.music);
            }
            2 => {
                self.settings.sfx = (self.settings.sfx + dir * 0.05).clamp(0.0, 1.0);
                self.audio.set_sfx_volume(self.settings.sfx);
            }
            3 => {
                let idx = self.settings.difficulty.index() as i32 + dir.signum() as i32;
                self.settings.difficulty = Difficulty::from_index(idx.rem_euclid(3) as usize);
                self.game.difficulty = self.settings.difficulty;
            }
            5 => {
                self.settings.show_fps = !self.settings.show_fps;
            }
            6 => {
                let options = [1.0f32, 0.75, 0.5];
                let current = options
                    .iter()
                    .position(|v| (*v - self.settings.render_scale).abs() < 0.01)
                    .unwrap_or(0);
                let next = (current as i32 + dir.signum() as i32).rem_euclid(options.len() as i32);
                self.settings.render_scale = options[next as usize];
            }
            7 => {
                let idx = self.settings.faction_presence.index() as i32 + dir.signum() as i32;
                self.settings.faction_presence =
                    FactionPresence::from_index(idx.rem_euclid(3) as usize);
            }
            _ => {}
        }
        self.audio.play(Sfx::UiMove);
    }

    fn toggle_fullscreen(&mut self) {
        self.settings.fullscreen = !self.settings.fullscreen;
        set_fullscreen(self.settings.fullscreen);
        self.audio.play(Sfx::UiMove);
    }

    fn finish_settings(&mut self) {
        self.settings.save();
        self.settings_index = 0;
        self.screen = self.return_screen;
        if self.screen == Screen::Playing {
            self.lock_mouse();
        } else {
            self.unlock_mouse();
        }
        self.audio.play(Sfx::UiSelect);
    }

    fn update_settings(&mut self) {
        let rows = 9;
        let mut moved = false;
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.settings_index = (self.settings_index + rows - 1) % rows;
            moved = true;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.settings_index = (self.settings_index + 1) % rows;
            moved = true;
        }
        if moved {
            self.audio.play(Sfx::UiMove);
        }
        if matches!(self.settings_index, 0..=3 | 5 | 6 | 7) {
            if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                self.adjust_setting(self.settings_index, -1.0);
            }
            if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                self.adjust_setting(self.settings_index, 1.0);
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            if self.settings_index == 4 {
                self.toggle_fullscreen();
            } else if self.settings_index == 5 {
                self.adjust_setting(5, 1.0);
            } else if self.settings_index == 6 {
                self.adjust_setting(6, 1.0);
            } else if self.settings_index == 7 {
                self.adjust_setting(7, 1.0);
            } else if self.settings_index == 8 {
                self.finish_settings();
                return;
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            self.finish_settings();
            return;
        }

        let m = ui::virtual_mouse();
        let (mx, my) = (m.x, m.y);
        let clicked = is_mouse_button_pressed(MouseButton::Left);
        if clicked {
            let rects = self.settings_rects.clone();
            for (i, r) in rects.iter().enumerate() {
                if mx >= r.x && mx <= r.x + r.w && my >= r.y && my <= r.y + r.h {
                    self.settings_index = i;
                    if i == 8 {
                        self.finish_settings();
                        return;
                    } else if i == 7 {
                        self.adjust_setting(7, 1.0);
                    } else if i == 6 {
                        self.adjust_setting(6, 1.0);
                    } else if i == 5 {
                        self.adjust_setting(5, 1.0);
                    } else if i == 4 {
                        self.toggle_fullscreen();
                    } else if i == 3 {
                        self.adjust_setting(3, 1.0);
                    } else {
                        let dir = if mx < r.x + r.w * 0.5 { -1.0 } else { 1.0 };
                        self.adjust_setting(i, dir);
                    }
                    break;
                }
            }
        }
    }

    /// Walk toward a world point, probing for a clear lane and sidestepping
    /// around crates, plinths and consoles instead of grinding into them.
    fn autoplay_next_waypoint(&mut self, goal: Vec3, dt: f32) -> Vec3 {
        // Close targets are collected/held directly; this avoids orbiting a
        // fuse pedestal or a moving boss on a grid waypoint.
        let near = goal - self.game.player.pos;
        if (near.x * near.x + near.z * near.z).sqrt() < 2.2 {
            self.autoplay_path.clear();
            return goal;
        }
        self.autoplay_path_timer -= dt;
        let goal_moved = (goal - self.autoplay_goal).length_squared() > 1.0;
        if self.autoplay_path.is_empty() || goal_moved || self.autoplay_path_timer <= 0.0 {
            self.autoplay_path = self.world.find_path(self.game.player.pos, goal, 0.40);
            self.autoplay_goal = goal;
            self.autoplay_path_timer = 2.0;
            if std::env::var("RD_AUTOPLAY_TRACE").is_ok() {
                println!(
                    "PATH goal=({:.1},{:.1}) from=({:.1},{:.1}) points={} next={:?}",
                    goal.x,
                    goal.z,
                    self.game.player.pos.x,
                    self.game.player.pos.z,
                    self.autoplay_path.len(),
                    self.autoplay_path.first()
                );
            }
        }
        while let Some(first) = self.autoplay_path.first().copied() {
            let d = first - self.game.player.pos;
            if (d.x * d.x + d.z * d.z).sqrt() < 0.55 {
                self.autoplay_path.remove(0);
            } else {
                break;
            }
        }
        self.autoplay_path.first().copied().unwrap_or(goal)
    }

    fn autoplay_move_toward(&mut self, target: Vec3) -> InputState {
        let eye = self.game.player.eye();
        let d = target - eye;
        let desired = d.x.atan2(-d.z);
        let pitch = (d.y / (d.x * d.x + d.z * d.z).sqrt().max(0.001)).atan();
        let side = if (self.time * 0.7).sin() >= 0.0 {
            1.0
        } else {
            -1.0
        };
        let mut chosen = desired;
        let mut clear = false;
        for off in [0.0f32, 0.55, -0.55, 1.1, -1.1, 1.7, -1.7, 2.4, -2.4] {
            let yaw = desired + off * side;
            let fwd = vec3(yaw.sin(), 0.0, -yaw.cos());
            if !self
                .world
                .point_blocked(self.game.player.pos + fwd * 1.2, 0.45)
            {
                chosen = yaw;
                clear = true;
                break;
            }
        }
        if !clear {
            chosen = desired + std::f32::consts::PI;
        }
        self.game.player.yaw = chosen;
        self.game.player.pitch = if (chosen - desired).abs() < 0.01 {
            pitch.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        InputState {
            forward: 1.0,
            strafe: 0.0,
            jump: false,
            sprint: true,
            fire: true,
            ability: true,
            look: Vec2::ZERO,
            look_keys: Vec2::ZERO,
        }
    }

    fn autoplay_aim_at_nearest_enemy(&mut self) {
        let eye = self.game.player.eye();
        let mut best: Option<(f32, Vec3)> = None;
        for e in &self.game.enemies {
            if e.spawn_t < 0.8 {
                continue;
            }
            let target = e.pos + vec3(0.0, 0.80 * e.scale, 0.0);
            let mut d = (target - eye).length();
            if e.kind.faction().is_trek() {
                d += 40.0;
            }
            if best.map_or(true, |(bd, _)| d < bd) {
                best = Some((d, target));
            }
        }
        if let Some((_, target)) = best {
            let d = target - eye;
            let yaw = d.x.atan2(-d.z);
            let pitch = (d.y / (d.x * d.x + d.z * d.z).sqrt().max(0.001)).atan();
            self.game.player.yaw = yaw;
            self.game.player.pitch = pitch.clamp(-1.0, 1.0);
        } else {
            self.game.player.yaw = (self.time * 0.4).sin() * 0.8;
            self.game.player.pitch = 0.0;
        }
    }

    fn autoplay_input(&mut self, dt: f32) -> InputState {
        if std::env::var("RD_AUTOPLAY_IDLE").is_ok() {
            return InputState::default();
        }
        if std::env::var("RD_AUTOPLAY_TRACE").is_ok()
            && self.game.channel01.is_some()
            && (self.time % 2.0) < 0.05
        {
            println!(
                "TARGET? {:?} pos=({:.1},{:.1}) path={}",
                self.game.channel_target().map(|t| t.1),
                self.game.player.pos.x,
                self.game.player.pos.z,
                self.autoplay_path.len()
            );
        }
        if std::env::var("RD_CHANNEL01_PATROL").is_ok() {
            // Development walk-through: touch every room and doorway with the
            // real player collider before the level starts fighting back.
            const ROUTE: [Vec3; 21] = [
                vec3(0.0, 0.0, 18.0),
                vec3(0.0, 0.0, 15.0),
                vec3(-7.4, 0.0, 16.5),
                vec3(-15.0, 0.0, 16.5),
                vec3(-15.8, 0.0, 12.2),
                vec3(-17.5, 0.0, 3.0),
                vec3(-18.0, 0.0, -2.0),
                vec3(-11.5, 0.0, -2.5),
                vec3(-7.4, 0.0, -4.5),
                vec3(-3.5, 0.0, -4.2),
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
            if self.patrol_index >= ROUTE.len() {
                println!("PATROL RESULT: complete");
                std::process::exit(0);
            }
            let target = ROUTE[self.patrol_index];
            let d = target - self.game.player.pos;
            let dist = (d.x * d.x + d.z * d.z).sqrt();
            if dist < 1.4 {
                println!(
                    "PATROL {}/{} reached ({:.1},{:.1})",
                    self.patrol_index + 1,
                    ROUTE.len(),
                    target.x,
                    target.z
                );
                self.patrol_index += 1;
            }
            return self.autoplay_move_toward(target);
        }
        if let Some((target, _label, _urgent)) = self.game.channel_target() {
            if let Some(ch) = self.game.channel01 {
                let d = target - self.game.player.pos;
                let dist = (d.x * d.x + d.z * d.z).sqrt();
                if ch.stage == ChannelStage::Install && dist < 2.5 {
                    self.autoplay_aim_at_nearest_enemy();
                    return InputState {
                        forward: 0.0,
                        strafe: 0.0,
                        jump: false,
                        sprint: false,
                        fire: true,
                        ability: true,
                        look: Vec2::ZERO,
                        look_keys: Vec2::ZERO,
                    };
                }
                if ch.stage == ChannelStage::Boss && dist > 4.5 {
                    let next = self.autoplay_next_waypoint(target, dt);
                    return self.autoplay_move_toward(next);
                }
                if ch.stage == ChannelStage::Boss {
                    // If the reactor or a catwalk pillar breaks the shot, path
                    // around it instead of orbiting a target we cannot hit.
                    if !self.world.line_of_sight(self.game.player.eye(), target) {
                        let next = self.autoplay_next_waypoint(target, dt);
                        return self.autoplay_move_toward(next);
                    }
                    // Hold the boss in view and orbit at close range instead of
                    // grinding into it while looking for a clear walking lane.
                    let eye = self.game.player.eye();
                    let d = target - eye;
                    self.game.player.yaw = d.x.atan2(-d.z);
                    self.game.player.pitch = (d.y / (d.x * d.x + d.z * d.z).sqrt().max(0.001))
                        .atan()
                        .clamp(-1.0, 1.0);
                    let orbit = if (self.time * 0.8).sin() >= 0.0 {
                        0.75
                    } else {
                        -0.75
                    };
                    return InputState {
                        forward: if dist < 2.4 { -0.7 } else { 0.0 },
                        strafe: orbit,
                        jump: false,
                        sprint: false,
                        fire: true,
                        ability: true,
                        look: Vec2::ZERO,
                        look_keys: Vec2::ZERO,
                    };
                }
            }
            let next = self.autoplay_next_waypoint(target, dt);
            return self.autoplay_move_toward(next);
        }
        if let Some(target) = self.game.salvage_target() {
            return self.autoplay_move_toward(target);
        }
        let objective = self.game.objective;
        if let Some(o) = objective {
            if o.active && o.require_player && !o.player_present {
                let to_center = o.center - self.game.player.pos;
                let dist = (to_center.x * to_center.x + to_center.z * to_center.z).sqrt();
                let target = if dist > 0.01 {
                    let standoff = (o.radius - 0.6).max(0.8);
                    o.center - to_center / dist * standoff
                } else {
                    o.center
                };
                return self.autoplay_move_toward(target);
            }
            if o.active && o.verb == "ESCAPE" && o.player_present {
                return InputState {
                    forward: 0.0,
                    strafe: 0.0,
                    jump: false,
                    sprint: false,
                    fire: true,
                    ability: true,
                    look: Vec2::ZERO,
                    look_keys: Vec2::ZERO,
                };
            }
            if o.active && o.verb == "SLICE" && o.player_present {
                return InputState {
                    forward: 0.0,
                    strafe: 0.0,
                    jump: false,
                    sprint: false,
                    fire: false,
                    ability: false,
                    look: Vec2::ZERO,
                    look_keys: Vec2::ZERO,
                };
            }
            if o.active && o.contested {
                // Hunt whatever is contesting the point instead of staring at
                // the objective marker while Daleks camp behind cover.
                let mut target = o.center;
                let mut best = f32::INFINITY;
                for e in &self.game.enemies {
                    if e.spawn_t < 0.8 {
                        continue;
                    }
                    let d = e.pos - self.game.player.pos;
                    let mut dist2 = d.x * d.x + d.z * d.z;
                    if e.kind.faction().is_trek() {
                        dist2 += 1600.0;
                    }
                    if dist2 < best {
                        best = dist2;
                        target = e.pos + vec3(0.0, 1.15, 0.0);
                    }
                }
                return self.autoplay_move_toward(target);
            }
        }
        let mut input = InputState {
            forward: 0.65,
            strafe: (self.time * 0.9).sin() * 0.7,
            jump: ((self.time * 0.7).sin() > 0.97),
            sprint: false,
            fire: true,
            ability: true,
            look: Vec2::ZERO,
            look_keys: Vec2::ZERO,
        };
        self.autoplay_aim_at_nearest_enemy();
        input.fire = true;
        input.forward = 0.55;
        let _ = dt;
        input
    }

    fn update(&mut self, dt: f32) {
        self.time += dt;
        if self.room_shots.is_some() {
            self.update_room_shots(dt);
            return;
        }

        self.fps_window += get_frame_time();
        self.fps_frames += 1;
        if self.fps_window >= 0.5 {
            let measured = self.fps_frames as f32 / self.fps_window;
            self.fps = if self.fps > 0.0 {
                self.fps * 0.4 + measured * 0.6
            } else {
                measured
            };
            self.fps_window = 0.0;
            self.fps_frames = 0;
        }

        if self.capture.is_some() {
            let mut fire = false;
            let mut path = None;
            if let Some(cap) = &mut self.capture {
                if cap.waiting {
                    return;
                }
                cap.timer += dt;
                if cap.timer >= capture_dwell(cap.step) {
                    path = Some(format!(
                        "{}/{:02}_{}.png",
                        cap.dir,
                        cap.step + 1,
                        capture_name(cap.step)
                    ));
                    cap.waiting = true;
                    fire = true;
                }
            }
            if fire {
                self.pending_shot = path;
                return;
            }
            if self.screen != Screen::Playing {
                return;
            }
        }

        match self.screen {
            Screen::Welcome => {
                if is_key_pressed(KeyCode::T) {
                    self.audio.play(Sfx::UiSelect);
                    self.start_stealth_run();
                    return;
                }
                let prev = self.welcome_menu.selected;
                if let Some(i) = self.welcome_menu.update() {
                    self.audio.play(Sfx::UiSelect);
                    match i {
                        0 => self.start_channel01(),
                        1 => self.open_deck_styles(),
                        2 => self.start_or_resume_campaign(),
                        3 => self.start_new_run(true),
                        4 => self.open_help(Screen::Welcome),
                        5 => self.open_settings(Screen::Welcome),
                        6 => self.open_scores(Screen::Welcome),
                        7 => std::process::exit(0),
                        _ => {}
                    }
                } else if prev != self.welcome_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
            Screen::DeckStyles => {
                if is_key_pressed(KeyCode::Escape) {
                    self.audio.play(Sfx::UiBack);
                    self.go_title();
                    return;
                }
                let prev = self.deck_styles_menu.selected;
                if let Some(i) = self.deck_styles_menu.update() {
                    self.audio.play(Sfx::UiSelect);
                    match i {
                        0 => self.start_channel01_style(DeckStyle::Original),
                        1 => self.start_channel01_style(DeckStyle::Doom),
                        2 => self.start_channel01_style(DeckStyle::Portal),
                        _ => self.go_title(),
                    }
                } else if prev != self.deck_styles_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
            Screen::CrewSelect => {
                if self.autoplay {
                    self.crew_choice =
                        if std::env::var("RD_CAMPAIGN_CREW").ok().as_deref() == Some("rimmer") {
                            1
                        } else {
                            0
                        };
                    self.confirm_crew();
                } else if is_key_pressed(KeyCode::Escape) {
                    self.audio.play(Sfx::UiBack);
                    self.campaign = None;
                    self.go_title();
                } else {
                    if is_key_pressed(KeyCode::Left)
                        || is_key_pressed(KeyCode::A)
                        || is_key_pressed(KeyCode::Up)
                        || is_key_pressed(KeyCode::W)
                    {
                        self.crew_choice = (self.crew_choice + 3) % 4;
                        self.audio.play(Sfx::UiMove);
                    }
                    if is_key_pressed(KeyCode::Right)
                        || is_key_pressed(KeyCode::D)
                        || is_key_pressed(KeyCode::Down)
                        || is_key_pressed(KeyCode::S)
                    {
                        self.crew_choice = (self.crew_choice + 1) % 4;
                        self.audio.play(Sfx::UiMove);
                    }
                    for (k, key) in [
                        (0, KeyCode::Key1),
                        (1, KeyCode::Key2),
                        (2, KeyCode::Key3),
                        (3, KeyCode::Key4),
                    ] {
                        if is_key_pressed(key) {
                            self.crew_choice = k;
                        }
                    }
                    if is_mouse_button_pressed(MouseButton::Left) {
                        let m = ui::virtual_mouse();
                        let rects = self.crew_rects.clone();
                        for (i, r) in rects.iter().enumerate() {
                            if m.x >= r.x && m.x <= r.x + r.w && m.y >= r.y && m.y <= r.y + r.h {
                                self.crew_choice = i;
                                break;
                            }
                        }
                        let (w, h) = ui::dimensions();
                        let r = Rect::new(w * 0.5 - 240.0, h - 130.0, 480.0, 54.0);
                        if m.x >= r.x && m.x <= r.x + r.w && m.y >= r.y && m.y <= r.y + r.h {
                            self.audio.play(Sfx::UiSelect);
                            self.confirm_crew();
                        }
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        self.audio.play(Sfx::UiSelect);
                        self.confirm_crew();
                    }
                }
            }
            Screen::DeckMap => {
                let Some(campaign) = self.campaign.as_ref() else {
                    self.go_title();
                    return;
                };
                let branch_choice = campaign.next_is_branch();
                if !self.autoplay && is_key_pressed(KeyCode::R) {
                    Campaign::delete();
                    self.campaign = Some(Campaign::new(self.rng.next_u64()));
                    self.campaign_has_save = false;
                    self.screen = Screen::CrewSelect;
                    self.unlock_mouse();
                    return;
                }
                if self.autoplay {
                    if branch_choice {
                        let branch = if std::env::var("RD_CAMPAIGN_BRANCH").ok().as_deref()
                            == Some("observation")
                        {
                            Branch::ObservationDeck
                        } else {
                            Branch::DriveRoom
                        };
                        if let Some(c) = &mut self.campaign {
                            c.choose_branch(branch);
                        }
                    }
                    self.start_campaign_node();
                    return;
                }
                if is_key_pressed(KeyCode::Escape) {
                    self.audio.play(Sfx::UiBack);
                    self.go_title();
                    return;
                }
                if branch_choice {
                    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                        self.deck_choice = 0;
                        self.audio.play(Sfx::UiMove);
                    }
                    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                        self.deck_choice = 1;
                        self.audio.play(Sfx::UiMove);
                    }
                    if is_key_pressed(KeyCode::Key1) {
                        self.deck_choice = 0;
                    }
                    if is_key_pressed(KeyCode::Key2) {
                        self.deck_choice = 1;
                    }
                    if is_mouse_button_pressed(MouseButton::Left) {
                        let m = ui::virtual_mouse();
                        let rects = self.deck_rects.clone();
                        for (i, r) in rects.iter().enumerate() {
                            if m.x >= r.x && m.x <= r.x + r.w && m.y >= r.y && m.y <= r.y + r.h {
                                self.deck_choice = i;
                                break;
                            }
                        }
                    }
                }
                if !branch_choice && is_mouse_button_pressed(MouseButton::Left) {
                    let m = ui::virtual_mouse();
                    if let Some(r) = self.deck_rects.first() {
                        if m.x >= r.x && m.x <= r.x + r.w && m.y >= r.y && m.y <= r.y + r.h {
                            self.audio.play(Sfx::UiSelect);
                            self.start_campaign_node();
                            return;
                        }
                    }
                }
                if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    if branch_choice {
                        let b = if self.deck_choice == 1 {
                            Branch::ObservationDeck
                        } else {
                            Branch::DriveRoom
                        };
                        if let Some(c) = &mut self.campaign {
                            c.choose_branch(b);
                        }
                    }
                    self.audio.play(Sfx::UiSelect);
                    self.start_campaign_node();
                }
            }
            Screen::Briefing => {
                self.briefing_t += dt;
                if is_key_pressed(KeyCode::Escape) {
                    self.go_title();
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    if self.briefing_t < 6.8 {
                        self.briefing_t = 6.8;
                        self.audio.play(Sfx::UiMove);
                    } else {
                        self.deploy();
                    }
                }
            }
            Screen::Help => {
                if is_key_pressed(KeyCode::Escape)
                    || is_key_pressed(KeyCode::Enter)
                    || is_key_pressed(KeyCode::Space)
                {
                    self.audio.play(Sfx::UiBack);
                    self.go_back();
                }
            }
            Screen::Settings => self.update_settings(),
            Screen::Scores => {
                let prev = self.scores_menu.selected;
                if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::Enter) {
                    self.audio.play(Sfx::UiBack);
                    self.go_back();
                    return;
                }
                if self.scores_menu.update().is_some() {
                    self.audio.play(Sfx::UiBack);
                    self.go_back();
                } else if prev != self.scores_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
            Screen::Playing => {
                if is_key_pressed(KeyCode::Escape) {
                    self.enter_pause();
                    return;
                }
                let mut input = InputState::default();
                input.forward =
                    (is_key_down(KeyCode::W) as i32 - is_key_down(KeyCode::S) as i32) as f32;
                input.strafe =
                    (is_key_down(KeyCode::D) as i32 - is_key_down(KeyCode::A) as i32) as f32;
                input.jump = is_key_pressed(KeyCode::Space);
                input.sprint = is_key_down(KeyCode::LeftShift) || is_key_down(KeyCode::RightShift);
                input.look_keys = vec2(
                    (is_key_down(KeyCode::Right) as i32 - is_key_down(KeyCode::Left) as i32) as f32,
                    (is_key_down(KeyCode::Up) as i32 - is_key_down(KeyCode::Down) as i32) as f32,
                );
                input.fire = self.mouse_locked && is_mouse_button_down(MouseButton::Left);
                input.ability = is_key_pressed(KeyCode::Q);
                if self.mouse_locked {
                    if self.mouse_skip > 0 {
                        self.mouse_skip -= 1;
                    } else {
                        // mouse_delta_position is in normalised [-1, 1] units,
                        // not pixels. Convert back to pixels before applying
                        // the radian-per-pixel sensitivity.
                        let raw = -mouse_delta_position();
                        let mut pixels =
                            vec2(raw.x * screen_width() * 0.5, raw.y * screen_height() * 0.5);
                        if pixels.length() > 400.0 {
                            // discard teleport-sized spikes
                            pixels = Vec2::ZERO;
                        }
                        input.look = vec2(pixels.x, -pixels.y) * 0.0022 * self.settings.sensitivity;
                    }
                }
                if self.autoplay {
                    input = self.autoplay_input(dt);
                }
                let outcome = self.game.update(dt, &self.world, &self.audio, Some(&input));
                match outcome {
                    Outcome::WaveCleared => {
                        if self.campaign.is_some() {
                            self.commit_campaign_from_game();
                        }
                        self.enter_intermission();
                    }
                    Outcome::PlayerDied => {
                        if self.campaign.is_some() {
                            Campaign::delete();
                            self.campaign_has_save = false;
                        }
                        self.enter_game_over();
                        if self.autoplay {
                            println!(
                                "AUTO RESULT: player died wave={} score={} kills={} health={:.0}",
                                self.game.wave,
                                self.game.score,
                                self.game.kills,
                                self.game.player.health
                            );
                            std::process::exit(0);
                        }
                    }
                    Outcome::EscapeFailed => {
                        if self.campaign.is_some() {
                            Campaign::delete();
                            self.campaign_has_save = false;
                        }
                        self.enter_game_over();
                        self.over_title = "REACTOR BLAST";
                        if self.autoplay {
                            println!(
                                "AUTO RESULT: escape failed wave={} score={} kills={}",
                                self.game.wave, self.game.score, self.game.kills
                            );
                            std::process::exit(0);
                        }
                    }
                    Outcome::Victory => {
                        if self.campaign.is_some() {
                            self.commit_campaign_from_game();
                            Campaign::delete();
                            self.campaign_has_save = false;
                        }
                        self.enter_victory();
                        if self.autoplay {
                            println!(
                                "AUTO RESULT: victory score={} kills={} hits={}/{} fps={}",
                                self.game.score,
                                self.game.kills,
                                self.game.player.hits,
                                self.game.player.shots,
                                self.autoplay_fps_summary()
                            );
                            std::process::exit(0);
                        }
                    }
                    Outcome::None => {}
                }
                if self.autoplay {
                    self.autoplay_timer += dt;
                    self.autoplay_log -= dt;
                    if self.autoplay_log <= 0.0 {
                        self.autoplay_log = 2.0;
                        if self.fps > 0.0 {
                            self.autoplay_fps_samples.push(self.fps);
                        }
                        let debug = if std::env::var("RD_AUTOPLAY_DEBUG").is_ok() {
                            let mut best = f32::INFINITY;
                            let mut info = String::new();
                            for e in &self.game.enemies {
                                let d = (e.pos - self.game.player.pos).length();
                                if d < best {
                                    best = d;
                                    info = format!(
                                        " ek={} ed={:.1} ehp={:.0} epos=({:.1},{:.1},{:.1})",
                                        e.kind.name(),
                                        d,
                                        e.hp,
                                        e.pos.x,
                                        e.pos.y,
                                        e.pos.z
                                    );
                                }
                            }
                            let salvage = if let Some(t) = self.game.salvage_target() {
                                let d = (t - self.game.player.pos).length();
                                format!(
                                    " sv={}/{} sd={:.1}",
                                    self.game.salvage_collected, self.game.salvage_needed, d
                                )
                            } else {
                                format!(
                                    " sv={}/{}",
                                    self.game.salvage_collected, self.game.salvage_needed
                                )
                            };
                            let favor = self.game.favor_factions();
                            let favor =
                                format!(" fav={:.1},{:.1},{:.1}", favor[0], favor[1], favor[2]);
                            if info.is_empty() {
                                format!(
                                    " fk={} fs={}{}{}",
                                    self.game.faction_kills,
                                    self.game.faction_shots,
                                    salvage,
                                    favor
                                )
                            } else {
                                format!(
                                    "{} fk={} fs={}{}{}",
                                    info,
                                    self.game.faction_kills,
                                    self.game.faction_shots,
                                    salvage,
                                    favor
                                )
                            }
                        } else {
                            String::new()
                        };
                        let channel_debug = self
                            .game
                            .channel01
                            .map(|c| {
                                format!(
                                    " ch={:?} fuses={}/3 hold={:.0} boss={}",
                                    c.stage, c.fuses_collected, c.hold, c.boss_spawned
                                )
                            })
                            .unwrap_or_default();
                        println!(
                            "AUTO t={:.1} fps={:.0} node={}/{} wave={} enemies={} hp={:.0} score={} kills={} bolts={} nearest={:.1} obj={:.0}/{:.0}{} pos=({:.1},{:.1},{:.1}){}{}",
                            self.autoplay_timer,
                            self.fps,
                            self.game.campaign_node,
                            self.game.campaign_total,
                            self.game.wave,
                            self.game.enemies.len(),
                            self.game.player.health,
                            self.game.score,
                            self.game.kills,
                            self.game.bolt_count(),
                            self.game.nearest_bolt_distance(),
                            self.game.objective.as_ref().map_or(0.0, |o| o.elapsed),
                            self.game.objective.as_ref().map_or(0.0, |o| o.duration),
                            if self.game.objective.as_ref().map_or(false, |o| o.contested) {
                                " CONTESTED"
                            } else {
                                ""
                            },
                            self.game.player.pos.x,
                            self.game.player.pos.y,
                            self.game.player.pos.z,
                            debug,
                            channel_debug,
                        );
                    }
                    let limit = std::env::var("RD_AUTOPLAY_SECS")
                        .ok()
                        .and_then(|v| v.parse::<f32>().ok())
                        .unwrap_or(60.0);
                    if self.autoplay_timer > limit {
                        println!(
                            "AUTO RESULT: timeout wave={} score={} kills={} health={:.0} fps={}",
                            self.game.wave,
                            self.game.score,
                            self.game.kills,
                            self.game.player.health,
                            self.autoplay_fps_summary()
                        );
                        std::process::exit(0);
                    }
                }
            }
            Screen::Paused => {
                if is_key_pressed(KeyCode::Escape) {
                    self.resume();
                    return;
                }
                let prev = self.pause_menu.selected;
                if let Some(i) = self.pause_menu.update() {
                    self.audio.play(Sfx::UiSelect);
                    match i {
                        0 => self.resume(),
                        1 => self.open_settings(Screen::Paused),
                        2 => self.open_help(Screen::Paused),
                        3 => {
                            if self.campaign.is_some() {
                                self.start_campaign_node();
                            } else if self.arena == Arena::DieselDecks {
                                self.start_channel01();
                            } else {
                                self.start_new_run(true);
                            }
                        }
                        4 => self.go_title(),
                        _ => {}
                    }
                } else if prev != self.pause_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
            Screen::Intermission => {
                self.intermission_timer += dt;
                if self.game.draft_active {
                    let mut chosen: Option<usize> = None;
                    if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
                        self.draft_index = (self.draft_index + 1) % 3;
                        self.audio.play(Sfx::UiMove);
                    }
                    if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
                        self.draft_index = (self.draft_index + 2) % 3;
                        self.audio.play(Sfx::UiMove);
                    }
                    if is_key_pressed(KeyCode::Key1) {
                        chosen = Some(0);
                    }
                    if is_key_pressed(KeyCode::Key2) {
                        chosen = Some(1);
                    }
                    if is_key_pressed(KeyCode::Key3) {
                        chosen = Some(2);
                    }
                    if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                        chosen = Some(self.draft_index);
                    }
                    if is_mouse_button_pressed(MouseButton::Left) {
                        let m = ui::virtual_mouse();
                        let rects = self.draft_rects.clone();
                        for (i, r) in rects.iter().enumerate() {
                            if m.x >= r.x && m.x <= r.x + r.w && m.y >= r.y && m.y <= r.y + r.h {
                                chosen = Some(i);
                                break;
                            }
                        }
                    }
                    if self.autoplay && self.intermission_timer > 0.8 {
                        chosen = Some(self.draft_index);
                    }
                    if self.intermission_timer > 20.0 {
                        chosen = Some(self.draft_index);
                    }
                    if let Some(i) = chosen {
                        self.game.choose_draft(i.min(2), &self.audio);
                        self.next_wave();
                    }
                } else if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
                    self.next_wave();
                }
            }
            Screen::GameOver => {
                if is_key_pressed(KeyCode::Escape) {
                    self.go_title();
                    return;
                }
                let prev = self.over_menu.selected;
                if let Some(i) = self.over_menu.update() {
                    self.audio.play(Sfx::UiSelect);
                    match i {
                        0 => {
                            if self.arena == Arena::DieselDecks {
                                self.start_channel01();
                            } else {
                                self.start_new_run(false);
                            }
                        }
                        1 => self.open_scores(Screen::GameOver),
                        2 => self.go_title(),
                        _ => {}
                    }
                } else if prev != self.over_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
            Screen::Victory => {
                if is_key_pressed(KeyCode::Escape) {
                    self.go_title();
                    return;
                }
                let prev = self.victory_menu.selected;
                if let Some(i) = self.victory_menu.update() {
                    self.audio.play(Sfx::UiSelect);
                    match i {
                        0 => {
                            if self.arena == Arena::DieselDecks {
                                self.start_channel01();
                            } else {
                                self.start_new_run(false);
                            }
                        }
                        1 => self.open_scores(Screen::Victory),
                        2 => self.go_title(),
                        _ => {}
                    }
                } else if prev != self.victory_menu.selected {
                    self.audio.play(Sfx::UiMove);
                }
            }
        }
    }

    fn start_room_shots(&mut self, dir: String) {
        let _ = std::fs::create_dir_all(&dir);
        self.room_shots = Some(RoomShotScript {
            step: 0,
            timer: 0.0,
            waiting: false,
            dir,
        });
        self.screen = Screen::Playing;
        self.autoplay = false;
        self.game.clear_toasts();
        self.game.wave_banner = 0.0;
        self.set_room_shot_camera(0);
        self.unlock_mouse();
    }

    fn set_room_shot_camera(&mut self, step: usize) {
        let (_, pos, yaw, pitch) = ROOM_SHOTS[step.min(ROOM_SHOTS.len() - 1)];
        self.game.player.pos = pos;
        self.game.player.yaw = yaw;
        self.game.player.pitch = pitch;
        self.game.player.on_ground = true;
        self.game.player.vy = 0.0;
        self.game.player.vx = 0.0;
        self.game.player.vz = 0.0;
    }

    fn update_room_shots(&mut self, dt: f32) {
        let Some(script) = &mut self.room_shots else {
            return;
        };
        if script.waiting {
            return;
        }
        script.timer += dt;
        if script.timer >= 0.65 {
            let name = ROOM_SHOTS[script.step.min(ROOM_SHOTS.len() - 1)].0;
            self.pending_shot = Some(format!("{}/{}.png", script.dir, name));
            script.waiting = true;
        }
    }

    fn room_shot_saved(&mut self) {
        let Some(script) = &mut self.room_shots else {
            return;
        };
        script.step += 1;
        if script.step >= ROOM_SHOTS.len() {
            println!("ROOM SHOTS: complete");
            std::process::exit(0);
        }
        script.timer = 0.0;
        script.waiting = false;
        let step = script.step;
        self.set_room_shot_camera(step);
    }

    fn start_capture(&mut self, dir: String) {
        let _ = std::fs::create_dir_all(&dir);
        self.capture = Some(CaptureScript {
            step: 0,
            timer: 0.0,
            waiting: false,
            dir,
        });
        self.unlock_mouse();
        self.setup_capture_step(0);
    }

    fn setup_capture_step(&mut self, step: usize) {
        self.unlock_mouse();
        match step {
            0 => {
                self.screen = Screen::Welcome;
            }
            1 => {
                self.briefing_t = 6.8;
                self.screen = Screen::Briefing;
            }
            2 => {
                self.return_screen = Screen::Welcome;
                self.screen = Screen::Help;
            }
            3 => {
                self.return_screen = Screen::Welcome;
                self.settings_index = 0;
                self.screen = Screen::Settings;
            }
            4 => {
                self.return_screen = Screen::Welcome;
                self.screen = Screen::Scores;
                self.scores.entries = vec![
                    ScoreEntry {
                        score: 9840,
                        wave: 5,
                        kills: 27,
                        accuracy: 0.69,
                        stamp: 1,
                    },
                    ScoreEntry {
                        score: 6100,
                        wave: 5,
                        kills: 31,
                        accuracy: 0.52,
                        stamp: 2,
                    },
                    ScoreEntry {
                        score: 4210,
                        wave: 5,
                        kills: 28,
                        accuracy: 0.50,
                        stamp: 3,
                    },
                    ScoreEntry {
                        score: 1450,
                        wave: 3,
                        kills: 7,
                        accuracy: 0.69,
                        stamp: 4,
                    },
                ];
            }
            5 => {
                if std::env::var("RD_CHANNEL01").is_ok() {
                    self.start_channel01();
                } else {
                    self.start_new_run(false);
                    // `start_new_run` installs the Romulan patrol when
                    // RD_ROMULAN_TEST is set; don't overwrite it with the Dalek
                    // showcase in that case.
                    let custom_showcase = std::env::var("RD_ROMULAN_TEST").is_ok()
                        || std::env::var("RD_MODEL_TEST").is_ok();
                    if !custom_showcase {
                        self.game.setup_showcase(&self.world);
                    }
                    self.screen = Screen::Playing;
                    self.unlock_mouse();
                }
            }
            6 => {
                self.screen = Screen::Paused;
                self.pause_menu.selected = 0;
            }
            7 => {
                self.screen = Screen::Intermission;
                self.game.wave = 3;
                self.game.score = 1450;
                self.game.kills = 7;
                self.game.clear_effects();
                self.game.roll_draft();
                self.draft_index = 1;
                self.intermission_timer = 1.8;
            }
            8 => {
                self.last_stats = self.game.stats();
                self.last_stats.score = 1450;
                self.last_stats.seconds = 512.0;
                self.last_stats.kills = 7;
                self.over_menu.selected = 0;
                self.new_high_score = true;
                self.screen = Screen::GameOver;
            }
            9 => {
                self.last_stats = RunStats {
                    score: 9840,
                    wave: 5,
                    kills: 27,
                    shots: 151,
                    hits: 104,
                    seconds: 512.0,
                };
                self.victory_menu.selected = 0;
                self.new_high_score = true;
                self.game.clear_effects();
                self.screen = Screen::Victory;
            }
            10 => {
                self.campaign = Some(Campaign::new(0x5eed));
                self.campaign_has_save = false;
                self.screen = Screen::CrewSelect;
                self.unlock_mouse();
            }
            11 => {
                let mut campaign = Campaign::new(0x5eed);
                campaign.step = 1;
                self.campaign = Some(campaign);
                self.campaign_has_save = true;
                self.deck_choice = 0;
                self.deck_rects.clear();
                self.screen = Screen::DeckMap;
                self.unlock_mouse();
            }
            12 => {
                self.open_deck_styles();
            }
            _ => {
                std::process::exit(0);
            }
        }
    }

    fn capture_saved(&mut self) {
        if self.room_shots.is_some() {
            self.room_shot_saved();
            return;
        }
        let next = {
            let Some(cap) = &mut self.capture else {
                return;
            };
            if !cap.waiting {
                return;
            }
            cap.step += 1;
            cap.timer = 0.0;
            cap.waiting = false;
            cap.step
        };
        if next >= 13 {
            std::process::exit(0);
        }
        self.setup_capture_step(next);
    }

    // ------------------------------------------------------------------ draw

    fn draw(&mut self) {
        clear_background(self.world.sky_color());
        match self.screen {
            Screen::Welcome => self.draw_welcome(),
            Screen::DeckStyles => self.draw_deck_styles(),
            Screen::CrewSelect => self.draw_crew_select(),
            Screen::DeckMap => self.draw_deck_map(),
            Screen::Briefing => self.draw_briefing(),
            Screen::Help => self.draw_help(),
            Screen::Settings => self.draw_settings(),
            Screen::Scores => self.draw_scores(),
            Screen::Playing => self.draw_playing(),
            Screen::Paused => self.draw_paused(),
            Screen::Intermission => self.draw_intermission(),
            Screen::GameOver => self.draw_game_over(),
            Screen::Victory => self.draw_victory(),
        }
        ui::draw_scanlines(if self.screen == Screen::Playing {
            0.028
        } else {
            0.05
        });
        ui::end_ui();
    }

    fn draw_demo_scene(&self) {
        let t = self.time;
        let pos = vec3(
            -0.8 + (t * 0.12).sin() * 1.3,
            2.55 + (t * 0.27).sin() * 0.08,
            8.8 - (t * 0.05).sin() * 0.5,
        );
        let target = vec3(0.8, 1.2, 0.5);
        let cam = Camera3D {
            position: pos,
            target,
            up: Vec3::Y,
            fovy: 60.0f32.to_radians(),
            z_near: 0.05,
            z_far: 120.0,
            ..Default::default()
        };
        set_camera(&cam);
        self.world.draw();

        let model = Mat4::from_translation(vec3(2.4, 0.0, 0.5))
            * Mat4::from_rotation_y(t * 0.22 + 0.7)
            * Mat4::from_scale(Vec3::splat(1.22));
        let drone = &self.assets.daleks_hd[EnemyKind::Drone.index()];
        let draws: Vec<(&Mesh, Mat4)> = drone.parts.iter().map(|(_, mesh)| (mesh, model)).collect();
        gfx::draw_model_parts(&draws, WHITE);
        let model2 = Mat4::from_translation(vec3(-0.6, 0.0, -3.4))
            * Mat4::from_rotation_y(0.9 + (t * 0.1).sin() * 0.1)
            * Mat4::from_scale(Vec3::splat(1.0));
        let silver = &self.assets.daleks_hd[EnemyKind::Silver.index()];
        let draws2: Vec<(&Mesh, Mat4)> = silver
            .parts
            .iter()
            .map(|(_, mesh)| (mesh, model2))
            .collect();
        gfx::draw_model_parts(&draws2, WHITE);

        let mut items = self.world.glow_billboards(t);
        let eye_local = vec3(0.0, 1.42, 0.33) * 1.22;
        let eye =
            vec3(2.4, 0.0, 0.5) + Mat4::from_rotation_y(t * 0.22 + 0.7).transform_point3(eye_local);
        items.push(gfx::Billboard {
            pos: eye,
            size: 0.13,
            color: Color::new(0.35, 0.85, 1.0, 0.65),
        });
        gfx::draw_billboards(&items, cam.position, cam.target, &self.assets.tex.glow);
        set_default_camera();
    }

    fn draw_welcome(&mut self) {
        self.draw_demo_scene();
        ui::begin_ui();
        let (w, h) = ui::dimensions();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        ui::draw_sidebar_shade();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.14));

        // header details
        font::stencil_text(
            "DEEP SPACE VESSEL // JMC",
            w * 0.07,
            h * 0.055,
            1.8,
            with_alpha(pal::AMBER, 0.7),
        );
        font::stencil_text(
            "BLENDER ASSET BUILD 02",
            w - 370.0,
            h * 0.055,
            1.6,
            with_alpha(pal::WHITE, 0.4),
        );
        draw_line(
            w * 0.07,
            h * 0.085,
            w * 0.43,
            h * 0.085,
            2.0,
            with_alpha(pal::RED, 0.8),
        );

        font::stencil_text_glitch("RED DWARF", w * 0.07, h * 0.12, 11.5, pal::WHITE, self.time);
        font::stencil_text("DALEK INCURSION", w * 0.072, h * 0.255, 4.6, pal::AMBER);
        draw_line(
            w * 0.07,
            h * 0.31,
            w * 0.43,
            h * 0.31,
            1.0,
            with_alpha(pal::AMBER, 0.4),
        );

        self.welcome_menu
            .draw(w * 0.07, h * 0.355, 480.0, 50.0, 6.0);

        if self.campaign_has_save {
            font::stencil_text(
                "CAMPAIGN CHECKPOINT DETECTED // SELECT MINI-SEASON TO CONTINUE",
                w * 0.07,
                h - 132.0,
                1.4,
                with_alpha(pal::AMBER, 0.7),
            );
        }

        let by = h - 96.0;
        let mode_line = match self.welcome_menu.selected {
            0 => "CHANNEL 01 // SEVEN DECKS // THREE FUSES // THE INQUISITOR".to_string(),
            1 => "STYLE LAB // SAME DECKS // DOOM AND PORTAL ART PASSES".to_string(),
            _ => format!("SURVIVE FIVE ASSAULT WAVES // {}", self.arena.label()),
        };
        font::stencil_text(&mode_line, w * 0.07, by, 1.7, with_alpha(pal::WHITE, 0.55));
        font::stencil_text(
            "WASD MOVE   MOUSE LOOK   LMB FIRE   ESC PAUSE",
            w * 0.07,
            by + 26.0,
            1.6,
            with_alpha(pal::WHITE, 0.38),
        );
        font::stencil_text(
            "UP/DOWN SELECT // ENTER CONFIRM",
            w * 0.07,
            by + 52.0,
            1.5,
            with_alpha(pal::AMBER, 0.65),
        );
        font::stencil_text(
            "T // STEALTH RUN",
            w * 0.07,
            by + 78.0,
            1.5,
            with_alpha(pal::AMBER, 0.65),
        );
        font::stencil_text(
            "A FAN TRIBUTE // BLENDER + CODE-GENERATED ASSETS",
            w - 500.0,
            h - 30.0,
            1.3,
            with_alpha(pal::WHITE, 0.28),
        );
    }

    fn draw_deck_styles(&mut self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, _) = ui::dimensions();
        font::stencil_text_glitch("STYLE LAB", w * 0.07, 48.0, 6.6, pal::WHITE, self.time);
        font::stencil_text(
            "CHANNEL 01 // SAME DECKS, DIFFERENT UNIVERSE",
            w * 0.072,
            116.0,
            1.9,
            pal::AMBER,
        );
        draw_line(
            w * 0.07,
            150.0,
            w * 0.55,
            150.0,
            1.0,
            with_alpha(pal::AMBER, 0.4),
        );

        let px = w * 0.07;
        let py = 190.0;
        let pw = 800.0;
        let ph = 380.0;
        ui::draw_panel(px, py, pw, ph, 0.66);
        self.deck_styles_menu
            .draw(px + 34.0, py + 36.0, pw - 68.0, 58.0, 10.0);

        let rx = px + pw + 56.0;
        let rw = (w - rx - w * 0.06).max(320.0);
        let selected = self.deck_styles_menu.selected;
        let (title, body) = match selected {
            0 => (
                "ORIGINAL",
                "The shipped Diesel Decks art pass. Oil-stained plating, warm bunk lighting, laundry lino, curry kitchen and the cold blue Drive Room. This is the reference build; nothing about it changes.",
            ),
            1 => (
                "TECH BASE",
                "Doom-inspired pass. Dark riveted steel, green nukage pools in the room corners, red ceiling beacons, hazard-striped rib boots and heavy service beams. Same seven rooms, doors, fuses and collision. Accent geometry is visual only and never enters the obstacle list.",
            ),
            2 => (
                "TEST CHAMBER",
                "Portal-inspired pass. White modular panels with precise grey seams, cyan light lines above every door, warm status pedestals in the corners and no oil decals. Same seven rooms, doors, fuses and collision. Accent geometry is visual only.",
            ),
            _ => ("BACK", "Return to the title screen."),
        };
        font::stencil_text(title, rx, py + 10.0, 3.2, pal::AMBER);
        draw_line(
            rx,
            py + 48.0,
            rx + rw,
            py + 48.0,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        ui::draw_wrapped(
            body,
            rx,
            py + 72.0,
            rw,
            20.0,
            29.0,
            with_alpha(pal::WHITE, 0.84),
        );

        font::stencil_text(
            "ENTER LOAD // ESC BACK",
            px,
            py + ph + 28.0,
            1.7,
            with_alpha(pal::AMBER, 0.7),
        );
        font::stencil_text(
            "STYLE PASSES ARE VISUAL OVERLAYS // COLLISION AND OBJECTIVES ARE IDENTICAL",
            px,
            py + ph + 56.0,
            1.5,
            with_alpha(pal::WHITE, 0.42),
        );
    }

    fn draw_crew_select(&mut self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        font::stencil_text_glitch("CREW SELECT", w * 0.07, 42.0, 5.2, pal::WHITE, self.time);
        font::stencil_text(
            "MINI-SEASON // CHOOSE YOUR CREW",
            w * 0.072,
            102.0,
            2.0,
            pal::AMBER,
        );
        let px = w * 0.07;
        let py = 150.0;
        let pw = w * 0.86;
        let ph = h - 340.0;
        ui::draw_panel(px, py, pw, ph, 0.72);
        self.crew_rects.clear();

        let card_w = 440.0;
        let card_h = 300.0;
        let gap_x = 24.0;
        let gap_y = 20.0;
        let total = card_w * 2.0 + gap_x;
        let x0 = (w - total) * 0.5;
        let y0 = py + 36.0;
        for (i, crew) in Crew::ALL.iter().copied().enumerate() {
            let col = i % 2;
            let row = i / 2;
            let x = x0 + col as f32 * (card_w + gap_x);
            let y = y0 + row as f32 * (card_h + gap_y);
            self.crew_rects.push(Rect::new(x, y, card_w, card_h));
            let selected = i == self.crew_choice;
            draw_rectangle(x, y, card_w, card_h, Color::new(0.018, 0.024, 0.03, 0.94));
            draw_rectangle(
                x,
                y,
                card_w,
                5.0,
                if selected {
                    crew.accent()
                } else {
                    with_alpha(crew.accent(), 0.4)
                },
            );
            draw_rectangle_lines(
                x,
                y,
                card_w,
                card_h,
                if selected { 3.0 } else { 1.0 },
                if selected {
                    crew.accent()
                } else {
                    with_alpha(pal::WHITE, 0.2)
                },
            );
            font::stencil_text(
                &format!("CREW // {:02}", i + 1),
                x + 20.0,
                y + 16.0,
                1.3,
                with_alpha(pal::AMBER, 0.8),
            );
            font::stencil_text(crew.name(), x + 20.0, y + 44.0, 2.8, pal::WHITE);
            font::stencil_text(crew.role(), x + 22.0, y + 84.0, 1.4, crew.accent());
            ui::draw_wrapped(
                crew.desc(),
                x + 20.0,
                y + 108.0,
                card_w - 40.0,
                18.0,
                23.0,
                with_alpha(pal::WHITE, 0.8),
            );
            let passive = match crew {
                Crew::Lister => "+10 MAX HULL // +5% FIRE RATE",
                Crew::Rimmer => "+15% DAMAGE RESISTANCE",
                Crew::Cat => "+12% MOVE SPEED",
                Crew::Kryten => "+20 MAX HULL",
            };
            font::stencil_text("PASSIVE", x + 20.0, y + 208.0, 1.2, pal::AMBER);
            font::stencil_text(
                passive,
                x + 20.0,
                y + 230.0,
                1.3,
                with_alpha(pal::WHITE, 0.7),
            );
            font::stencil_text("ABILITY", x + 20.0, y + 256.0, 1.2, pal::AMBER);
            let ability = if crew == Crew::Lister {
                format!("{} (PASSIVE)", crew.ability_name())
            } else {
                format!("Q // {}", crew.ability_name())
            };
            font::stencil_text(
                &ability,
                x + 20.0,
                y + 278.0,
                1.3,
                with_alpha(pal::WHITE, 0.7),
            );
            if selected {
                font::stencil_text(
                    "SELECTED",
                    x + card_w - 100.0,
                    y + card_h - 24.0,
                    1.2,
                    crew.accent(),
                );
            }
        }

        let r = Rect::new(w * 0.5 - 240.0, h - 130.0, 480.0, 54.0);
        draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.22, 0.04, 0.02, 0.85));
        draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, pal::AMBER);
        font::stencil_text_centered("DEPLOY TO DECK MAP", w * 0.5, r.y + 18.0, 2.0, pal::WHITE);

        font::stencil_text_centered(
            "1-4 OR ARROWS SELECT CREW  //  ENTER TO DEPLOY  //  ESC TO RETURN",
            w * 0.5,
            h - 52.0,
            1.5,
            pal::AMBER,
        );
    }

    fn draw_deck_map(&mut self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        self.deck_rects.clear();
        let Some(campaign) = self.campaign.as_ref() else {
            font::stencil_text_centered("NO CAMPAIGN", w * 0.5, h * 0.5, 3.0, pal::RED);
            return;
        };
        let node = campaign.node();
        font::stencil_text_glitch("DECK MAP", w * 0.07, 42.0, 5.2, pal::WHITE, self.time);
        font::stencil_text(
            "MINI-SEASON // CHOOSE YOUR ROUTE",
            w * 0.072,
            102.0,
            2.0,
            pal::AMBER,
        );

        let header = format!(
            "CREW: {}   SCORE: {:06}   KILLS: {:02}   NODE {}/{}",
            campaign.crew.name(),
            campaign.score,
            campaign.kills,
            campaign.step + 1,
            campaign.total
        );
        font::stencil_text(&header, w * 0.072, 134.0, 1.5, with_alpha(pal::WHITE, 0.55));

        // route line
        let cy = 230.0;
        let xs = [
            w * 0.5 - 360.0,
            w * 0.5 - 180.0,
            w * 0.5,
            w * 0.5 + 180.0,
            w * 0.5 + 360.0,
        ];
        draw_line(xs[0], cy, xs[4], cy, 2.0, with_alpha(pal::AMBER, 0.25));
        for (i, x) in xs.iter().enumerate() {
            let reached = i as u8 <= campaign.step;
            let current = i as u8 == campaign.step;
            let col = if current {
                pal::AMBER
            } else if reached {
                with_alpha(pal::AMBER, 0.7)
            } else {
                with_alpha(pal::WHITE, 0.25)
            };
            draw_circle(
                *x,
                cy,
                if current { 18.0 } else { 12.0 },
                Color::new(0.01, 0.015, 0.02, 0.95),
            );
            draw_circle_lines(*x, cy, if current { 18.0 } else { 12.0 }, 2.0, col);
            if reached {
                draw_circle(*x, cy, 5.0, col);
            }
        }
        for (label, x) in [
            ("CARGO", xs[0]),
            ("CHOICE", xs[1]),
            ("ESCORT", xs[2]),
            ("ENGINE", xs[3]),
            ("BOSS", xs[4]),
        ] {
            font::stencil_text_centered(label, x, cy + 30.0, 1.3, with_alpha(pal::WHITE, 0.55));
        }

        let branch_choice = campaign.next_is_branch();
        let card_y = 330.0;
        if branch_choice {
            let cw = 460.0;
            let ch = 270.0;
            let gap = 36.0;
            let total = cw * 2.0 + gap;
            let x0 = (w - total) * 0.5;
            for (i, branch) in [Branch::DriveRoom, Branch::ObservationDeck]
                .iter()
                .enumerate()
            {
                let x = x0 + i as f32 * (cw + gap);
                self.deck_rects.push(Rect::new(x, card_y, cw, ch));
                let selected = i == self.deck_choice;
                let node = campaign::CampaignNode::for_step(1, Some(*branch));
                draw_rectangle(x, card_y, cw, ch, Color::new(0.018, 0.024, 0.03, 0.94));
                draw_rectangle_lines(
                    x,
                    card_y,
                    cw,
                    ch,
                    if selected { 3.0 } else { 1.0 },
                    if selected {
                        pal::AMBER
                    } else {
                        with_alpha(pal::WHITE, 0.3)
                    },
                );
                draw_rectangle(
                    x,
                    card_y,
                    cw,
                    5.0,
                    if selected {
                        pal::AMBER
                    } else {
                        with_alpha(pal::AMBER, 0.4)
                    },
                );
                font::stencil_text(
                    &format!("ROUTE {}", i + 1),
                    x + 22.0,
                    card_y + 22.0,
                    1.5,
                    with_alpha(pal::AMBER, 0.8),
                );
                font::stencil_text(node.title, x + 22.0, card_y + 62.0, 3.0, pal::WHITE);
                font::stencil_text(node.subtitle, x + 22.0, card_y + 112.0, 1.7, pal::AMBER);
                draw_line(
                    x + 22.0,
                    card_y + 142.0,
                    x + cw - 22.0,
                    card_y + 142.0,
                    1.0,
                    with_alpha(pal::WHITE, 0.15),
                );
                let desc = match branch {
                    Branch::DriveRoom => {
                        "Hold the navigation console for 24 seconds while the Daleks contest the ring."
                    }
                    Branch::ObservationDeck => {
                        "Stand on the repair point and keep the Daleks out. Holly has a bad feeling about the vents."
                    }
                };
                ui::draw_wrapped(
                    desc,
                    x + 22.0,
                    card_y + 162.0,
                    cw - 44.0,
                    20.0,
                    27.0,
                    with_alpha(pal::WHITE, 0.72),
                );
                if selected {
                    font::stencil_text(
                        "SELECTED",
                        x + cw - 120.0,
                        card_y + ch - 28.0,
                        1.4,
                        pal::AMBER,
                    );
                }
            }
        } else {
            let cw = 560.0;
            let ch = 250.0;
            let x = (w - cw) * 0.5;
            self.deck_rects.push(Rect::new(x, card_y, cw, ch));
            draw_rectangle(x, card_y, cw, ch, Color::new(0.018, 0.024, 0.03, 0.94));
            draw_rectangle_lines(x, card_y, cw, ch, 2.0, with_alpha(pal::AMBER, 0.9));
            draw_rectangle(x, card_y, cw, 5.0, pal::AMBER);
            font::stencil_text(
                &format!("NODE {} // DEPLOY", campaign.step + 1),
                x + 24.0,
                card_y + 24.0,
                1.5,
                with_alpha(pal::AMBER, 0.8),
            );
            font::stencil_text(node.title, x + 24.0, card_y + 68.0, 3.2, pal::WHITE);
            font::stencil_text(node.subtitle, x + 24.0, card_y + 122.0, 1.8, pal::AMBER);
            font::stencil_text(
                "ENTER TO DEPLOY",
                x + 24.0,
                card_y + ch - 34.0,
                1.7,
                with_alpha(pal::WHITE, 0.6),
            );
        }

        let prompt = if branch_choice {
            "LEFT/RIGHT OR 1/2 SELECT ROUTE  //  ENTER DEPLOY  //  R NEW SEASON  //  ESC TITLE"
        } else {
            "ENTER DEPLOY  //  R NEW SEASON  //  ESC TITLE"
        };
        font::stencil_text_centered(prompt, w * 0.5, h - 52.0, 1.6, with_alpha(pal::AMBER, 0.75));
        if self.campaign_has_save {
            font::stencil_text_centered(
                "CHECKPOINT SAVED",
                w * 0.5,
                h - 84.0,
                1.3,
                with_alpha(pal::WHITE, 0.35),
            );
        }
    }

    fn draw_briefing(&self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        font::stencil_text_glitch(
            "MISSION BRIEFING",
            w * 0.07,
            42.0,
            5.4,
            pal::WHITE,
            self.time,
        );
        font::stencil_text(
            &format!("RED DWARF // {}", self.arena.hud()),
            w * 0.072,
            102.0,
            2.0,
            pal::AMBER,
        );

        let px = w * 0.07;
        let py = 150.0;
        let pw = w * 0.58;
        let ph = h * 0.66;
        ui::draw_panel(px, py, pw, ph, 0.72);
        font::stencil_text(
            "DISTRESS LOG // 03:14",
            px + 34.0,
            py + 28.0,
            2.0,
            with_alpha(pal::AMBER, 0.8),
        );
        draw_line(
            px + 34.0,
            py + 54.0,
            px + pw - 34.0,
            py + 54.0,
            1.0,
            with_alpha(pal::AMBER, 0.3),
        );

        let lines: [&str; 10] = match self.arena {
            Arena::CargoBay => [
                "Deep space. The mining ship Red Dwarf is on silent running.",
                "",
                "Lister is in stasis. The Cat is asleep. Kryten is polishing",
                "something. Rimmer is... being Rimmer.",
                "",
                "A Dalek boarding pod has breached the outer hull and",
                "seized Cargo Bay 3. Emergency venting is authorised in",
                "five assault waves.",
                "",
                "Hold the bay. Protect the drive room. Do not be exterminated.",
            ],
            Arena::DriveRoom => [
                "Deep space. The mining ship Red Dwarf is on silent running.",
                "",
                "Lister is in stasis. The Cat is asleep. Kryten is polishing",
                "something. Rimmer is... being Rimmer.",
                "",
                "A Dalek boarding pod has cut through the hull and seized",
                "the Drive Room. Their target is the navigation console.",
                "",
                "Hold the console through the second assault wave.",
                "Defend the drive room. Do not be exterminated.",
            ],
            Arena::ObservationDeck => [
                "Deep space. The mining ship Red Dwarf is on silent running.",
                "",
                "Lister is in stasis. The Cat is asleep. Kryten is polishing",
                "something. Rimmer is... being Rimmer.",
                "",
                "A Dalek boarding pod has cut through the hull and seized",
                "the observation deck. The ship's star charts are exposed.",
                "",
                "Hold the gallery. Protect the navigation records.",
                "Survive. Do not be exterminated.",
            ],
            Arena::EngineRoom => [
                "Deep space. The mining ship Red Dwarf is on silent running.",
                "",
                "Lister is in stasis. The Cat is asleep. Kryten is polishing",
                "something. Rimmer is... being Rimmer.",
                "",
                "A Dalek boarding pod has cut through the hull and seized",
                "the engine room. The reactor is exposed.",
                "",
                "Hold the reactor approach. Protect the drive core.",
                "Do not be exterminated.",
            ],
            Arena::DieselDecks => [
                "Channel 01. The reality decoder has locked onto Red Dwarf.",
                "",
                "Holly has lost contact with the drive room. Three decoder",
                "fuses are scattered through the ship's service decks.",
                "",
                "Recover the fuses. Bring them to Holly in the Drive Room.",
                "",
                "Then find the maintenance lift and get out before the",
                "Inquisitor finds you.",
                "",
            ],
        };
        let full: String = lines.join("\n");
        let reveal = (self.briefing_t * 62.0) as usize;
        let shown: String = full.chars().take(reveal).collect();
        ui::draw_wrapped(
            &shown,
            px + 34.0,
            py + 92.0,
            pw - 68.0,
            26.0,
            37.0,
            pal::WHITE,
        );
        if reveal < full.chars().count() && ui::blinking(self.time) {
            draw_rectangle(px + 34.0, py + ph - 64.0, 14.0, 24.0, pal::AMBER);
        }

        let band_y = py + ph - 160.0;
        draw_line(
            px + 34.0,
            band_y,
            px + pw - 34.0,
            band_y,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        font::stencil_text(
            "MISSION PARAMETERS",
            px + 34.0,
            band_y + 16.0,
            1.8,
            with_alpha(pal::AMBER, 0.7),
        );
        let params = [
            (
                "OBJECTIVE",
                match self.arena {
                    Arena::CargoBay => "HOLD FOR 5 WAVES",
                    Arena::DriveRoom => "DEFEND NAV CONSOLE",
                    Arena::ObservationDeck => "HOLD FOR 5 WAVES",
                    Arena::EngineRoom => "HOLD THE REACTOR",
                    Arena::DieselDecks => "RECOVER DECODER FUSES",
                },
            ),
            ("LOADOUT", "TYPE-II PHASER"),
            ("SUPPORT", "HULL PATCHES"),
        ];
        for (i, (label, value)) in params.iter().enumerate() {
            let cx = px + 34.0 + i as f32 * (pw - 68.0) / 3.0;
            font::stencil_text(label, cx, band_y + 48.0, 1.4, with_alpha(pal::WHITE, 0.45));
            font::stencil_text(value, cx, band_y + 70.0, 2.0, pal::WHITE);
        }

        let rx = w * 0.69;
        let rw = w * 0.24;
        ui::draw_panel(rx, py, rw, ph, 0.62);
        font::stencil_text("THREAT PROFILE", rx + 26.0, py + 28.0, 2.0, pal::RED);
        draw_line(
            rx + 26.0,
            py + 54.0,
            rx + rw - 26.0,
            py + 54.0,
            1.0,
            with_alpha(pal::RED, 0.3),
        );
        ui::draw_dalek_schematic(
            rx + rw * 0.5,
            py + ph - 92.0,
            ph * 0.46,
            pal::RED,
            pal::AMBER,
        );
        font::stencil_text("DALEK DRONE", rx + 26.0, py + 72.0, 2.4, pal::WHITE);
        font::stencil_text(
            "ARMOUR: HEAVY",
            rx + 26.0,
            py + 100.0,
            1.6,
            with_alpha(pal::WHITE, 0.6),
        );
        font::stencil_text(
            "WEAKNESS: EYESTALK",
            rx + 26.0,
            py + 122.0,
            1.6,
            with_alpha(pal::AMBER, 0.8),
        );
        font::stencil_text("THREAT: EXTREME", rx + 26.0, py + 144.0, 1.6, pal::RED);
        font::stencil_text(
            match self.arena {
                Arena::CargoBay => "ENGAGEMENT: 5 WAVES",
                Arena::DriveRoom => "OBJECTIVE: NAV CONSOLE",
                Arena::ObservationDeck => "ENGAGEMENT: 5 WAVES",
                Arena::EngineRoom => "OBJECTIVE: REACTOR CORE",
                Arena::DieselDecks => "CHANNEL 01: DIESEL DECKS",
            },
            rx + 26.0,
            py + ph - 116.0,
            1.4,
            with_alpha(
                if self.arena == Arena::DriveRoom {
                    pal::AMBER
                } else {
                    pal::WHITE
                },
                0.5,
            ),
        );
        font::stencil_text(
            "EVAC: NOT AUTHORISED",
            rx + 26.0,
            py + ph - 94.0,
            1.4,
            with_alpha(pal::WHITE, 0.5),
        );
        font::stencil_text("STATUS: HOSTILE", rx + 26.0, py + ph - 72.0, 1.4, pal::RED);

        let prompt = if self.briefing_t < 6.8 {
            "ENTER TO SKIP TRANSMISSION"
        } else {
            "ENTER TO DEPLOY"
        };
        font::stencil_text_centered(prompt, w * 0.5, h - 66.0, 2.4, pal::AMBER);
        font::stencil_text_centered(
            "ESC TO STAND DOWN",
            w * 0.5,
            h - 34.0,
            1.6,
            with_alpha(pal::WHITE, 0.4),
        );
    }

    fn draw_help(&self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        font::stencil_text_glitch("FIELD MANUAL", w * 0.06, 42.0, 5.4, pal::WHITE, self.time);
        font::stencil_text(
            "CREW SURVIVAL NOTES // TYPE-II PHASER",
            w * 0.062,
            102.0,
            2.0,
            pal::AMBER,
        );

        let px = w * 0.06;
        let py = 140.0;
        let pw = w * 0.88;
        let ph = h - 300.0;
        ui::draw_panel(px, py, pw, ph, 0.66);
        let left_x = px + 44.0;
        let right_x = px + pw * 0.51;
        let top = py + 40.0;

        font::stencil_text("MOVEMENT", left_x, top, 2.6, pal::AMBER);
        draw_line(
            left_x,
            top + 32.0,
            left_x + 560.0,
            top + 32.0,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        ui::draw_keycap(left_x + 54.0, top + 52.0, "W", 36.0);
        ui::draw_keycap(left_x + 12.0, top + 92.0, "A", 36.0);
        ui::draw_keycap(left_x + 54.0, top + 92.0, "S", 36.0);
        ui::draw_keycap(left_x + 96.0, top + 92.0, "D", 36.0);
        ui::draw_wrapped(
            "WALK / STRAFE\nSPRINT: HOLD SHIFT\nJUMP: SPACE\nLOOK: MOUSE / ARROWS",
            left_x + 168.0,
            top + 74.0,
            360.0,
            22.0,
            31.0,
            pal::WHITE,
        );

        font::stencil_text("COMBAT", left_x, top + 206.0, 2.6, pal::AMBER);
        draw_line(
            left_x,
            top + 238.0,
            left_x + 560.0,
            top + 238.0,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        ui::draw_keycap(left_x + 12.0, top + 258.0, "LMB", 86.0);
        font::stencil_text(
            "FIRE TYPE-II PHASER",
            left_x + 118.0,
            top + 272.0,
            1.9,
            pal::WHITE,
        );
        ui::draw_keycap(left_x + 12.0, top + 304.0, "ESC", 86.0);
        font::stencil_text(
            "PAUSE / SYSTEM MENU",
            left_x + 118.0,
            top + 318.0,
            1.9,
            pal::WHITE,
        );
        ui::draw_wrapped(
            "The beam is a hitscan weapon. Aim at the eyestalk for double damage. Keep moving, use crates for cover and watch for plasma bolts. The scanner tracks nearby Daleks and the objective. In Channel 01 the purple Polymorphs are shape-shifting mimics: shoot them before they close. Simulants carry shotguns, GELFs spit acid, Wax Droids carry blades, Rogue Skutters swarm, and the Inquisitor is the level boss. The Mini-Season adds crew choice, a deck map and defend/repair/escort/hack missions. Free the trapped Canary. In the Engine Room, hack the reactor then reach the lift before the meltdown. Lister: hull and fire rate; Rimmer: resistance and a Q decoy; Cat: speed and a Q claw; Kryten: hull and a Q repair drone.",
            left_x,
            top + 374.0,
            600.0,
            22.0,
            31.0,
            with_alpha(pal::WHITE, 0.85),
        );

        font::stencil_text("TACTICAL NOTES", right_x, top, 2.6, pal::AMBER);
        draw_line(
            right_x,
            top + 32.0,
            right_x + 580.0,
            top + 32.0,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        ui::draw_wrapped(
            "Plasma bolts are slow; strafe and use cargo for cover. The eyestalk is the weak point: double damage.\n\nRecon Daleks rush and self-destruct - drop them early. Heavy Daleks lob mortars; leave the blast radius.\n\nSentinel Daleks shield their front: flank them or hit the eyestalk. Marksman Daleks paint a red laser before firing - keep moving.\n\nThe Supreme Dalek bursts and summons escorts as it degrades. Between waves, install one of three stacked upgrades.\n\nHull patches +28; the bay repairs 22 between waves. Drive Room: hold the console for 32 seconds in wave 2.\n\nTribbles are harmless: pet them for +10 score and they can soak a Dalek bolt. Klingon, Romulan and Gorn patrols shoot the Daleks first; fight beside them to earn a truce, or provoke them and they come for you.",
            right_x,
            top + 72.0,
            580.0,
            23.0,
            31.0,
            pal::WHITE,
        );

        draw_line(
            px + 40.0,
            py + ph - 70.0,
            px + pw - 40.0,
            py + ph - 70.0,
            1.0,
            with_alpha(pal::RED, 0.35),
        );
        font::stencil_text(
            "REMEMBER: KEEP MOVING // COVER BREAKS DALEK LINE OF SIGHT // AIM FOR THE EYESTALK",
            px + 44.0,
            py + ph - 48.0,
            1.9,
            with_alpha(pal::AMBER, 0.8),
        );

        font::stencil_text_centered("ENTER / ESC TO RETURN", w * 0.5, h - 54.0, 2.0, pal::AMBER);
    }

    fn draw_settings(&mut self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        font::stencil_text_glitch("SYSTEM CONFIG", w * 0.16, 42.0, 5.4, pal::WHITE, self.time);
        font::stencil_text(
            "HOLOGRAPHIC CONTROL INTERFACE",
            w * 0.162,
            102.0,
            2.0,
            pal::AMBER,
        );

        let px = w * 0.16;
        let py = 140.0;
        let pw = w * 0.68;
        let ph = h * 0.62;
        ui::draw_panel(px, py, pw, ph, 0.7);
        self.settings_rects.clear();

        let row_h = 52.0;
        let gap = 6.0;
        let start_y = py + 28.0;
        for i in 0..9 {
            let r = Rect::new(
                px + 28.0,
                start_y + i as f32 * (row_h + gap),
                pw - 56.0,
                row_h,
            );
            self.settings_rects.push(r);
            let selected = i == self.settings_index;
            if selected {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.35, 0.025, 0.02, 0.5));
                draw_rectangle(r.x, r.y, 3.0, r.h, pal::RED);
            }
            let label = match i {
                0 => "MOUSE SENSITIVITY",
                1 => "MUSIC VOLUME",
                2 => "EFFECTS VOLUME",
                3 => "DALEK DIFFICULTY",
                4 => "FULLSCREEN",
                5 => "FPS DISPLAY",
                6 => "RENDER SCALE",
                7 => "FACTION PRESENCE",
                _ => "SAVE & RETURN",
            };
            let label_col = if selected {
                pal::WHITE
            } else {
                with_alpha(pal::WHITE, 0.6)
            };
            font::stencil_text(label, r.x + 24.0, r.y + 19.0, 2.4, label_col);

            match i {
                0 | 1 | 2 => {
                    let (val, value) = match i {
                        0 => (
                            self.settings.sensitivity,
                            format!("{:.1}", self.settings.sensitivity),
                        ),
                        1 => (
                            self.settings.music,
                            format!("{:03}%", (self.settings.music * 100.0) as i32),
                        ),
                        _ => (
                            self.settings.sfx,
                            format!("{:03}%", (self.settings.sfx * 100.0) as i32),
                        ),
                    };
                    let frac = match i {
                        0 => (val - 0.2) / 2.8,
                        _ => val,
                    };
                    let bx = r.x + r.w - 470.0;
                    let by = r.y + 24.0;
                    let bw = 300.0;
                    draw_rectangle(bx, by, bw, 12.0, Color::new(0.02, 0.03, 0.04, 0.9));
                    draw_rectangle(
                        bx,
                        by,
                        bw * frac.clamp(0.0, 1.0),
                        12.0,
                        if selected { pal::AMBER } else { pal::AMBER_DIM },
                    );
                    draw_rectangle(
                        bx + bw * frac.clamp(0.0, 1.0) - 2.0,
                        by - 5.0,
                        5.0,
                        22.0,
                        pal::WHITE,
                    );
                    font::stencil_text(
                        &value,
                        r.x + r.w - 140.0,
                        r.y + 19.0,
                        2.2,
                        if selected { pal::AMBER } else { pal::WHITE },
                    );
                }
                3 => {
                    let bx = r.x + r.w - 565.0;
                    let labels = ["CADET", "STANDARD", "EXTERMINATE"];
                    for (k, lab) in labels.iter().enumerate() {
                        let active = k == self.settings.difficulty.index();
                        let b = Rect::new(bx + k as f32 * 178.0, r.y + 16.0, 170.0, 30.0);
                        draw_rectangle(
                            b.x,
                            b.y,
                            b.w,
                            b.h,
                            if active {
                                Color::new(0.5, 0.16, 0.06, 0.75)
                            } else {
                                Color::new(0.05, 0.07, 0.08, 0.8)
                            },
                        );
                        draw_rectangle_lines(
                            b.x,
                            b.y,
                            b.w,
                            b.h,
                            1.0,
                            if active {
                                pal::AMBER
                            } else {
                                with_alpha(pal::WHITE, 0.25)
                            },
                        );
                        font::stencil_text(
                            lab,
                            b.x + (170.0 - font::stencil_width(lab, 1.9)) * 0.5,
                            b.y + 10.0,
                            1.9,
                            if active {
                                pal::WHITE
                            } else {
                                with_alpha(pal::WHITE, 0.55)
                            },
                        );
                    }
                }
                4 | 5 => {
                    let enabled = if i == 4 {
                        self.settings.fullscreen
                    } else {
                        self.settings.show_fps
                    };
                    let value = if enabled { "ON" } else { "OFF" };
                    font::stencil_text(
                        value,
                        r.x + r.w - 110.0,
                        r.y + 19.0,
                        2.4,
                        if selected { pal::AMBER } else { pal::WHITE },
                    );
                }
                6 => {
                    let pct = (self.settings.render_scale * 100.0).round() as i32;
                    font::stencil_text(
                        &format!("{}%", pct),
                        r.x + r.w - 140.0,
                        r.y + 19.0,
                        2.4,
                        if selected { pal::AMBER } else { pal::WHITE },
                    );
                }
                7 => {
                    font::stencil_text(
                        self.settings.faction_presence.name(),
                        r.x + r.w - 240.0,
                        r.y + 16.0,
                        1.9,
                        if selected { pal::AMBER } else { pal::WHITE },
                    );
                }
                _ => {
                    font::stencil_text(
                        "BACK",
                        r.x + r.w - 120.0,
                        r.y + 20.0,
                        1.9,
                        with_alpha(pal::WHITE, 0.55),
                    );
                }
            }
        }

        let note_y = py + ph - 70.0;
        draw_line(
            px + 28.0,
            note_y - 14.0,
            px + pw - 28.0,
            note_y - 14.0,
            1.0,
            with_alpha(pal::AMBER, 0.25),
        );
        ui::draw_wrapped(
            self.settings.difficulty.description(),
            px + 30.0,
            note_y,
            pw - 60.0,
            20.0,
            26.0,
            with_alpha(pal::WHITE, 0.7),
        );
        font::stencil_text(
            "UP/DOWN SELECT // LEFT/RIGHT ADJUST // ENTER CONFIRM // ESC BACK",
            px + 30.0,
            note_y + 38.0,
            1.5,
            with_alpha(pal::AMBER, 0.6),
        );
    }

    fn draw_scores(&mut self) {
        ui::begin_ui();
        ui::draw_starfield(self.time);
        let (w, h) = ui::dimensions();
        font::stencil_text_glitch("SERVICE RECORD", w * 0.14, 42.0, 5.4, pal::WHITE, self.time);
        font::stencil_text(
            "RED DWARF CREW COMBAT LOG // TOP RUNS",
            w * 0.142,
            102.0,
            2.0,
            pal::AMBER,
        );

        let px = w * 0.14;
        let py = 150.0;
        let pw = w * 0.72;
        let ph = h * 0.58;
        ui::draw_panel(px, py, pw, ph, 0.7);

        let cols = [
            (px + 34.0, "RANK"),
            (px + 150.0, "SCORE"),
            (px + 360.0, "WAVE"),
            (px + 500.0, "KILLS"),
            (px + 650.0, "ACCURACY"),
        ];
        for (x, label) in cols {
            font::stencil_text(label, x, py + 30.0, 2.0, with_alpha(pal::AMBER, 0.8));
        }
        draw_line(
            px + 30.0,
            py + 64.0,
            px + pw - 30.0,
            py + 64.0,
            1.0,
            with_alpha(pal::AMBER, 0.3),
        );

        if self.scores.entries.is_empty() {
            font::stencil_text_centered(
                "NO RUNS LOGGED // THE DALEKS ARE WAITING",
                w * 0.5,
                py + 210.0,
                2.8,
                with_alpha(pal::WHITE, 0.65),
            );
            font::stencil_text_centered(
                "COMPLETE A MISSION TO APPEAR ON THE SERVICE RECORD",
                w * 0.5,
                py + 252.0,
                1.6,
                with_alpha(pal::AMBER, 0.55),
            );
            for i in 0..4 {
                let ly = py + 300.0 + i as f32 * 44.0;
                draw_line(
                    px + 34.0,
                    ly,
                    px + pw - 34.0,
                    ly,
                    1.0,
                    Color::new(0.2, 0.2, 0.18, 0.16),
                );
            }
        } else {
            for (i, e) in self.scores.entries.iter().enumerate() {
                let y = py + 102.0 + i as f32 * 44.0;
                let highlight = i == 0;
                let c = if highlight { pal::AMBER } else { pal::WHITE };
                if highlight {
                    draw_rectangle(
                        px + 22.0,
                        y - 27.0,
                        pw - 44.0,
                        40.0,
                        Color::new(0.35, 0.09, 0.02, 0.35),
                    );
                }
                font::stencil_text(&format!("{:02}", i + 1), px + 48.0, y - 15.0, 2.2, c);
                font::stencil_text(&format!("{:06}", e.score), px + 150.0, y - 15.0, 2.6, c);
                font::stencil_text(
                    &format!("{}/{}", e.wave, MAX_WAVES),
                    px + 376.0,
                    y - 15.0,
                    2.2,
                    c,
                );
                font::stencil_text(&format!("{:02}", e.kills), px + 516.0, y - 15.0, 2.2, c);
                font::stencil_text(
                    &format!("{:.0}%", e.accuracy * 100.0),
                    px + 670.0,
                    y - 15.0,
                    2.2,
                    c,
                );
            }
        }

        self.scores_menu
            .draw(w * 0.5 - 190.0, h - 160.0, 380.0, 48.0, 0.0);
        font::stencil_text_centered(
            "ENTER / ESC TO RETURN",
            w * 0.5,
            h - 50.0,
            1.6,
            with_alpha(pal::WHITE, 0.55),
        );
    }

    fn draw_game_scene(&self) -> Camera3D {
        let cam = self.game.camera();
        set_camera(&cam);
        self.world.draw();
        self.game.draw_world(&self.assets, &self.world);
        set_default_camera();
        cam
    }

    fn ensure_scene_target(&mut self) -> Option<RenderTarget> {
        let scale = self.settings.render_scale.clamp(0.5, 1.0);
        if scale >= 0.999 {
            self.scene_target = None;
            return None;
        }
        let w = (screen_width() * scale).round().max(320.0) as u32;
        let h = (screen_height() * scale).round().max(180.0) as u32;
        if self.scene_target.is_none() || self.scene_target_size != (w, h) {
            let rt = macroquad::texture::render_target_ex(
                w,
                h,
                macroquad::texture::RenderTargetParams {
                    sample_count: 1,
                    depth: true,
                },
            );
            rt.texture.set_filter(FilterMode::Linear);
            self.scene_target = Some(rt);
            self.scene_target_size = (w, h);
        }
        self.scene_target.clone()
    }

    fn draw_game_scene_to(&self, target: &RenderTarget) -> Camera3D {
        let mut cam = self.game.camera();
        cam.render_target = Some(target.clone());
        cam.aspect = Some(target.texture.width() / target.texture.height());
        set_camera(&cam);
        clear_background(self.world.sky_color());
        self.world.draw();
        self.game.draw_world(&self.assets, &self.world);
        set_default_camera();
        cam
    }

    fn draw_playing(&mut self) {
        let target = self.ensure_scene_target();
        let cam = if let Some(rt) = target {
            let cam = self.draw_game_scene_to(&rt);
            draw_texture_ex(
                &rt.texture,
                0.0,
                0.0,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(screen_width(), screen_height())),
                    flip_y: true,
                    ..Default::default()
                },
            );
            cam
        } else {
            self.draw_game_scene()
        };
        if self.room_shots.is_some() && std::env::var("RD_SHOT_HUD").is_err() {
            return;
        }
        ui::begin_ui();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        self.game.draw_enemy_bars(&cam);
        self.game.draw_hud(&self.assets);
        self.draw_scanner();
        if self.settings.show_fps {
            let (w, _) = ui::dimensions();
            let text = if self.fps > 0.0 {
                format!("FPS {:.0}", self.fps)
            } else {
                "FPS --".to_owned()
            };
            let px = 2.0;
            let tw = font::stencil_width(&text, px);
            let x = w - 24.0 - tw;
            draw_rectangle(
                x - 8.0,
                126.0,
                tw + 16.0,
                28.0,
                Color::new(0.0, 0.008, 0.012, 0.32),
            );
            let col = if self.fps >= 58.0 {
                pal::GREEN
            } else if self.fps >= 40.0 {
                pal::AMBER
            } else {
                pal::RED
            };
            font::stencil_text(&text, x, 132.0, px, with_alpha(col, 0.9));
        }
    }

    fn draw_scanner(&self) {
        let (w, h) = ui::dimensions();
        let cx = w * 0.5;
        let cy = h - 110.0;
        let r = 78.0;
        let p = &self.game.player;
        let sy = p.yaw.sin();
        let cyaw = p.yaw.cos();
        let scale = r / 22.0;

        draw_circle(cx, cy, r + 5.0, Color::new(0.0, 0.008, 0.012, 0.5));
        draw_circle_lines(cx, cy, r, 1.0, with_alpha(pal::CYAN, 0.22));
        draw_circle_lines(cx, cy, r * 0.55, 1.0, with_alpha(pal::CYAN, 0.09));
        draw_line(cx - r, cy, cx + r, cy, 1.0, with_alpha(pal::CYAN, 0.07));
        draw_line(cx, cy - r, cx, cy + r, 1.0, with_alpha(pal::CYAN, 0.07));
        let sweep = self.time * 1.2;
        draw_line(
            cx,
            cy,
            cx + sweep.cos() * r,
            cy + sweep.sin() * r,
            1.2,
            with_alpha(pal::CYAN, 0.18),
        );
        draw_triangle(
            vec2(cx, cy - 5.0),
            vec2(cx - 3.5, cy + 4.0),
            vec2(cx + 3.5, cy + 4.0),
            with_alpha(pal::CYAN, 0.9),
        );

        let to_radar = |pos: Vec3| {
            let dx = pos.x - p.pos.x;
            let dz = pos.z - p.pos.z;
            let rx = dx * cyaw + dz * sy;
            let rz = dx * sy - dz * cyaw;
            let dist = (dx * dx + dz * dz).sqrt();
            let mut ox = rx * scale;
            let mut oy = -rz * scale;
            let len = (ox * ox + oy * oy).sqrt();
            if len > r - 5.0 {
                ox *= (r - 5.0) / len;
                oy *= (r - 5.0) / len;
            }
            (ox, oy, dist)
        };

        for e in &self.game.enemies {
            if e.spawn_t < 0.55 {
                continue;
            }
            let (ox, oy, dist) = to_radar(e.pos);
            if dist > 26.0 {
                continue;
            }
            let alpha = (1.0 - dist / 26.0).clamp(0.2, 0.85);
            let (col, size) = match e.kind {
                EnemyKind::Supreme => (Color::new(1.0, 0.15, 0.1, alpha), 3.4),
                EnemyKind::Heavy => (Color::new(1.0, 0.5, 0.1, alpha), 3.0),
                EnemyKind::Sentinel => (with_alpha(pal::CYAN, alpha), 2.8),
                EnemyKind::Marksman => (Color::new(0.86, 0.55, 1.0, alpha), 2.4),
                EnemyKind::Klingon => (with_alpha(e.kind.faction().accent(), alpha), 2.8),
                EnemyKind::RomulanScout => (with_alpha(e.kind.faction().accent(), alpha), 2.5),
                EnemyKind::RomulanCommander => (with_alpha(e.kind.faction().accent(), alpha), 3.0),
                EnemyKind::GornWarrior => (with_alpha(e.kind.faction().accent(), alpha), 3.0),
                EnemyKind::Recon => (with_alpha(pal::AMBER, alpha), 2.2),
                _ => (with_alpha(pal::RED, alpha), 2.2),
            };
            draw_circle(cx + ox, cy + oy, size, col);
        }

        if let Some(o) = &self.game.objective {
            if o.active {
                let (ox, oy, _) = to_radar(o.center);
                let col = if o.contested {
                    with_alpha(pal::RED, 0.95)
                } else {
                    with_alpha(pal::CYAN, 0.9)
                };
                draw_circle_lines(cx + ox, cy + oy, 5.0, 1.5, col);
                draw_circle(cx + ox, cy + oy, 1.8, col);
            }
        }

        for t in self.game.tribbles.iter() {
            let (ox, oy, dist) = to_radar(t.pos);
            if dist > 20.0 {
                continue;
            }
            let alpha = (1.0 - dist / 20.0).clamp(0.25, 0.85);
            draw_circle(
                cx + ox,
                cy + oy,
                1.5,
                Color::new(t.tint_color().r, t.tint_color().g, t.tint_color().b, alpha),
            );
        }

        let count = self.game.tribbles.count();
        let label = if count > 0 {
            format!("PROXIMITY SCAN // TRIBBLES {}", count)
        } else {
            "PROXIMITY SCAN".to_owned()
        };
        let label_size = self.game.hud_scale(1.1);
        font::stencil_text_centered(
            &label,
            cx,
            cy - r - 18.0,
            label_size,
            with_alpha(pal::WHITE, 0.28),
        );
    }

    fn draw_paused(&mut self) {
        let _ = self.draw_game_scene();
        ui::begin_ui();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        let (w, h) = ui::dimensions();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.005, 0.01, 0.68));
        let pw = 760.0;
        let ph = 660.0;
        let px = (w - pw) * 0.5;
        let py = 120.0;
        ui::draw_panel(px, py, pw, ph, 0.82);
        font::stencil_text_glitch("PAUSED", px + 50.0, py + 40.0, 5.2, pal::WHITE, self.time);
        font::stencil_text(
            &format!("MISSION SUSPENDED // {}", self.arena.label()),
            px + 52.0,
            py + 106.0,
            1.9,
            with_alpha(pal::AMBER, 0.7),
        );
        draw_line(
            px + 50.0,
            py + 136.0,
            px + pw - 50.0,
            py + 136.0,
            1.0,
            with_alpha(pal::AMBER, 0.3),
        );
        self.pause_menu
            .draw(px + 50.0, py + 170.0, pw - 100.0, 54.0, 8.0);
        let sy = py + ph - 92.0;
        draw_line(
            px + 50.0,
            sy - 18.0,
            px + pw - 50.0,
            sy - 18.0,
            1.0,
            with_alpha(pal::WHITE, 0.15),
        );
        font::stencil_text(
            &format!(
                "WAVE {}/{}   SCORE {:06}   HULL {:03}",
                self.game.wave.max(1),
                MAX_WAVES,
                self.game.score,
                self.game.player.health.ceil() as i32
            ),
            px + 50.0,
            sy,
            2.0,
            with_alpha(pal::WHITE, 0.6),
        );
        font::stencil_text_centered(
            "ESC TO RESUME",
            w * 0.5,
            h - 42.0,
            1.8,
            with_alpha(pal::AMBER, 0.65),
        );
    }

    fn draw_intermission(&mut self) {
        let _ = self.draw_game_scene();
        ui::begin_ui();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        let (w, h) = ui::dimensions();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.005, 0.01, 0.68));
        let pw = 1060.0;
        let ph = 500.0;
        let px = (w - pw) * 0.5;
        let py = 110.0;
        ui::draw_panel(px, py, pw, ph, 0.88);
        let cleared_label = if let Some(c) = &self.campaign {
            format!("NODE {} CLEARED", c.step + 1)
        } else {
            format!("WAVE {} CLEARED", self.game.wave)
        };
        font::stencil_text_glitch(
            &cleared_label,
            px + 44.0,
            py + 30.0,
            4.6,
            pal::WHITE,
            self.time,
        );
        font::stencil_text(
            "FIELD UPGRADE AVAILABLE // INSTALL ONE SYSTEM",
            px + 46.0,
            py + 92.0,
            1.9,
            pal::AMBER,
        );
        let info = format!(
            "HULL {:03}   SCORE {:06}   MODULES {:02}",
            self.game.player.health.ceil() as i32,
            self.game.score,
            self.game.module_count()
        );
        let iw = font::stencil_width(&info, 1.5);
        font::stencil_text(
            &info,
            px + pw - 46.0 - iw,
            py + 94.0,
            1.5,
            with_alpha(pal::WHITE, 0.6),
        );
        draw_line(
            px + 44.0,
            py + 120.0,
            px + pw - 44.0,
            py + 120.0,
            1.0,
            with_alpha(pal::AMBER, 0.3),
        );

        self.draft_rects.clear();
        let cw = 304.0;
        let ch = 258.0;
        let gap = 22.0;
        let total = cw * 3.0 + gap * 2.0;
        let cx0 = (w - total) * 0.5;
        let cy = py + 142.0;
        for i in 0..3 {
            let x = cx0 + i as f32 * (cw + gap);
            self.draft_rects.push(Rect::new(x, cy, cw, ch));
            let up = self.game.draft[i];
            let selected = self.game.draft_active && i == self.draft_index;
            let accent = up.accent();
            draw_rectangle(
                x,
                cy,
                cw,
                ch,
                Color::new(0.018, 0.024, 0.03, if selected { 0.97 } else { 0.82 }),
            );
            if selected {
                draw_rectangle(
                    x,
                    cy,
                    cw,
                    ch,
                    Color::new(accent.r, accent.g, accent.b, 0.045),
                );
            }
            draw_rectangle_lines(
                x,
                cy,
                cw,
                ch,
                if selected { 2.0 } else { 1.0 },
                with_alpha(accent, if selected { 0.95 } else { 0.4 }),
            );
            draw_rectangle(
                x,
                cy,
                cw,
                4.0,
                with_alpha(accent, if selected { 1.0 } else { 0.6 }),
            );
            if selected {
                draw_rectangle(x, cy + ch - 4.0, cw, 4.0, with_alpha(accent, 0.9));
            }
            font::stencil_text(up.tag(), x + 20.0, cy + 18.0, 1.5, with_alpha(accent, 0.9));
            let key = format!("{}", i + 1);
            ui::draw_keycap(x + cw - 58.0, cy + 12.0, &key, 38.0);
            font::stencil_text(up.name(), x + 20.0, cy + 58.0, 2.4, pal::WHITE);
            draw_line(
                x + 20.0,
                cy + 96.0,
                x + cw - 20.0,
                cy + 96.0,
                1.0,
                with_alpha(accent, 0.25),
            );
            ui::draw_wrapped(
                up.desc(),
                x + 20.0,
                cy + 116.0,
                cw - 40.0,
                18.0,
                23.0,
                with_alpha(pal::WHITE, 0.72),
            );
            let owned = self.game.loadout.picked[up.index()];
            if owned > 0 {
                font::stencil_text(
                    &format!("INSTALLED x{}", owned),
                    x + 20.0,
                    cy + ch - 40.0,
                    1.4,
                    with_alpha(accent, 0.85),
                );
            }
            if selected {
                let label = "SELECTED";
                let lw = font::stencil_width(label, 1.3);
                font::stencil_text(
                    label,
                    x + cw - 20.0 - lw,
                    cy + ch - 28.0,
                    1.3,
                    with_alpha(accent, 0.9),
                );
            }
        }

        let summary = self.game.module_summary();
        if summary.is_empty() {
            font::stencil_text(
                "NO MODULES INSTALLED",
                px + 46.0,
                py + ph - 92.0,
                1.3,
                with_alpha(pal::WHITE, 0.35),
            );
        } else {
            font::stencil_text(
                &summary,
                px + 46.0,
                py + ph - 92.0,
                1.3,
                with_alpha(pal::CYAN, 0.65),
            );
        }

        let (next_label, next_red) = if let Some(c) = &self.campaign {
            match c.step + 1 {
                1 => ("NEXT: CHOOSE YOUR ROUTE".to_string(), false),
                2 => ("NEXT: CARGO BAY // ESCORT".to_string(), false),
                3 => ("NEXT: ENGINE ROOM // HACK THE REACTOR".to_string(), false),
                _ => ("NEXT: ENGINE ROOM // SUPREME DALEK".to_string(), true),
            }
        } else {
            let next = (self.game.wave + 1).min(MAX_WAVES);
            if next == MAX_WAVES {
                ("NEXT: WAVE 5 // SUPREME DALEK".to_string(), true)
            } else if next == 2 {
                (
                    "NEXT: WAVE 2 // DEFEND THE NAVIGATION CONSOLE".to_string(),
                    false,
                )
            } else {
                (format!("NEXT: WAVE {} // DALEK INCURSION", next), false)
            }
        };
        font::stencil_text(
            &next_label,
            px + 46.0,
            py + ph - 58.0,
            1.7,
            if next_red { pal::RED } else { pal::AMBER },
        );

        if self.game.draft_active {
            let remaining = (20.0 - self.intermission_timer).max(0.0);
            let auto = format!("AUTO-INSTALL IN {:.0}", remaining);
            let aw = font::stencil_width(&auto, 1.5);
            font::stencil_text(
                &auto,
                px + pw - 46.0 - aw,
                py + ph - 58.0,
                1.5,
                if remaining < 5.0 {
                    pal::RED
                } else {
                    with_alpha(pal::WHITE, 0.55)
                },
            );
            font::stencil_text_centered(
                "1 / 2 / 3 OR CLICK TO INSTALL // ARROWS TO BROWSE",
                w * 0.5,
                py + ph - 28.0,
                1.6,
                with_alpha(pal::AMBER, 0.8),
            );
        } else {
            font::stencil_text_centered(
                "PRESS ENTER TO CONTINUE",
                w * 0.5,
                py + ph - 28.0,
                2.0,
                pal::AMBER,
            );
        }
    }

    fn draw_stats_panel(&self, px: f32, py: f32, pw: f32, ph: f32) {
        ui::draw_panel(px, py, pw, ph, 0.72);
        let stats = [
            ("SCORE", format!("{:06}", self.last_stats.score)),
            (
                "WAVE",
                format!("{}/{}", self.last_stats.wave.min(MAX_WAVES), MAX_WAVES),
            ),
            ("KILLS", format!("{:02}", self.last_stats.kills)),
            (
                "ACCURACY",
                format!("{:.0}%", self.last_stats.accuracy() * 100.0),
            ),
            (
                "TIME",
                format!(
                    "{:02}:{:02}",
                    (self.last_stats.seconds as u32) / 60,
                    (self.last_stats.seconds as u32) % 60
                ),
            ),
        ];
        let cols = 5;
        let cell = pw / cols as f32;
        for (i, (label, value)) in stats.iter().enumerate() {
            let cx = px + cell * (i as f32 + 0.5);
            font::stencil_text_centered(label, cx, py + 34.0, 1.8, with_alpha(pal::AMBER, 0.75));
            let vw = font::stencil_width(value, 3.8);
            font::stencil_text(value, cx - vw * 0.5, py + 64.0, 3.8, pal::WHITE);
        }
        if let Some(c) = &self.campaign {
            let route = if c.route.is_empty() {
                "CARGO BAY -> ENGINE ROOM".to_string()
            } else {
                let names: Vec<&str> = c.route.iter().map(|b| b.label()).collect();
                format!("CARGO BAY -> {} -> ENGINE ROOM", names.join(" / "))
            };
            font::stencil_text_centered(
                &format!("CREW: {} // {}", c.crew.name(), route),
                px + pw * 0.5,
                py + 112.0,
                1.3,
                with_alpha(pal::WHITE, 0.5),
            );
        }
        if self.new_high_score {
            font::stencil_text_centered(
                "SERVICE RECORD UPDATED",
                px + pw * 0.5,
                py + ph - 24.0,
                2.0,
                pal::GREEN,
            );
        }
    }

    fn draw_game_over(&mut self) {
        let _ = self.draw_game_scene();
        ui::begin_ui();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        let (w, h) = ui::dimensions();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.08, 0.0, 0.0, 0.72));
        let title = self.over_title;
        font::stencil_text_glitch(
            title,
            (w - font::stencil_width(title, 9.5)) * 0.5,
            h * 0.075,
            9.5,
            pal::RED,
            self.time,
        );
        font::stencil_text_centered(
            &if self.campaign.is_some() {
                format!("THE MINI-SEASON ENDS // {}", self.arena.label())
            } else {
                format!("THE DALEKS HAVE SEIZED {}", self.arena.label())
            },
            w * 0.5,
            h * 0.075 + 100.0,
            2.4,
            with_alpha(pal::WHITE, 0.7),
        );
        let pw = 900.0;
        let px = (w - pw) * 0.5;
        let py = h * 0.28;
        self.draw_stats_panel(px, py, pw, 180.0);
        font::stencil_text_centered(
            &format!(
                "TRIBBLES PETTED {} // POPPED {} // BOLTS ABSORBED {}",
                self.game.tribbles.petted, self.game.tribbles.popped, self.game.tribbles.absorbed
            ),
            w * 0.5,
            py + 198.0,
            1.3,
            with_alpha(pal::WHITE, 0.5),
        );
        self.over_menu
            .draw(w * 0.5 - 240.0, py + 230.0, 480.0, 52.0, 8.0);
        font::stencil_text_centered(
            match self.arena {
                Arena::CargoBay => "RETRY TO RE-ENTER THE BAY",
                Arena::DriveRoom => "RETRY TO HOLD THE CONSOLE",
                Arena::ObservationDeck => "RETRY TO HOLD THE DECK",
                Arena::EngineRoom => "RETRY TO HOLD THE REACTOR",
                Arena::DieselDecks => "RETRY CHANNEL 01",
            },
            w * 0.5,
            h - 42.0,
            1.7,
            with_alpha(pal::AMBER, 0.6),
        );
    }

    fn draw_victory(&mut self) {
        let _ = self.draw_game_scene();
        ui::begin_ui();
        ui::draw_vignette(&self.assets.tex.vignette, WHITE);
        let (w, h) = ui::dimensions();
        draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.02, 0.005, 0.66));
        let campaign_win = self
            .campaign
            .as_ref()
            .map_or(false, |c| c.step + 1 >= c.total);
        let title = if campaign_win {
            "MINI-SEASON SECURED"
        } else {
            match self.arena {
                Arena::CargoBay => "BAY SECURED",
                Arena::DriveRoom => "CONSOLE SECURED",
                Arena::ObservationDeck => "DECK SECURED",
                Arena::EngineRoom => "REACTOR SECURED",
                Arena::DieselDecks => "CHANNEL 01 CLEARED",
            }
        };
        font::stencil_text_glitch(
            title,
            (w - font::stencil_width(title, 9.5)) * 0.5,
            h * 0.07,
            9.5,
            pal::GREEN,
            self.time,
        );
        font::stencil_text_centered(
            if campaign_win {
                "THE SHIP ENDURES // DALEKS PURGED"
            } else {
                match self.arena {
                    Arena::CargoBay => "THE DRIVE ROOM HAS VENTED CARGO BAY 3",
                    Arena::DriveRoom => "THE DRIVE ROOM HOLDS // DALEKS PURGED",
                    Arena::ObservationDeck => "THE OBSERVATION DECK HOLDS // DALEKS PURGED",
                    Arena::EngineRoom => "THE ENGINE ROOM HOLDS // DALEKS PURGED",
                    Arena::DieselDecks => "REALITY DOOR SECURED // SIGNAL TO CHANNEL 02",
                }
            },
            w * 0.5,
            h * 0.07 + 100.0,
            2.4,
            with_alpha(pal::WHITE, 0.7),
        );
        ui::draw_wrapped(
            if campaign_win {
                "The bridge is quiet. Lister puts the kettle on. Rimmer claims it was his plan all along."
            } else {
                "The Daleks are gone. Lister can have his curry. The ship is safe... for now."
            },
            w * 0.5 - 430.0,
            h * 0.20,
            860.0,
            23.0,
            31.0,
            with_alpha(pal::AMBER, 0.8),
        );
        let pw = 900.0;
        let px = (w - pw) * 0.5;
        let py = h * 0.30;
        self.draw_stats_panel(px, py, pw, 180.0);
        font::stencil_text_centered(
            &format!(
                "TRIBBLES PETTED {} // POPPED {} // BOLTS ABSORBED {}",
                self.game.tribbles.petted, self.game.tribbles.popped, self.game.tribbles.absorbed
            ),
            w * 0.5,
            py + 198.0,
            1.3,
            with_alpha(pal::WHITE, 0.5),
        );
        self.victory_menu
            .draw(w * 0.5 - 240.0, py + 230.0, 480.0, 52.0, 8.0);
        font::stencil_text_centered(
            "THE RED DWARF ENDURES",
            w * 0.5,
            h - 40.0,
            1.8,
            with_alpha(pal::GREEN, 0.65),
        );
    }
}

fn capture_dwell(step: usize) -> f32 {
    match step {
        0 => 1.2,
        1 => 2.0,
        2 => 1.0,
        3 => 1.2,
        4 => 1.0,
        5 => 1.8,
        6 => 1.0,
        7 => 1.4,
        8 => 1.2,
        9 => 1.2,
        10 => 1.2,
        11 => 1.6,
        12 => 1.0,
        _ => 0.5,
    }
}

fn capture_name(step: usize) -> &'static str {
    match step {
        0 => "welcome",
        1 => "briefing",
        2 => "help",
        3 => "settings",
        4 => "scores",
        5 => "gameplay",
        6 => "pause",
        7 => "intermission",
        8 => "game_over",
        9 => "victory",
        10 => "crew_select",
        11 => "deck_map",
        12 => "style_lab",
        _ => "shot",
    }
}

fn enter_fullscreen() {
    set_fullscreen(true);
    let (w, h) = macroquad::miniquad::window::screen_size();
    let scale = macroquad::miniquad::window::dpi_scale();
    if w > 1.0 && h > 1.0 {
        request_new_screen_size(w / scale, h / scale);
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    if let Ok(dir) = std::env::var("RD_DUMP_AUDIO") {
        match audio::dump_audio(&dir) {
            Ok(()) => println!("wrote procedural audio to {dir}"),
            Err(e) => eprintln!("audio dump failed: {e}"),
        }
        std::process::exit(0);
    }
    let settings = Settings::load();
    let scores = Scores::load();
    let assets = Assets::new();
    let mut audio = Audio::new().await;
    audio.set_music_volume(settings.music);
    audio.set_sfx_volume(settings.sfx);
    audio.start(settings.music);
    let mut app = App::new(assets, audio, settings.clone(), scores);
    app.apply_volumes();

    let windowed = std::env::var("RD_WINDOWED").is_ok();
    if std::env::var("RD_STEALTH").is_ok() {
        app.start_stealth_run();
        if std::env::var("RD_AUTOPLAY").is_ok() {
            app.autoplay = true;
        }
        if !windowed {
            enter_fullscreen();
        }
    } else if let Ok(dir) = std::env::var("RD_CHANNEL01_SHOTS") {
        app.start_channel01();
        app.start_room_shots(dir);
        if !windowed {
            enter_fullscreen();
        }
    } else if let Ok(dir) = std::env::var("RD_CAPTURE_DIR") {
        app.start_capture(dir);
        if !windowed {
            enter_fullscreen();
        }
    } else if std::env::var("RD_CHANNEL01").is_ok() {
        app.start_channel01();
        if std::env::var("RD_AUTOPLAY").is_ok() {
            app.autoplay = true;
        }
        if !windowed {
            enter_fullscreen();
        }
    } else if std::env::var("RD_AUTOPLAY").is_ok() {
        app.autoplay = true;
        if std::env::var("RD_CAMPAIGN").is_ok() {
            if std::env::var("RD_CAMPAIGN_RESUME").is_ok() {
                app.start_or_resume_campaign();
            } else {
                app.start_campaign_autoplay();
            }
        } else {
            app.start_new_run(false);
        }
        if !windowed {
            enter_fullscreen();
        }
    } else {
        app.unlock_mouse();
        if settings.fullscreen && !windowed {
            enter_fullscreen();
        }
    }

    loop {
        let dt = get_frame_time().min(0.05);
        app.update(dt);
        app.draw();
        if let Some(path) = app.pending_shot.take() {
            let mut image = get_screen_data();
            for px in image.bytes.chunks_exact_mut(4) {
                px[3] = 255;
            }
            image.export_png(&path);
            app.capture_saved();
        }
        next_frame().await;
    }
}
