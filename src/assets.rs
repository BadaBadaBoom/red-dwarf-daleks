use macroquad::prelude::Mesh;

use crate::models::{self, DalekKind};
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub dalek: [Mesh; 8],
    pub dalek_lod: [Mesh; 8],
    pub phaser: Mesh,
    pub medkit: Mesh,
}

impl Assets {
    pub fn new() -> Self {
        let tex = Textures::new();
        let dalek = std::array::from_fn(|i| models::build_dalek(DalekKind::ALL[i]));
        let dalek_lod = std::array::from_fn(|i| models::build_dalek_lod(DalekKind::ALL[i]));
        Self {
            tex,
            dalek,
            dalek_lod,
            phaser: models::build_phaser(),
            medkit: models::build_medkit(),
        }
    }
}
