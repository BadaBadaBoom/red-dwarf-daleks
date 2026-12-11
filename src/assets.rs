use macroquad::prelude::Mesh;

use crate::models::{self, EnemyKind};
use crate::romulan;
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub enemies: [Mesh; 12],
    pub enemy_lod: [Mesh; 12],
    pub romulan_hd: [romulan::Model; 2],
    pub romulan_lod: [romulan::Model; 2],
    pub phaser: Mesh,
    pub medkit: Mesh,
    pub rimmer_decoy: Mesh,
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
        // The Romulan entries in the flat arrays are only fallbacks; the draw
        // path uses the rigged part models below.
        Self {
            tex,
            enemies,
            enemy_lod,
            romulan_hd: [
                romulan::load_model(include_str!("../assets/romulan_scout_hd.obj")),
                romulan::load_model(include_str!("../assets/romulan_commander_hd.obj")),
            ],
            romulan_lod: [
                romulan::load_model(include_str!("../assets/romulan_scout_lod.obj")),
                romulan::load_model(include_str!("../assets/romulan_commander_lod.obj")),
            ],
            phaser: crate::obj::load_obj(include_str!("../assets/phaser_hd.obj")),
            medkit: models::build_medkit(),
            rimmer_decoy: models::build_rimmer_decoy(),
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
