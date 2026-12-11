use macroquad::prelude::Mesh;

use crate::models::{self, EnemyKind};
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub enemies: [Mesh; 12],
    pub enemy_lod: [Mesh; 12],
    pub phaser: Mesh,
    pub medkit: Mesh,
    pub rimmer_decoy: Mesh,
    // Consumed by the main checkout's faction stats, ability and mission code.
    #[allow(dead_code)]
    pub romulan_scout: Mesh,
    #[allow(dead_code)]
    pub romulan_commander: Mesh,
    #[allow(dead_code)]
    pub gorn_warrior: Mesh,
    #[allow(dead_code)]
    pub kryten_drone: Mesh,
    #[allow(dead_code)]
    pub escort_drone: Mesh,
    pub canary: Mesh,
    pub salvage: Mesh,
    pub crates_hd: [Mesh; 3],
    pub crates_lod: [Mesh; 3],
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
            phaser: crate::obj::load_obj(include_str!("../assets/phaser_hd.obj")),
            medkit: models::build_medkit(),
            rimmer_decoy: models::build_rimmer_decoy(),
            romulan_scout: models::build_romulan_scout(),
            romulan_commander: models::build_romulan_commander(),
            gorn_warrior: models::build_gorn_warrior(),
            kryten_drone: models::build_kryten_drone(),
            escort_drone: models::build_escort_drone(),
            canary: models::build_canary(),
            salvage: models::build_salvage_crate(),
            crates_hd: [
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_a_hd.obj"
                ))),
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_b_hd.obj"
                ))),
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_c_hd.obj"
                ))),
            ],
            crates_lod: [
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_a_lod.obj"
                ))),
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_b_lod.obj"
                ))),
                crate::gfx::bake_model(&crate::obj::load_obj(include_str!(
                    "../assets/crate_c_lod.obj"
                ))),
            ],
        }
    }
}
