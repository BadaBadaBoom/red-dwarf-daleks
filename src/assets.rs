use macroquad::prelude::Mesh;

use crate::dalek;
use crate::humanoid;
use crate::models::{self, EnemyKind};
use crate::romulan;
use crate::textures::Textures;

pub struct Assets {
    pub tex: Textures,
    pub enemies: [Mesh; 12],
    pub enemy_lod: [Mesh; 12],
    pub daleks_hd: [dalek::Model; 8],
    pub rd_enemies_hd: [Mesh; 6],
    pub rd_enemies_lod: [Mesh; 6],
    pub rd_guards_hd: [crate::rdguard::Model; 2],
    pub rd_guards_lod: [crate::rdguard::Model; 2],
    pub klingon_hd: humanoid::Model,
    pub klingon_lod: humanoid::Model,
    pub gorn_hd: humanoid::Model,
    pub gorn_lod: humanoid::Model,
    pub romulan_hd: [romulan::Model; 2],
    pub romulan_lod: [romulan::Model; 2],
    pub phaser: Mesh,
    pub bazookoid: Mesh,
    pub medkit: Mesh,
    pub fuse: Mesh,
    pub rimmer_decoy: Mesh,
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
            daleks_hd: [
                dalek::load_model(
                    include_str!("../assets/dalek_drone_hd.obj"),
                    dalek::SPECS[0],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_silver_hd.obj"),
                    dalek::SPECS[1],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_special_hd.obj"),
                    dalek::SPECS[2],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_supreme_hd.obj"),
                    dalek::SPECS[3],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_recon_hd.obj"),
                    dalek::SPECS[4],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_heavy_hd.obj"),
                    dalek::SPECS[5],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_sentinel_hd.obj"),
                    dalek::SPECS[6],
                ),
                dalek::load_model(
                    include_str!("../assets/dalek_marksman_hd.obj"),
                    dalek::SPECS[7],
                ),
            ],
            rd_enemies_hd: [
                crate::obj::load_obj(include_str!("../assets/rd_polymorph_hd.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_simulant_hd.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_gelf_hd.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_wax_droid_hd.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_skutter_hd.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_inquisitor_hd.obj")),
            ],
            rd_enemies_lod: [
                crate::obj::load_obj(include_str!("../assets/rd_polymorph_lod.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_simulant_lod.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_gelf_lod.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_wax_droid_lod.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_skutter_lod.obj")),
                crate::obj::load_obj(include_str!("../assets/rd_inquisitor_lod.obj")),
            ],
            rd_guards_hd: [
                crate::rdguard::load_model(include_str!("../assets/rd_simulant_hd.obj")),
                crate::rdguard::load_model(include_str!("../assets/rd_inquisitor_hd.obj")),
            ],
            rd_guards_lod: [
                crate::rdguard::load_model(include_str!("../assets/rd_simulant_lod.obj")),
                crate::rdguard::load_model(include_str!("../assets/rd_inquisitor_lod.obj")),
            ],
            gorn_hd: humanoid::load_model(include_str!("../assets/gorn_hd.obj"), humanoid::GORN),
            gorn_lod: humanoid::load_model(include_str!("../assets/gorn_lod.obj"), humanoid::GORN),
            klingon_hd: humanoid::load_model(
                include_str!("../assets/klingon_hd.obj"),
                humanoid::KLINGON,
            ),
            klingon_lod: humanoid::load_model(
                include_str!("../assets/klingon_lod.obj"),
                humanoid::KLINGON,
            ),
            romulan_hd: [
                romulan::load_model(include_str!("../assets/romulan_scout_hd.obj")),
                romulan::load_model(include_str!("../assets/romulan_commander_hd.obj")),
            ],
            romulan_lod: [
                romulan::load_model(include_str!("../assets/romulan_scout_lod.obj")),
                romulan::load_model(include_str!("../assets/romulan_commander_lod.obj")),
            ],
            phaser: crate::obj::load_obj(include_str!("../assets/phaser_hd.obj")),
            bazookoid: crate::obj::load_obj(include_str!("../assets/bazookoid_hd.obj")),
            medkit: crate::obj::load_obj(include_str!("../assets/medkit_hd.obj")),
            fuse: models::build_fuse(),
            rimmer_decoy: crate::obj::load_obj(include_str!("../assets/rimmer_decoy_hd.obj")),
            kryten_drone: crate::obj::load_obj(include_str!("../assets/kryten_drone_hd.obj")),
            escort_drone: crate::obj::load_obj(include_str!("../assets/escort_drone_hd.obj")),
            canary: crate::obj::load_obj(include_str!("../assets/canary_hd.obj")),
            salvage: crate::obj::load_obj(include_str!("../assets/salvage_crate_hd.obj")),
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
