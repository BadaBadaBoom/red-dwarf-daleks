use std::fs;

use macroquad::prelude::Color;

use crate::gfx::pal;
use crate::settings::config_dir;
use crate::upgrades::Upgrade;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Crew {
    Lister,
    Rimmer,
    Cat,
    Kryten,
}

impl Crew {
    pub const ALL: [Crew; 4] = [Crew::Lister, Crew::Rimmer, Crew::Cat, Crew::Kryten];

    pub fn index(self) -> usize {
        match self {
            Crew::Lister => 0,
            Crew::Rimmer => 1,
            Crew::Cat => 2,
            Crew::Kryten => 3,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(Self::ALL.len() - 1)]
    }

    pub fn name(self) -> &'static str {
        match self {
            Crew::Lister => "LISTER",
            Crew::Rimmer => "RIMMER",
            Crew::Cat => "THE CAT",
            Crew::Kryten => "KRYTEN",
        }
    }

    pub fn role(self) -> &'static str {
        match self {
            Crew::Lister => "SLACKER / SCAVENGER",
            Crew::Rimmer => "HOLOGRAM SUPPORT",
            Crew::Cat => "SPEED / STYLE",
            Crew::Kryten => "ENGINEER",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Crew::Lister => "Cheap curry, cheaper luck. Starts with +10 hull and +5% fire rate.",
            Crew::Rimmer => {
                "A hologram with a plan. +15% damage resistance and a deployable decoy."
            }
            Crew::Cat => "Fast and vain. +12% move speed and a close-range claw swipe.",
            Crew::Kryten => "Repairs and drones. +20 max hull and a healing repair drone.",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            Crew::Lister => pal::AMBER,
            Crew::Rimmer => pal::CYAN,
            Crew::Cat => Color::new(0.55, 1.0, 0.65, 1.0),
            Crew::Kryten => Color::new(0.45, 0.95, 0.8, 1.0),
        }
    }

    pub fn max_hull_bonus(self) -> f32 {
        match self {
            Crew::Lister => 10.0,
            Crew::Rimmer => 0.0,
            Crew::Cat => 0.0,
            Crew::Kryten => 20.0,
        }
    }

    pub fn fire_rate_bonus(self) -> f32 {
        match self {
            Crew::Lister => 0.05,
            _ => 0.0,
        }
    }

    pub fn resist_bonus(self) -> f32 {
        match self {
            Crew::Rimmer => 0.15,
            _ => 0.0,
        }
    }

    pub fn speed_bonus(self) -> f32 {
        match self {
            Crew::Cat => 0.12,
            _ => 0.0,
        }
    }

    pub fn ability_name(self) -> &'static str {
        match self {
            Crew::Lister => "SLACKER'S LUCK",
            Crew::Rimmer => "HOLOGRAM DECOY",
            Crew::Cat => "CLAW SWIPE",
            Crew::Kryten => "REPAIR DRONE",
        }
    }

    pub fn low_health_bark(self) -> &'static str {
        match self {
            Crew::Lister => "LISTER: I'M TOO YOUNG TO BE THIS OLD",
            Crew::Rimmer => "RIMMER: I'M DEAD ALREADY, BUT STILL",
            Crew::Cat => "CAT: NOT THE FACE!",
            Crew::Kryten => "KRYTEN: HULL BREACH // MOST IRREGULAR",
        }
    }

    pub fn starter_upgrade(self) -> Upgrade {
        match self {
            Crew::Lister => Upgrade::Overcharge,
            Crew::Rimmer => Upgrade::AblativeMesh,
            Crew::Cat => Upgrade::ServoBoost,
            Crew::Kryten => Upgrade::Nanorepair,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MissionKind {
    #[allow(dead_code)]
    Survive,
    Defend,
    Repair,
    Rescue,
    Escort,
    Salvage,
    Stealth,
    Hack,
    Escape,
    Boss,
}

impl MissionKind {
    pub fn title(self) -> &'static str {
        match self {
            MissionKind::Survive => "SURVIVE",
            MissionKind::Defend => "DEFEND",
            MissionKind::Repair => "REPAIR",
            MissionKind::Rescue => "RESCUE",
            MissionKind::Escort => "ESCORT",
            MissionKind::Salvage => "SALVAGE",
            MissionKind::Stealth => "STEALTH",
            MissionKind::Hack => "HACK",
            MissionKind::Escape => "ESCAPE",
            MissionKind::Boss => "EXTERMINATE",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CampaignArena {
    CargoBay,
    DriveRoom,
    ObservationDeck,
    EngineRoom,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Branch {
    DriveRoom,
    ObservationDeck,
}

impl Branch {
    pub fn label(self) -> &'static str {
        match self {
            Branch::DriveRoom => "DRIVE ROOM",
            Branch::ObservationDeck => "OBSERVATION DECK",
        }
    }

    pub fn encode(self) -> u8 {
        match self {
            Branch::DriveRoom => 1,
            Branch::ObservationDeck => 2,
        }
    }

    pub fn decode(v: u8) -> Option<Self> {
        match v {
            1 => Some(Branch::DriveRoom),
            2 => Some(Branch::ObservationDeck),
            _ => None,
        }
    }
}

#[derive(Clone, Copy)]
pub struct CampaignNode {
    pub arena: CampaignArena,
    pub mission: MissionKind,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub wave: u32,
}

impl CampaignNode {
    pub fn for_step(step: u8, branch: Option<Branch>) -> Self {
        match step {
            0 => Self {
                arena: CampaignArena::CargoBay,
                mission: MissionKind::Rescue,
                title: "CARGO BAY 3",
                subtitle: "RESCUE THE TRAPPED CANARY",
                wave: 1,
            },
            1 => match branch.unwrap_or(Branch::DriveRoom) {
                Branch::DriveRoom => Self {
                    arena: CampaignArena::DriveRoom,
                    mission: MissionKind::Defend,
                    title: "DRIVE ROOM",
                    subtitle: "DEFEND THE NAVIGATION CONSOLE",
                    wave: 2,
                },
                Branch::ObservationDeck => Self {
                    arena: CampaignArena::ObservationDeck,
                    mission: MissionKind::Repair,
                    title: "OBSERVATION DECK",
                    subtitle: "REPAIR THE SHIP'S SYSTEMS",
                    wave: 2,
                },
            },
            2 => Self {
                arena: CampaignArena::CargoBay,
                mission: MissionKind::Escort,
                title: "CARGO BAY 3",
                subtitle: "ESCORT THE DRONE // SALVAGE THE CARGO",
                wave: 2,
            },
            3 => Self {
                arena: CampaignArena::EngineRoom,
                mission: MissionKind::Hack,
                title: "ENGINE ROOM",
                subtitle: "HACK THE REACTOR // ESCAPE THE MELTDOWN",
                wave: 3,
            },
            _ => Self {
                arena: CampaignArena::EngineRoom,
                mission: MissionKind::Boss,
                title: "ENGINE ROOM",
                subtitle: "EXTERMINATE THE SUPREME DALEK",
                wave: 5,
            },
        }
    }
}

#[derive(Clone)]
pub struct Campaign {
    pub crew: Crew,
    pub seed: u64,
    pub step: u8,
    pub total: u8,
    pub branch: Option<Branch>,
    pub score: u32,
    pub kills: u32,
    pub health: f32,
    pub max_health: f32,
    pub run_time: f32,
    pub picks: [u8; 13],
    pub tribbles_petted: u32,
    pub tribbles_popped: u32,
    pub tribbles_absorbed: u32,
    pub hostile: [bool; 3],
    pub favor: [f32; 3],
    pub route: Vec<Branch>,
}

impl Campaign {
    pub fn new(seed: u64) -> Self {
        let crew = Crew::Lister;
        let max_health = 100.0 + crew.max_hull_bonus();
        Self {
            crew,
            seed,
            step: 0,
            total: 5,
            branch: None,
            score: 0,
            kills: 0,
            health: max_health,
            max_health,
            run_time: 0.0,
            picks: [0; 13],
            tribbles_petted: 0,
            tribbles_popped: 0,
            tribbles_absorbed: 0,
            hostile: [false; 3],
            favor: [0.0; 3],
            route: Vec::new(),
        }
    }

    pub fn node(&self) -> CampaignNode {
        CampaignNode::for_step(self.step, self.branch)
    }

    pub fn next_is_branch(&self) -> bool {
        self.step == 1 && self.branch.is_none()
    }

    pub fn choose_branch(&mut self, branch: Branch) {
        self.branch = Some(branch);
        if !self.route.contains(&branch) {
            self.route.push(branch);
        }
    }

    pub fn advance(&mut self) {
        self.step = (self.step + 1).min(self.total);
    }

    pub fn save(&self) {
        let Some(dir) = config_dir() else {
            return;
        };
        let _ = fs::create_dir_all(&dir);
        let picks: Vec<String> = self.picks.iter().map(|v| v.to_string()).collect();
        let route: Vec<String> = self.route.iter().map(|b| b.encode().to_string()).collect();
        let text = format!(
            "version=1\ncrew={}\nseed={}\nstep={}\ntotal={}\nbranch={}\nscore={}\nkills={}\nhealth={}\nmax_health={}\nrun_time={}\npicks={}\ntribbles={},{},{}\nhostile={},{},{}\nfavor={:.1},{:.1},{:.1}\nroute={}\n",
            self.crew.index(),
            self.seed,
            self.step,
            self.total,
            self.branch.map_or(0, Branch::encode),
            self.score,
            self.kills,
            self.health,
            self.max_health,
            self.run_time,
            picks.join(","),
            self.tribbles_petted,
            self.tribbles_popped,
            self.tribbles_absorbed,
            self.hostile[0] as u8,
            self.hostile[1] as u8,
            self.hostile[2] as u8,
            self.favor[0],
            self.favor[1],
            self.favor[2],
            route.join(","),
        );
        let _ = fs::write(dir.join("campaign.cfg"), text);
    }

    pub fn load() -> Option<Self> {
        let dir = config_dir()?;
        let text = fs::read_to_string(dir.join("campaign.cfg")).ok()?;
        let mut c = Campaign::new(0);
        let mut seen_version = false;
        let mut picks = [0u8; 13];
        let mut route = Vec::new();
        for line in text.lines() {
            let mut parts = line.splitn(2, '=');
            let key = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            match key {
                "version" => seen_version = val == "1",
                "crew" => c.crew = Crew::from_index(val.parse().unwrap_or(0)),
                "seed" => c.seed = val.parse().unwrap_or(0),
                "step" => c.step = val.parse::<u8>().unwrap_or(0).min(4),
                "total" => c.total = val.parse::<u8>().unwrap_or(5).max(1),
                "branch" => c.branch = Branch::decode(val.parse().unwrap_or(0)),
                "score" => c.score = val.parse().unwrap_or(0),
                "kills" => c.kills = val.parse().unwrap_or(0),
                "health" => c.health = val.parse::<f32>().unwrap_or(100.0),
                "max_health" => c.max_health = val.parse::<f32>().unwrap_or(100.0),
                "run_time" => c.run_time = val.parse().unwrap_or(0.0),
                "picks" => {
                    for (i, v) in val.split(',').take(13).enumerate() {
                        picks[i] = v.parse().unwrap_or(0);
                    }
                }
                "tribbles" => {
                    let nums: Vec<u32> = val.split(',').map(|v| v.parse().unwrap_or(0)).collect();
                    c.tribbles_petted = *nums.first().unwrap_or(&0);
                    c.tribbles_popped = *nums.get(1).unwrap_or(&0);
                    c.tribbles_absorbed = *nums.get(2).unwrap_or(&0);
                }
                "hostile" => {
                    let nums: Vec<u8> = val.split(',').map(|v| v.parse().unwrap_or(0)).collect();
                    for (i, v) in nums.iter().take(3).enumerate() {
                        c.hostile[i] = *v != 0;
                    }
                }
                "favor" => {
                    let nums: Vec<f32> = val.split(',').map(|v| v.parse().unwrap_or(0.0)).collect();
                    for (i, v) in nums.iter().take(3).enumerate() {
                        c.favor[i] = v.clamp(0.0, 10.0);
                    }
                }
                "route" => {
                    for v in val.split(',').filter_map(|v| v.parse::<u8>().ok()) {
                        if let Some(b) = Branch::decode(v) {
                            if !route.contains(&b) {
                                route.push(b);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        if !seen_version {
            return None;
        }
        c.picks = picks;
        c.route = route;
        c.max_health = c.max_health.max(100.0);
        c.health = c.health.clamp(1.0, c.max_health);
        Some(c)
    }

    pub fn exists() -> bool {
        config_dir()
            .map(|d| d.join("campaign.cfg").exists())
            .unwrap_or(false)
    }

    pub fn delete() {
        if let Some(dir) = config_dir() {
            let _ = fs::remove_file(dir.join("campaign.cfg"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_route_advances_through_five_nodes() {
        let mut c = Campaign::new(42);
        assert_eq!(c.step, 0);
        assert_eq!(c.node().mission, MissionKind::Rescue);
        assert_eq!(c.node().title, "CARGO BAY 3");
        assert_eq!(c.node().subtitle, "RESCUE THE TRAPPED CANARY");
        assert_eq!(c.node().mission.title(), "RESCUE");
        c.advance();
        assert_eq!(c.step, 1);
        assert!(c.next_is_branch());
        c.choose_branch(Branch::ObservationDeck);
        assert_eq!(c.node().mission, MissionKind::Repair);
        c.advance();
        assert_eq!(c.step, 2);
        assert_eq!(c.node().mission, MissionKind::Escort);
        c.advance();
        assert_eq!(c.step, 3);
        assert_eq!(c.node().arena, CampaignArena::EngineRoom);
        assert_eq!(c.node().mission, MissionKind::Hack);
        c.advance();
        assert_eq!(c.step, 4);
        assert_eq!(c.node().mission, MissionKind::Boss);
        assert_eq!(c.node().arena, CampaignArena::EngineRoom);
        assert_eq!(c.total, 5);
    }

    #[test]
    fn every_crew_member_has_a_low_hull_bark() {
        for crew in Crew::ALL {
            assert!(!crew.low_health_bark().is_empty());
            assert!(crew.low_health_bark().len() < 64);
        }
    }

    #[test]
    fn escape_and_salvage_have_their_own_titles() {
        assert_eq!(MissionKind::Escape.title(), "ESCAPE");
        assert_eq!(MissionKind::Salvage.title(), "SALVAGE");
        assert_eq!(MissionKind::Stealth.title(), "STEALTH");
    }

    #[test]
    fn crew_bonus_sets_the_starting_hull() {
        let c = Campaign::new(7);
        assert_eq!(c.crew, Crew::Lister);
        assert_eq!(c.max_health, 110.0);
        assert_eq!(c.health, 110.0);
    }
}

#[cfg(test)]
mod crew_tests {
    use super::*;

    #[test]
    fn rimmer_uses_resistance_and_the_decoy() {
        let crew = Crew::Rimmer;
        assert_eq!(crew.max_hull_bonus(), 0.0);
        assert!((crew.resist_bonus() - 0.15).abs() < 1e-6);
        assert_eq!(crew.ability_name(), "HOLOGRAM DECOY");
        assert_eq!(Crew::from_index(1), Crew::Rimmer);
        assert_eq!(Crew::from_index(2), Crew::Cat);
        assert_eq!(Crew::from_index(3), Crew::Kryten);
        assert_eq!(Crew::Kryten.max_hull_bonus(), 20.0);
        assert!((Crew::Cat.speed_bonus() - 0.12).abs() < 1e-6);
    }
}
