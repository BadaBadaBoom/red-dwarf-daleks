use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Difficulty {
    Cadet,
    Standard,
    Exterminate,
}

impl Difficulty {
    pub const ALL: [Difficulty; 3] = [
        Difficulty::Cadet,
        Difficulty::Standard,
        Difficulty::Exterminate,
    ];

    pub fn index(self) -> usize {
        match self {
            Difficulty::Cadet => 0,
            Difficulty::Standard => 1,
            Difficulty::Exterminate => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(2)]
    }

    pub fn description(self) -> &'static str {
        match self {
            Difficulty::Cadet => {
                "Reduced Dalek armour and fire rate. Recommended for a first tour."
            }
            Difficulty::Standard => "The intended Red Dwarf experience. Hold the line.",
            Difficulty::Exterminate => "Heavy armour. Fast triggers. The Daleks show no mercy.",
        }
    }

    pub fn hp_mul(self) -> f32 {
        match self {
            Difficulty::Cadet => 0.72,
            Difficulty::Standard => 1.0,
            Difficulty::Exterminate => 1.35,
        }
    }

    pub fn damage_mul(self) -> f32 {
        match self {
            Difficulty::Cadet => 0.65,
            Difficulty::Standard => 1.0,
            Difficulty::Exterminate => 1.45,
        }
    }

    pub fn fire_mul(self) -> f32 {
        match self {
            Difficulty::Cadet => 1.35,
            Difficulty::Standard => 1.0,
            Difficulty::Exterminate => 0.72,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FactionPresence {
    Off,
    Cameo,
    Full,
}

impl FactionPresence {
    pub const ALL: [FactionPresence; 3] = [
        FactionPresence::Off,
        FactionPresence::Cameo,
        FactionPresence::Full,
    ];

    pub fn index(self) -> usize {
        match self {
            FactionPresence::Off => 0,
            FactionPresence::Cameo => 1,
            FactionPresence::Full => 2,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(2)]
    }

    pub fn name(self) -> &'static str {
        match self {
            FactionPresence::Off => "OFF",
            FactionPresence::Cameo => "CAMEO",
            FactionPresence::Full => "FULL COLD WAR",
        }
    }

    pub fn allows_trek(self) -> bool {
        !matches!(self, FactionPresence::Off)
    }

    pub fn full(self) -> bool {
        matches!(self, FactionPresence::Full)
    }
}

#[derive(Clone)]
pub struct Settings {
    pub sensitivity: f32,
    pub music: f32,
    pub sfx: f32,
    pub difficulty: Difficulty,
    pub fullscreen: bool,
    pub show_fps: bool,
    pub render_scale: f32,
    pub faction_presence: FactionPresence,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            sensitivity: 1.0,
            music: 0.55,
            sfx: 0.8,
            difficulty: Difficulty::Standard,
            fullscreen: true,
            show_fps: false,
            render_scale: 1.0,
            faction_presence: FactionPresence::Cameo,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut s = Settings::default();
        let Some(path) = settings_path() else {
            return s;
        };
        let Ok(text) = fs::read_to_string(path) else {
            return s;
        };
        for line in text.lines() {
            let mut parts = line.splitn(2, '=');
            let key = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            match key {
                "sensitivity" => {
                    if let Ok(v) = val.parse::<f32>() {
                        s.sensitivity = v.clamp(0.2, 3.0);
                    }
                }
                "music" => {
                    if let Ok(v) = val.parse::<f32>() {
                        s.music = v.clamp(0.0, 1.0);
                    }
                }
                "sfx" => {
                    if let Ok(v) = val.parse::<f32>() {
                        s.sfx = v.clamp(0.0, 1.0);
                    }
                }
                "difficulty" => {
                    if let Ok(v) = val.parse::<usize>() {
                        s.difficulty = Difficulty::from_index(v);
                    }
                }
                "fullscreen" => {
                    s.fullscreen = val == "1" || val.eq_ignore_ascii_case("true");
                }
                "show_fps" => {
                    s.show_fps = val == "1" || val.eq_ignore_ascii_case("true");
                }
                "render_scale" => {
                    if let Ok(v) = val.parse::<f32>() {
                        s.render_scale = v.clamp(0.5, 1.0);
                    }
                }
                "faction_presence" => {
                    if let Ok(v) = val.parse::<usize>() {
                        s.faction_presence = FactionPresence::from_index(v);
                    }
                }
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let Some(path) = settings_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let text = format!(
            "sensitivity={}\nmusic={}\nsfx={}\ndifficulty={}\nfullscreen={}\nshow_fps={}\nrender_scale={}\nfaction_presence={}\n",
            self.sensitivity,
            self.music,
            self.sfx,
            self.difficulty.index(),
            self.fullscreen as u8,
            self.show_fps as u8,
            self.render_scale,
            self.faction_presence.index()
        );
        let _ = fs::write(path, text);
    }
}

pub(crate) fn config_dir() -> Option<PathBuf> {
    if cfg!(target_os = "windows") {
        if let Ok(appdata) = std::env::var("APPDATA") {
            if !appdata.is_empty() {
                return Some(PathBuf::from(appdata).join("red-dwarf-daleks"));
            }
        }
    }
    if cfg!(target_os = "macos") {
        if let Ok(home) = std::env::var("HOME") {
            return Some(
                PathBuf::from(home)
                    .join("Library")
                    .join("Application Support")
                    .join("red-dwarf-daleks"),
            );
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.is_empty() {
            return Some(PathBuf::from(xdg).join("red-dwarf-daleks"));
        }
    }
    std::env::var("HOME")
        .ok()
        .map(|h| PathBuf::from(h).join(".config").join("red-dwarf-daleks"))
}

fn settings_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("settings.cfg"))
}

fn scores_path() -> Option<PathBuf> {
    config_dir().map(|d| d.join("scores.csv"))
}

#[derive(Clone, Copy, Default)]
pub struct RunStats {
    pub score: u32,
    pub wave: u32,
    pub kills: u32,
    pub shots: u32,
    pub hits: u32,
    pub seconds: f32,
}

impl RunStats {
    pub fn accuracy(&self) -> f32 {
        if self.shots == 0 {
            0.0
        } else {
            self.hits as f32 / self.shots as f32
        }
    }
}

#[derive(Clone, Copy)]
pub struct ScoreEntry {
    pub score: u32,
    pub wave: u32,
    pub kills: u32,
    pub accuracy: f32,
    pub stamp: u64,
}

pub struct Scores {
    pub entries: Vec<ScoreEntry>,
}

impl Scores {
    pub fn load() -> Self {
        let mut entries = Vec::new();
        if let Some(path) = scores_path() {
            if let Ok(text) = fs::read_to_string(path) {
                for line in text.lines() {
                    let f: Vec<&str> = line.split(',').collect();
                    if f.len() >= 5 {
                        let Ok(score) = f[0].parse::<u32>() else {
                            continue;
                        };
                        let Ok(wave) = f[1].parse::<u32>() else {
                            continue;
                        };
                        let Ok(kills) = f[2].parse::<u32>() else {
                            continue;
                        };
                        let Ok(accuracy) = f[3].parse::<f32>() else {
                            continue;
                        };
                        let Ok(stamp) = f[4].parse::<u64>() else {
                            continue;
                        };
                        entries.push(ScoreEntry {
                            score,
                            wave,
                            kills,
                            accuracy,
                            stamp,
                        });
                    }
                }
            }
        }
        entries.sort_by(|a, b| b.score.cmp(&a.score));
        entries.truncate(8);
        Self { entries }
    }

    pub fn record(&mut self, stats: RunStats) -> Option<usize> {
        if stats.score == 0 {
            return None;
        }
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let entry = ScoreEntry {
            score: stats.score,
            wave: stats.wave,
            kills: stats.kills,
            accuracy: stats.accuracy(),
            stamp,
        };
        self.entries.push(entry);
        self.entries.sort_by(|a, b| b.score.cmp(&a.score));
        self.entries.truncate(8);
        self.save();
        self.entries
            .iter()
            .position(|e| e.stamp == stamp && e.score == stats.score)
    }

    pub fn save(&self) {
        let Some(path) = scores_path() else {
            return;
        };
        if let Some(dir) = path.parent() {
            let _ = fs::create_dir_all(dir);
        }
        let text: String = self
            .entries
            .iter()
            .map(|e| {
                format!(
                    "{},{},{},{:.3},{}\n",
                    e.score, e.wave, e.kills, e.accuracy, e.stamp
                )
            })
            .collect();
        let _ = fs::write(path, text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn faction_presence_controls_trek_spawns() {
        assert!(!FactionPresence::Off.allows_trek());
        assert!(FactionPresence::Cameo.allows_trek());
        assert!(FactionPresence::Full.allows_trek());
        assert!(FactionPresence::Full.full());
        assert_eq!(FactionPresence::from_index(2), FactionPresence::Full);
    }
}
