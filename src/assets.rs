use macroquad::prelude::Mesh;

use crate::models::{self, EnemyKind};
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub enemies: [Mesh; 9],
    pub enemy_lod: [Mesh; 9],
    pub phaser: Mesh,
    pub medkit: Mesh,
    pub rimmer_decoy: Mesh,
}

impl Assets {
    pub fn new() -> Self {
        let tex = Textures::new();
        let enemies = std::array::from_fn(|i| models::build_enemy(EnemyKind::ALL[i]));
        let enemy_lod = std::array::from_fn(|i| models::build_enemy_lod(EnemyKind::ALL[i]));
        Self {
            tex,
            enemies,
            enemy_lod,
            phaser: models::build_phaser(),
            medkit: models::build_medkit(),
            rimmer_decoy: models::build_rimmer_decoy(),
        }
    }
}
