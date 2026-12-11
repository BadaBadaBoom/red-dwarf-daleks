//! Minimal OBJ importer for the high-detail first-person weapon.
//!
//! The game normally builds every mesh in code. This module exists for the
//! optional Blender-authored phaser: the OBJ is embedded with `include_str!`,
//! so the shipped binary still has no runtime asset dependency. Materials are
//! mapped by name onto the game's palette; vertices use the game's per-vertex
//! color and normal convention, including the `normal.w` emissive flag.

use std::collections::HashMap;

use macroquad::models::{Mesh, Vertex};
use macroquad::prelude::*;

type VertexKey = (usize, usize, [u32; 3], [u8; 4], bool);

#[derive(Clone, Copy)]
struct Corner {
    v: usize,
    vn: Option<usize>,
}

fn material_style(name: &str) -> (Color, bool) {
    let n = name.split('.').next().unwrap_or(name).to_ascii_lowercase();
    match n.as_str() {
        "body" => (
            Color::new(72.0 / 255.0, 78.0 / 255.0, 84.0 / 255.0, 1.0),
            false,
        ),
        "body_dark" => (
            Color::new(40.0 / 255.0, 44.0 / 255.0, 49.0 / 255.0, 1.0),
            false,
        ),
        "silver" => (
            Color::new(158.0 / 255.0, 166.0 / 255.0, 172.0 / 255.0, 1.0),
            false,
        ),
        "grip" => (
            Color::new(27.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0, 1.0),
            false,
        ),
        "tip" => (Color::new(1.0, 0.22, 0.06, 1.0), true),
        "amber" => (Color::new(1.0, 0.62, 0.1, 1.0), true),
        "energy" => (Color::new(0.25, 0.85, 1.0, 1.0), true),
        "fur" => (Color::new(0.88, 0.82, 0.74, 1.0), false),
        "fur_light" => (Color::new(0.95, 0.9, 0.82, 1.0), false),
        "fur_dark" => (Color::new(0.55, 0.44, 0.33, 1.0), false),
        "eye" => (Color::new(0.035, 0.025, 0.02, 1.0), false),
        "glint" => (Color::new(0.92, 0.9, 0.82, 1.0), false),
        "nose" => (Color::new(0.35, 0.2, 0.16, 1.0), false),
        "crate_body" => (Color::new(0.22, 0.24, 0.27, 1.0), false),
        "crate_dark" => (Color::new(0.08, 0.09, 0.1, 1.0), false),
        "crate_metal" => (Color::new(0.55, 0.58, 0.62, 1.0), false),
        "crate_glow_blue" => (Color::new(0.2, 0.8, 1.0, 1.0), true),
        "crate_glow_amber" => (Color::new(1.0, 0.55, 0.1, 1.0), true),
        "crate_warning" => (Color::new(1.0, 0.15, 0.05, 1.0), true),
        "crate_rubber" => (Color::new(0.06, 0.06, 0.07, 1.0), false),
        "romulan_uniform" => (
            Color::new(48.0 / 255.0, 55.0 / 255.0, 38.0 / 255.0, 1.0),
            false,
        ),
        "romulan_uniform_light" => (
            Color::new(80.0 / 255.0, 88.0 / 255.0, 60.0 / 255.0, 1.0),
            false,
        ),
        "romulan_uniform_dark" => (
            Color::new(26.0 / 255.0, 30.0 / 255.0, 21.0 / 255.0, 1.0),
            false,
        ),
        "romulan_bronze" => (
            Color::new(154.0 / 255.0, 112.0 / 255.0, 54.0 / 255.0, 1.0),
            false,
        ),
        "romulan_bronze_dark" => (
            Color::new(98.0 / 255.0, 68.0 / 255.0, 31.0 / 255.0, 1.0),
            false,
        ),
        "romulan_leather" => (
            Color::new(44.0 / 255.0, 38.0 / 255.0, 28.0 / 255.0, 1.0),
            false,
        ),
        "romulan_skin" => (
            Color::new(148.0 / 255.0, 123.0 / 255.0, 98.0 / 255.0, 1.0),
            false,
        ),
        "romulan_skin_dark" => (
            Color::new(112.0 / 255.0, 90.0 / 255.0, 70.0 / 255.0, 1.0),
            false,
        ),
        "romulan_hair" => (
            Color::new(24.0 / 255.0, 18.0 / 255.0, 14.0 / 255.0, 1.0),
            false,
        ),
        "romulan_eye" => (
            Color::new(206.0 / 255.0, 176.0 / 255.0, 108.0 / 255.0, 1.0),
            false,
        ),
        "romulan_iris" => (
            Color::new(168.0 / 255.0, 124.0 / 255.0, 48.0 / 255.0, 1.0),
            false,
        ),
        "romulan_pupil" => (
            Color::new(10.0 / 255.0, 8.0 / 255.0, 6.0 / 255.0, 1.0),
            false,
        ),
        "romulan_lip" => (
            Color::new(132.0 / 255.0, 94.0 / 255.0, 78.0 / 255.0, 1.0),
            false,
        ),
        "romulan_cape" => (
            Color::new(48.0 / 255.0, 54.0 / 255.0, 38.0 / 255.0, 1.0),
            false,
        ),
        "romulan_cape_trim" => (
            Color::new(146.0 / 255.0, 104.0 / 255.0, 48.0 / 255.0, 1.0),
            false,
        ),
        "romulan_energy" => (Color::new(96.0 / 255.0, 1.0, 128.0 / 255.0, 1.0), true),
        "romulan_helmet" => (
            Color::new(62.0 / 255.0, 58.0 / 255.0, 42.0 / 255.0, 1.0),
            false,
        ),
        "romulan_helmet_light" => (
            Color::new(96.0 / 255.0, 86.0 / 255.0, 58.0 / 255.0, 1.0),
            false,
        ),
        "romulan_helmet_dark" => (
            Color::new(38.0 / 255.0, 35.0 / 255.0, 27.0 / 255.0, 1.0),
            false,
        ),
        "romulan_shadow" => (
            Color::new(38.0 / 255.0, 30.0 / 255.0, 27.0 / 255.0, 1.0),
            false,
        ),
        // Order matters for generated/duplicate names: dark trim must not
        // become bright silver, and grip detail must not become an emissive
        // amber indicator.
        _ if n.contains("dark") => (
            Color::new(40.0 / 255.0, 44.0 / 255.0, 49.0 / 255.0, 1.0),
            false,
        ),
        _ if n.contains("grip") || n.contains("rubber") || n.contains("leather") => (
            Color::new(27.0 / 255.0, 28.0 / 255.0, 30.0 / 255.0, 1.0),
            false,
        ),
        _ if n.contains("silver")
            || n.contains("steel")
            || n.contains("chrome")
            || n.contains("metal") =>
        {
            (
                Color::new(158.0 / 255.0, 166.0 / 255.0, 172.0 / 255.0, 1.0),
                false,
            )
        }
        _ if n.contains("fur") => (Color::new(0.88, 0.82, 0.74, 1.0), false),
        _ if n.contains("tip") || n.contains("muzzle") => (Color::new(1.0, 0.22, 0.06, 1.0), true),
        _ if n.contains("amber") || n.contains("light") => (Color::new(1.0, 0.62, 0.1, 1.0), true),
        _ if n.contains("energy") || n.contains("emitter") => {
            (Color::new(0.25, 0.85, 1.0, 1.0), true)
        }
        _ => (
            Color::new(72.0 / 255.0, 78.0 / 255.0, 84.0 / 255.0, 1.0),
            false,
        ),
    }
}

fn parse_corner(token: &str, positions: usize, normals: usize) -> Option<Corner> {
    let mut parts = token.split('/');
    let v_raw: i64 = parts.next()?.parse().ok()?;
    let _vt = parts.next();
    let vn_raw = parts.next().and_then(|s| s.parse::<i64>().ok());
    let v = if v_raw < 0 {
        (positions as i64 + v_raw) as usize
    } else {
        (v_raw - 1) as usize
    };
    if v >= positions {
        return None;
    }
    let vn = vn_raw.and_then(|raw| {
        let idx = if raw < 0 {
            (normals as i64 + raw) as usize
        } else {
            (raw - 1) as usize
        };
        (idx < normals).then_some(idx)
    });
    Some(Corner { v, vn })
}

pub struct ObjPart {
    pub name: String,
    pub mesh: Mesh,
}

fn load_obj_split(source: &str, split_objects: bool) -> Vec<ObjPart> {
    let mut positions: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut parts: Vec<ObjPart> = Vec::new();
    let mut name = String::new();
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    let mut seen: HashMap<VertexKey, u16> = HashMap::new();
    let (mut color, mut emissive) = material_style("body");
    let mut saw_object_line = false;

    for line in source.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut fields = line.split_whitespace();
        match fields.next() {
            Some("v") => {
                let x = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let y = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let z = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                positions.push(vec3(x, y, z));
            }
            Some("vn") => {
                let x = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let y = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                let z = fields.next().and_then(|s| s.parse().ok()).unwrap_or(0.0);
                normals.push(vec3(x, y, z));
            }
            Some("o") if split_objects => {
                saw_object_line = true;
                let next_name = fields.collect::<Vec<_>>().join(" ");
                if indices.is_empty() {
                    name = next_name;
                } else {
                    parts.push(ObjPart {
                        name: std::mem::replace(&mut name, next_name),
                        mesh: Mesh {
                            vertices: std::mem::take(&mut vertices),
                            indices: std::mem::take(&mut indices),
                            texture: None,
                        },
                    });
                }
                seen.clear();
            }
            Some("usemtl") => {
                let name = fields.collect::<Vec<_>>().join(" ");
                (color, emissive) = material_style(&name);
            }
            Some("f") => {
                let corners: Vec<Corner> = fields
                    .filter_map(|token| parse_corner(token, positions.len(), normals.len()))
                    .collect();
                if corners.len() < 3 {
                    continue;
                }
                for i in 1..corners.len() - 1 {
                    let tri = [corners[0], corners[i], corners[i + 1]];
                    let p = [
                        positions[tri[0].v],
                        positions[tri[1].v],
                        positions[tri[2].v],
                    ];
                    let cross = (p[1] - p[0]).cross(p[2] - p[0]);
                    if cross.length_squared() < 1e-12 {
                        continue;
                    }
                    let face_normal = cross.normalize();
                    let color_bytes = [
                        (color.r * 255.0) as u8,
                        (color.g * 255.0) as u8,
                        (color.b * 255.0) as u8,
                        255,
                    ];
                    for corner in tri {
                        let normal = corner
                            .vn
                            .and_then(|i| normals.get(i).copied())
                            .filter(|n| n.length_squared() > 1e-8)
                            .unwrap_or(face_normal);
                        let key = (
                            corner.v,
                            corner.vn.unwrap_or(usize::MAX),
                            normal.to_array().map(f32::to_bits),
                            color_bytes,
                            emissive,
                        );
                        let index = if let Some(index) = seen.get(&key) {
                            *index
                        } else {
                            let index = u16::try_from(vertices.len()).unwrap_or_else(|_| {
                                panic!(
                                    "phaser OBJ exceeds the u16 vertex limit ({} vertices)",
                                    vertices.len()
                                )
                            });
                            vertices.push(Vertex {
                                position: positions[corner.v],
                                uv: Vec2::ZERO,
                                color: color_bytes,
                                normal: vec4(
                                    normal.x,
                                    normal.y,
                                    normal.z,
                                    if emissive { 1.0 } else { 0.0 },
                                ),
                            });
                            seen.insert(key, index);
                            index
                        };
                        indices.push(index);
                    }
                }
            }
            _ => {}
        }
    }

    if !indices.is_empty() || !split_objects || (!saw_object_line && parts.is_empty()) {
        parts.push(ObjPart {
            name,
            mesh: Mesh {
                vertices,
                indices,
                texture: None,
            },
        });
    }

    parts
}

/// Parse an OBJ string into a macroquad mesh.
///
/// The OBJ should be triangulated or convex-faced; polygons are fan-triangulated.
/// Faces without normals use a computed face normal, so they read as flat
/// shaded. Material names select the game palette and the emissive flag.
pub fn load_obj(source: &str) -> Mesh {
    let parts = load_obj_split(source, false);
    let mut vertices: Vec<Vertex> = Vec::new();
    let mut indices: Vec<u16> = Vec::new();
    for part in parts {
        let base = vertices.len();
        vertices.extend(part.mesh.vertices);
        let total = vertices.len();
        indices.extend(part.mesh.indices.into_iter().map(|index| {
            let index = base + usize::from(index);
            u16::try_from(index).unwrap_or_else(|_| {
                panic!(
                    "phaser OBJ exceeds the u16 vertex limit ({} vertices)",
                    total
                )
            })
        }));
    }
    Mesh {
        vertices,
        indices,
        texture: None,
    }
}

/// Parse an OBJ string into one mesh per `o <name>` object.
/// Objects with no faces are skipped. If the file has no `o` lines,
/// returns a single part with an empty name.
pub fn load_obj_parts(source: &str) -> Vec<ObjPart> {
    load_obj_split(source, true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_triangles_materials_and_emissive_flags() {
        let obj = "\
v 0 0 0
v 1 0 0
v 0 1 0
usemtl body
f 1 2 3
usemtl energy
f 1 2 3
";
        let mesh = load_obj(obj);
        assert_eq!(mesh.vertices.len(), 6);
        assert_eq!(mesh.indices.len(), 6);
        assert_eq!(mesh.vertices.iter().filter(|v| v.normal.w > 0.5).count(), 3);
    }

    #[test]
    fn handles_negative_indices_and_quads() {
        let obj = "\
v 0 0 0
v 1 0 0
v 1 1 0
v 0 1 0
f -4 -3 -2 -1
";
        let mesh = load_obj(obj);
        assert_eq!(mesh.indices.len(), 6);
        assert!(mesh.vertices.len() <= 4);
    }

    #[test]
    fn embedded_phaser_stays_within_budget() {
        let mesh = load_obj(include_str!("../assets/phaser_hd.obj"));
        let tris = mesh.indices.len() / 3;
        let emissive = mesh.vertices.iter().filter(|v| v.normal.w > 0.5).count();
        let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
        let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut front_x = 0.0;
        let mut front_y = 0.0;
        let mut front_n = 0usize;
        for v in &mesh.vertices {
            min = min.min(v.position);
            max = max.max(v.position);
            if v.position.z < -0.345 {
                front_x += v.position.x;
                front_y += v.position.y;
                front_n += 1;
            }
        }
        println!(
            "PHASER HD: {} verts {} tris {} emissive bbox {:?}..{:?}",
            mesh.vertices.len(),
            tris,
            emissive,
            min,
            max
        );
        assert!(!mesh.vertices.is_empty());
        assert!(!mesh.indices.is_empty());
        assert_eq!(mesh.indices.len() % 3, 0);
        assert!(mesh.vertices.len() <= u16::MAX as usize);
        assert!(tris < 50_000, "phaser exceeds the 50k triangle budget");
        assert!(emissive > 0, "phaser has no emissive emitter vertices");
        assert!((min.x + 0.0709).abs() < 0.02);
        assert!((max.x - 0.0709).abs() < 0.02);
        assert!((min.z + 0.3521).abs() < 0.02);
        assert!((max.z - 0.1204).abs() < 0.02);
        assert!(front_n > 0, "phaser has no front-ring vertices");
        let cx = front_x / front_n as f32;
        let cy = front_y / front_n as f32;
        println!("PHASER MUZZLE CENTRE: ({cx:.4}, {cy:.4})");
        assert!(cx.abs() < 0.01, "phaser bore is off-centre in X");
        assert!((cy - 0.058).abs() < 0.01, "phaser bore is off-centre in Y");
    }

    #[test]
    fn embedded_crates_fit_budget_and_bounds() {
        for (label, source, high) in [
            ("A", include_str!("../assets/crate_a_hd.obj"), true),
            ("B", include_str!("../assets/crate_b_hd.obj"), true),
            ("C", include_str!("../assets/crate_c_hd.obj"), true),
            ("A-LOD", include_str!("../assets/crate_a_lod.obj"), false),
            ("B-LOD", include_str!("../assets/crate_b_lod.obj"), false),
            ("C-LOD", include_str!("../assets/crate_c_lod.obj"), false),
        ] {
            let mesh = load_obj(source);
            let tris = mesh.indices.len() / 3;
            let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            for v in &mesh.vertices {
                min = min.min(v.position);
                max = max.max(v.position);
            }
            println!(
                "CRATE {label}: {} verts {} tris bbox {:?}..{:?}",
                mesh.vertices.len(),
                tris,
                min,
                max
            );
            assert!(mesh.vertices.len() <= u16::MAX as usize);
            if high {
                assert!(tris >= 5_000 && tris < 30_000);
            } else {
                assert!(tris >= 500 && tris < 3_000);
            }
            assert!((min.x + 0.5).abs() < 0.01);
            assert!((max.x - 0.5).abs() < 0.01);
            assert!(min.y.abs() < 0.01);
            assert!((max.y - 1.0).abs() < 0.01);
            assert!((min.z + 0.5).abs() < 0.01);
            assert!((max.z - 0.5).abs() < 0.01);
        }
    }

    #[test]
    fn embedded_romulans_fit_budget_and_have_pointed_ears() {
        for (label, source, high) in [
            (
                "SCOUT HD",
                include_str!("../assets/romulan_scout_hd.obj"),
                true,
            ),
            (
                "SCOUT LOD",
                include_str!("../assets/romulan_scout_lod.obj"),
                false,
            ),
            (
                "COMMANDER HD",
                include_str!("../assets/romulan_commander_hd.obj"),
                true,
            ),
            (
                "COMMANDER LOD",
                include_str!("../assets/romulan_commander_lod.obj"),
                false,
            ),
        ] {
            let mesh = load_obj(source);
            let tris = mesh.indices.len() / 3;
            let mut min = vec3(f32::INFINITY, f32::INFINITY, f32::INFINITY);
            let mut max = vec3(f32::NEG_INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY);
            let mut ear_skin = 0usize;
            let mut ear_top = f32::NEG_INFINITY;
            let mut emissive = 0usize;
            for v in &mesh.vertices {
                min = min.min(v.position);
                max = max.max(v.position);
                if v.normal.w > 0.5 {
                    emissive += 1;
                }
                let c = v.color;
                let skin = c[0] >= 140
                    && c[0] <= 156
                    && c[1] >= 115
                    && c[1] <= 132
                    && c[2] >= 90
                    && c[2] <= 108;
                if skin && v.position.x.abs() > 0.105 && v.position.y > 1.66 {
                    ear_skin += 1;
                    ear_top = ear_top.max(v.position.y);
                }
            }
            println!(
                "ROMULAN {label}: {} verts {} tris bbox {:?}..{:?} ear_top {:.3}",
                mesh.vertices.len(),
                tris,
                min,
                max,
                ear_top
            );
            assert!(mesh.vertices.len() <= u16::MAX as usize);
            if high {
                assert!(tris >= 30_000 && tris < 70_000, "{label} triangle budget");
            } else {
                assert!(
                    tris >= 4_000 && tris < 12_000,
                    "{label} LOD triangle budget"
                );
            }
            assert!(min.y.abs() < 0.01, "{label} origin is not at the feet");
            assert!(max.y > 1.78 && max.y < 1.92, "{label} height");
            assert!(
                max.x > 0.115 && min.x < -0.115,
                "{label} ears do not stick out"
            );
            assert!(ear_skin > 0, "{label} has no skin in the pointed-ear zone");
            assert!(ear_top > 1.70, "{label} pointed ears are too low");
            assert!(emissive > 0, "{label} has no emissive energy vertices");
        }
    }

    #[test]
    fn maps_material_names_to_palette() {
        let (body, body_emissive) = material_style("body");
        assert!(!body_emissive);
        let (energy, energy_emissive) = material_style("energy");
        assert!(energy_emissive);
        assert!(energy.b > body.b);
    }

    #[test]
    fn splits_named_objects_and_ignores_material_groups() {
        let obj = "\
o Alpha
v 0 0 0
v 1 0 0
v 0 1 0
vn 0 0 1
usemtl body
g Alpha_body
f 1//1 2//1 3//1
o Beta
v 1 1 0
v 2 1 0
v 1 2 0
usemtl energy
g Beta_energy
f 4//1 5//1 6//1
";
        let parts = load_obj_parts(obj);
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].name, "Alpha");
        assert_eq!(parts[1].name, "Beta");

        assert_eq!(parts[0].mesh.indices.len(), 3);
        assert_eq!(parts[1].mesh.indices.len(), 3);
        assert_eq!(parts[0].mesh.indices.len() / 3, 1);
        assert_eq!(parts[1].mesh.indices.len() / 3, 1);
        assert_eq!(parts[0].mesh.vertices.len(), 3);
        assert_eq!(parts[1].mesh.vertices.len(), 3);

        assert!(parts[0].mesh.vertices.iter().all(|v| v.normal.w < 0.5));
        assert!(parts[1].mesh.vertices.iter().all(|v| v.normal.w > 0.5));

        for part in &parts {
            let vertex_count = part.mesh.vertices.len() as u16;
            assert!(
                part.mesh.indices.iter().all(|index| *index < vertex_count),
                "{} has an index outside its own vertex buffer",
                part.name
            );
        }
    }

    #[test]
    fn skips_objects_without_faces() {
        let obj = "\
o EmptyBefore
usemtl body
g EmptyBefore_body
o Solid
v 0 0 0
v 1 0 0
v 0 1 0
f 1 2 3
o EmptyAfter
usemtl energy
g EmptyAfter_energy
";
        let parts = load_obj_parts(obj);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "Solid");
        assert_eq!(parts[0].mesh.indices.len(), 3);
    }

    #[test]
    fn ungrouped_obj_is_a_single_unnamed_part() {
        let obj = "\
v 0 0 0
v 1 0 0
v 0 1 0
usemtl energy
f 1 2 3
";
        let mesh = load_obj(obj);
        let parts = load_obj_parts(obj);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].name, "");
        assert_eq!(parts[0].mesh.vertices.len(), mesh.vertices.len());
        assert_eq!(parts[0].mesh.indices, mesh.indices);
        assert_eq!(
            parts[0]
                .mesh
                .vertices
                .iter()
                .map(|v| v.position)
                .collect::<Vec<_>>(),
            mesh.vertices.iter().map(|v| v.position).collect::<Vec<_>>()
        );
    }
}
