use macroquad::prelude::Color;

use crate::gfx::pal;

/// A single field upgrade offered between waves. Upgrades stack, so the same
/// card can appear more than once over a run.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Upgrade {
    Overcharge,
    RapidCycle,
    Piercing,
    FragRounds,
    ServoBoost,
    ArmorPlating,
    AblativeMesh,
    Targeting,
    Nanorepair,
}

impl Upgrade {
    pub const ALL: [Upgrade; 9] = [
        Upgrade::Overcharge,
        Upgrade::RapidCycle,
        Upgrade::Piercing,
        Upgrade::FragRounds,
        Upgrade::ServoBoost,
        Upgrade::ArmorPlating,
        Upgrade::AblativeMesh,
        Upgrade::Targeting,
        Upgrade::Nanorepair,
    ];

    pub fn index(self) -> usize {
        match self {
            Upgrade::Overcharge => 0,
            Upgrade::RapidCycle => 1,
            Upgrade::Piercing => 2,
            Upgrade::FragRounds => 3,
            Upgrade::ServoBoost => 4,
            Upgrade::ArmorPlating => 5,
            Upgrade::AblativeMesh => 6,
            Upgrade::Targeting => 7,
            Upgrade::Nanorepair => 8,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Overcharge => "OVERCHARGE",
            Upgrade::RapidCycle => "RAPID CYCLE",
            Upgrade::Piercing => "PIERCING BEAM",
            Upgrade::FragRounds => "FRAG ROUNDS",
            Upgrade::ServoBoost => "SERVO BOOST",
            Upgrade::ArmorPlating => "ARMOR PLATING",
            Upgrade::AblativeMesh => "ABLATIVE MESH",
            Upgrade::Targeting => "TARGETING ARRAY",
            Upgrade::Nanorepair => "NANOREPAIR",
        }
    }

    pub fn desc(self) -> &'static str {
        match self {
            Upgrade::Overcharge => "+25% phaser damage.",
            Upgrade::RapidCycle => "+18% rate of fire.",
            Upgrade::Piercing => "Beam punches through one more Dalek.",
            Upgrade::FragRounds => "Shots detonate on impact for splash damage.",
            Upgrade::ServoBoost => "+12% movement speed.",
            Upgrade::ArmorPlating => "+25 maximum hull and a full patch.",
            Upgrade::AblativeMesh => "-15% incoming damage.",
            Upgrade::Targeting => "+10% critical hit chance (2.2x damage).",
            Upgrade::Nanorepair => "Repair 4 hull for every Dalek destroyed.",
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Upgrade::Overcharge
            | Upgrade::RapidCycle
            | Upgrade::Piercing
            | Upgrade::FragRounds
            | Upgrade::Targeting => "OFFENSE",
            Upgrade::ArmorPlating | Upgrade::AblativeMesh | Upgrade::Nanorepair => "DEFENSE",
            Upgrade::ServoBoost => "UTILITY",
        }
    }

    pub fn accent(self) -> Color {
        match self {
            Upgrade::Overcharge | Upgrade::RapidCycle | Upgrade::Piercing | Upgrade::FragRounds => {
                pal::AMBER
            }
            Upgrade::Targeting => Color::new(0.86, 0.55, 1.0, 1.0),
            Upgrade::ServoBoost => pal::CYAN,
            Upgrade::ArmorPlating | Upgrade::AblativeMesh | Upgrade::Nanorepair => pal::GREEN,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_upgrade_has_a_stable_index_and_presentation() {
        for (i, up) in Upgrade::ALL.iter().copied().enumerate() {
            assert_eq!(up.index(), i);
            assert!(!up.name().is_empty());
            assert!(!up.desc().is_empty());
            assert!(!up.tag().is_empty());
            assert_eq!(up.accent().a, 1.0);
        }
    }

    #[test]
    fn upgrade_indices_are_unique() {
        let mut seen = [false; Upgrade::ALL.len()];
        for up in Upgrade::ALL {
            let i = up.index();
            assert!(!seen[i]);
            seen[i] = true;
        }
        assert!(seen.iter().all(|v| *v));
    }
}
