use macroquad::prelude::Mesh;

use crate::models::{self, DalekKind};
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub dalek: [Mesh; 6],
    pub phaser: Mesh,
    pub medkit: Mesh,
}

impl Assets {
    pub fn new() -> Self {
        let tex = Textures::new();
        let dalek = std::array::from_fn(|i| models::build_dalek(DalekKind::ALL[i]));
        Self {
            tex,
            dalek,
            phaser: models::build_phaser(),
            medkit: models::build_medkit(),
        }
    }
}
