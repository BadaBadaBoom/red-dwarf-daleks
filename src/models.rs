use macroquad::prelude::*;

use crate::gfx::MeshBuilder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EnemyKind {
    Drone,
    Silver,
    Special,
    Supreme,
    Recon,
    Heavy,
    Sentinel,
    Marksman,
    Klingon,
    RomulanScout,
    RomulanCommander,
    GornWarrior,
    Polymorph,
    Simulant,
    Gelf,
    WaxDroid,
    Skutter,
    Inquisitor,
}

impl EnemyKind {
    pub const ALL: [EnemyKind; 18] = [
        EnemyKind::Drone,
        EnemyKind::Silver,
        EnemyKind::Special,
        EnemyKind::Supreme,
        EnemyKind::Recon,
        EnemyKind::Heavy,
        EnemyKind::Sentinel,
        EnemyKind::Marksman,
        EnemyKind::Klingon,
        EnemyKind::RomulanScout,
        EnemyKind::RomulanCommander,
        EnemyKind::GornWarrior,
        EnemyKind::Polymorph,
        EnemyKind::Simulant,
        EnemyKind::Gelf,
        EnemyKind::WaxDroid,
        EnemyKind::Skutter,
        EnemyKind::Inquisitor,
    ];

    pub fn index(self) -> usize {
        match self {
            EnemyKind::Drone => 0,
            EnemyKind::Silver => 1,
            EnemyKind::Special => 2,
            EnemyKind::Supreme => 3,
            EnemyKind::Recon => 4,
            EnemyKind::Heavy => 5,
            EnemyKind::Sentinel => 6,
            EnemyKind::Marksman => 7,
            EnemyKind::Klingon => 8,
            EnemyKind::RomulanScout => 9,
            EnemyKind::RomulanCommander => 10,
            EnemyKind::GornWarrior => 11,
            EnemyKind::Polymorph => 12,
            EnemyKind::Simulant => 13,
            EnemyKind::Gelf => 14,
            EnemyKind::WaxDroid => 15,
            EnemyKind::Skutter => 16,
            EnemyKind::Inquisitor => 17,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            EnemyKind::Drone => "DALEK DRONE",
            EnemyKind::Silver => "SILVER DALEK",
            EnemyKind::Special => "SPECIAL WEAPONS DALEK",
            EnemyKind::Supreme => "SUPREME DALEK",
            EnemyKind::Recon => "RECON DALEK",
            EnemyKind::Heavy => "HEAVY WEAPONS DALEK",
            EnemyKind::Sentinel => "SENTINEL DALEK",
            EnemyKind::Marksman => "MARKSMAN DALEK",
            EnemyKind::Klingon => "KLINGON WARRIOR",
            EnemyKind::RomulanScout => "ROMULAN SCOUT",
            EnemyKind::RomulanCommander => "ROMULAN COMMANDER",
            EnemyKind::GornWarrior => "GORN WARRIOR",
            EnemyKind::Polymorph => "POLYMORPH",
            EnemyKind::Simulant => "SIMULANT",
            EnemyKind::Gelf => "GELF",
            EnemyKind::WaxDroid => "WAX DROID",
            EnemyKind::Skutter => "ROGUE SKUTTER",
            EnemyKind::Inquisitor => "THE INQUISITOR",
        }
    }

    pub fn faction(self) -> Faction {
        match self {
            EnemyKind::Klingon => Faction::Klingon,
            EnemyKind::RomulanScout | EnemyKind::RomulanCommander => Faction::Romulan,
            EnemyKind::GornWarrior => Faction::Gorn,
            EnemyKind::Polymorph
            | EnemyKind::Simulant
            | EnemyKind::Gelf
            | EnemyKind::WaxDroid
            | EnemyKind::Skutter
            | EnemyKind::Inquisitor => Faction::RedDwarf,
            _ => Faction::Dalek,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Faction {
    Dalek,
    Klingon,
    Romulan,
    Gorn,
    RedDwarf,
}

impl Faction {
    #[allow(dead_code)]
    pub fn name(self) -> &'static str {
        match self {
            Faction::Dalek => "DALEK",
            Faction::Klingon => "KLINGON",
            Faction::Romulan => "ROMULAN",
            Faction::Gorn => "GORN",
            Faction::RedDwarf => "RED DWARF",
        }
    }

    pub fn is_trek(self) -> bool {
        matches!(self, Faction::Klingon | Faction::Romulan | Faction::Gorn)
    }

    pub fn accent(self) -> Color {
        match self {
            Faction::Dalek => Color::new(0.85, 0.35, 0.15, 1.0),
            Faction::Klingon => Color::new(1.0, 0.72, 0.2, 1.0),
            Faction::Romulan => Color::new(0.55, 0.82, 0.42, 1.0),
            Faction::Gorn => Color::new(0.42, 0.85, 0.5, 1.0),
            Faction::RedDwarf => Color::new(0.72, 0.55, 0.95, 1.0),
        }
    }
}

pub fn build_enemy(kind: EnemyKind) -> Mesh {
    match kind {
        EnemyKind::Klingon => build_klingon(),
        EnemyKind::RomulanScout => build_romulan_scout(),
        EnemyKind::RomulanCommander => build_romulan_commander(),
        EnemyKind::GornWarrior => build_gorn_warrior(),
        EnemyKind::Polymorph
        | EnemyKind::Simulant
        | EnemyKind::Gelf
        | EnemyKind::WaxDroid
        | EnemyKind::Skutter
        | EnemyKind::Inquisitor => build_rd_placeholder(),
        _ => build_dalek(kind),
    }
}

pub fn build_enemy_lod(kind: EnemyKind) -> Mesh {
    match kind {
        EnemyKind::Klingon => build_klingon(),
        EnemyKind::RomulanScout => build_romulan_scout(),
        EnemyKind::RomulanCommander => build_romulan_commander(),
        EnemyKind::GornWarrior => build_gorn_warrior(),
        EnemyKind::Polymorph
        | EnemyKind::Simulant
        | EnemyKind::Gelf
        | EnemyKind::WaxDroid
        | EnemyKind::Skutter
        | EnemyKind::Inquisitor => build_rd_placeholder(),
        _ => build_dalek_lod(kind),
    }
}

fn col(r: u8, g: u8, b: u8) -> Color {
    Color::new(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0, 1.0)
}

struct Palette {
    body: Color,
    body_light: Color,
    dark: Color,
    shoulder: Color,
    shoulder_dark: Color,
    eye: Color,
    gun: Color,
}

fn palette(kind: EnemyKind) -> Palette {
    match kind {
        // Non-Dalek factions have their own builders; falling back to the Drone
        // palette keeps `build_dalek` total for every `EnemyKind`.
        EnemyKind::Drone
        | EnemyKind::Klingon
        | EnemyKind::RomulanScout
        | EnemyKind::RomulanCommander
        | EnemyKind::GornWarrior
        | EnemyKind::Polymorph
        | EnemyKind::Simulant
        | EnemyKind::Gelf
        | EnemyKind::WaxDroid
        | EnemyKind::Skutter
        | EnemyKind::Inquisitor => Palette {
            body: col(151, 96, 47),
            body_light: col(184, 128, 68),
            dark: col(48, 40, 34),
            shoulder: col(194, 151, 71),
            shoulder_dark: col(116, 85, 35),
            eye: col(96, 213, 255),
            gun: col(60, 52, 44),
        },
        EnemyKind::Silver => Palette {
            body: col(151, 163, 175),
            body_light: col(196, 205, 214),
            dark: col(53, 59, 68),
            shoulder: col(206, 215, 224),
            shoulder_dark: col(101, 112, 125),
            eye: col(82, 183, 255),
            gun: col(45, 49, 58),
        },
        EnemyKind::Special => Palette {
            body: col(137, 34, 29),
            body_light: col(176, 60, 43),
            dark: col(46, 20, 18),
            shoulder: col(188, 76, 45),
            shoulder_dark: col(95, 28, 17),
            eye: col(255, 122, 51),
            gun: col(44, 34, 30),
        },
        EnemyKind::Supreme => Palette {
            body: col(52, 46, 38),
            body_light: col(79, 69, 52),
            dark: col(26, 25, 22),
            shoulder: col(201, 162, 65),
            shoulder_dark: col(113, 86, 30),
            eye: col(82, 255, 122),
            gun: col(30, 29, 25),
        },
        EnemyKind::Recon => Palette {
            body: col(54, 58, 62),
            body_light: col(86, 92, 98),
            dark: col(22, 24, 28),
            shoulder: col(102, 108, 116),
            shoulder_dark: col(52, 56, 62),
            eye: col(255, 96, 40),
            gun: col(30, 32, 36),
        },
        EnemyKind::Heavy => Palette {
            body: col(120, 104, 54),
            body_light: col(158, 138, 74),
            dark: col(42, 38, 28),
            shoulder: col(146, 122, 52),
            shoulder_dark: col(88, 72, 30),
            eye: col(255, 60, 40),
            gun: col(52, 46, 34),
        },
        EnemyKind::Sentinel => Palette {
            body: col(28, 34, 54),
            body_light: col(58, 70, 104),
            dark: col(10, 12, 20),
            shoulder: col(46, 56, 88),
            shoulder_dark: col(24, 30, 48),
            eye: col(90, 205, 255),
            gun: col(20, 24, 36),
        },
        EnemyKind::Marksman => Palette {
            body: col(64, 98, 92),
            body_light: col(104, 138, 112),
            dark: col(28, 36, 34),
            shoulder: col(86, 118, 96),
            shoulder_dark: col(48, 66, 56),
            eye: col(255, 170, 60),
            gun: col(40, 48, 42),
        },
    }
}

#[derive(Clone, Copy)]
struct DalekStyle {
    /// Radial multiplier for the skirt, base and skirt furniture.
    girth: f32,
    /// Radial multiplier for the shoulder section.
    shoulder_girth: f32,
    /// Radial multiplier for the dome.
    dome_scale: f32,
    hemisphere_count: usize,
    hemisphere_rows: &'static [f32],
    slat_count: usize,
    heavy_armor: bool,
    twin_cannon: bool,
    recon_antenna: bool,
    sentinel_shield: bool,
    long_barrel: bool,
}

fn style(kind: EnemyKind) -> DalekStyle {
    match kind {
        EnemyKind::Recon => DalekStyle {
            girth: 0.88,
            shoulder_girth: 0.82,
            dome_scale: 0.92,
            hemisphere_count: 12,
            hemisphere_rows: &[0.20, 0.56],
            slat_count: 14,
            heavy_armor: false,
            twin_cannon: false,
            recon_antenna: true,
            sentinel_shield: false,
            long_barrel: false,
        },
        EnemyKind::Heavy => DalekStyle {
            girth: 1.08,
            shoulder_girth: 1.12,
            dome_scale: 1.03,
            hemisphere_count: 16,
            hemisphere_rows: &[0.15, 0.34, 0.53, 0.72],
            slat_count: 22,
            heavy_armor: true,
            twin_cannon: true,
            recon_antenna: false,
            sentinel_shield: false,
            long_barrel: false,
        },
        EnemyKind::Sentinel => DalekStyle {
            girth: 1.10,
            shoulder_girth: 1.18,
            dome_scale: 1.02,
            hemisphere_count: 16,
            hemisphere_rows: &[0.15, 0.34, 0.53, 0.72],
            slat_count: 20,
            heavy_armor: true,
            twin_cannon: false,
            recon_antenna: false,
            sentinel_shield: true,
            long_barrel: false,
        },
        EnemyKind::Marksman => DalekStyle {
            girth: 0.88,
            shoulder_girth: 0.84,
            dome_scale: 0.94,
            hemisphere_count: 12,
            hemisphere_rows: &[0.20, 0.56],
            slat_count: 14,
            heavy_armor: false,
            twin_cannon: false,
            recon_antenna: false,
            sentinel_shield: false,
            long_barrel: true,
        },
        _ => DalekStyle {
            girth: 1.0,
            shoulder_girth: 1.0,
            dome_scale: 1.0,
            hemisphere_count: 14,
            hemisphere_rows: &[0.18, 0.42, 0.66],
            slat_count: 18,
            heavy_armor: false,
            twin_cannon: false,
            recon_antenna: false,
            sentinel_shield: false,
            long_barrel: false,
        },
    }
}

const SKIRT_Y0: f32 = 0.05;
const SKIRT_Y1: f32 = 0.87;
const SKIRT_R0: f32 = 0.468;
const SKIRT_R1: f32 = 0.322;

fn skirt_radius(y: f32) -> f32 {
    let t = ((y - SKIRT_Y0) / (SKIRT_Y1 - SKIRT_Y0)).clamp(0.0, 1.0);
    SKIRT_R0 + (SKIRT_R1 - SKIRT_R0) * t.powf(0.92)
}

const SHOULDER_PROFILE: &[(f32, f32)] = &[
    (0.362, 0.900),
    (0.374, 0.918),
    (0.366, 0.940),
    (0.342, 0.975),
    (0.306, 1.018),
    (0.267, 1.062),
    (0.225, 1.102),
    (0.190, 1.135),
    (0.170, 1.158),
];

fn profile_radius(profile: &[(f32, f32)], y: f32) -> f32 {
    if y <= profile[0].1 {
        return profile[0].0;
    }
    for pair in profile.windows(2) {
        let (r0, y0) = pair[0];
        let (r1, y1) = pair[1];
        if y <= y1 {
            let t = (y - y0) / (y1 - y0).max(1e-5);
            return r0 + (r1 - r0) * t;
        }
    }
    profile.last().map(|p| p.0).unwrap_or(0.0)
}

pub fn build_dalek(kind: EnemyKind) -> Mesh {
    let p = palette(kind);
    let s = style(kind);
    let mut b = MeshBuilder::new();

    build_skirt(&mut b, &p, &s);
    build_shoulders(&mut b, &p, &s);
    build_neck_and_dome(&mut b, &p, &s);
    build_arms(&mut b, &p, &s);

    if s.heavy_armor {
        add_heavy_armor(&mut b, &p, &s);
    }
    if s.recon_antenna {
        add_recon_sensors(&mut b, &p, &s);
    }
    if s.sentinel_shield {
        add_sentinel_shield(&mut b, &p, &s);
    }
    if s.long_barrel {
        add_marksman_scope(&mut b, &p, &s);
    }

    b.dynamic_mesh(None)
}

/// A cheap, smooth silhouette used for Daleks beyond close range. It keeps the
/// skirt/shoulder/dome profile and variant tells but skips rivets, panel seams,
/// slats and small furniture, cutting the per-frame CPU vertex transform cost.
pub fn build_dalek_lod(kind: EnemyKind) -> Mesh {
    let p = palette(kind);
    let s = style(kind);
    let g = s.girth;
    let sg = s.shoulder_girth;
    let mut b = MeshBuilder::new();

    let plinth_r = if s.heavy_armor { 0.522 } else { 0.500 } * g;
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (plinth_r, 0.0),
            (plinth_r, 0.045),
            (SKIRT_R0 * g, 0.06),
            (skirt_radius(0.40) * g, 0.40),
            (skirt_radius(0.72) * g, 0.72),
            (SKIRT_R1 * g, SKIRT_Y1),
        ],
        20,
        p.body,
        false,
        true,
        false,
    );
    for y in [0.26f32, 0.54, 0.80] {
        let r = skirt_radius(y) * g + 0.010;
        b.lathe_smooth(
            Vec3::ZERO,
            &[(r, y - 0.020), (r + 0.006, y), (r, y + 0.020)],
            20,
            p.body_light,
            false,
            false,
            false,
        );
    }

    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.362 * sg, 0.900),
            (0.344 * sg, 0.968),
            (0.276 * sg, 1.052),
            (0.198 * sg, 1.130),
            (0.170 * sg, 1.158),
        ],
        20,
        p.shoulder,
        false,
        false,
        false,
    );
    b.cylinder_smooth_between(
        vec3(0.0, 1.150, 0.0),
        vec3(0.0, 1.300, 0.0),
        0.108,
        10,
        p.dark,
        false,
    );
    b.sphere_sector_smooth(
        vec3(0.0, 1.355, 0.0),
        0.205 * s.dome_scale,
        20,
        8,
        0.0,
        1.82,
        p.shoulder,
        false,
    );
    b.cylinder_smooth_between(
        vec3(0.0, 1.405, 0.060),
        vec3(0.0, 1.470, 0.290),
        0.017,
        8,
        p.dark,
        false,
    );
    b.sphere_smooth(vec3(0.0, 1.470, 0.290), 0.040, 8, 4, p.eye, true);

    let plunger_start = vec3(-0.245 * g, 1.020, 0.110);
    let plunger_end = vec3(-0.318 * g, 0.952, 0.405);
    b.cone_smooth_between(plunger_start, plunger_end, 0.030, 0.020, 8, p.dark, false);
    b.sphere_smooth(plunger_end, 0.050, 8, 4, p.dark, false);

    let gun_start = vec3(0.245 * g, 1.020, 0.110);
    let gun_end = vec3(0.300 * g, 1.058, 0.440);
    b.cone_smooth_between(gun_start, gun_end, 0.034, 0.020, 8, p.gun, false);
    if s.long_barrel {
        b.cylinder_smooth_between(
            gun_end,
            gun_end + vec3(0.0, 0.030, 0.330),
            0.016,
            8,
            p.gun,
            false,
        );
        b.cylinder_smooth_between(
            vec3(0.120, 1.420, 0.080),
            vec3(0.120, 1.430, 0.280),
            0.014,
            6,
            p.dark,
            false,
        );
    }
    if s.twin_cannon {
        for side in [-1.0f32, 1.0] {
            let off = vec3(side * 0.034, 0.0, 0.0);
            b.cylinder_smooth_between(
                gun_end + off,
                gun_end + off + vec3(0.0, 0.025, 0.300),
                0.016,
                8,
                p.gun,
                false,
            );
        }
    }
    if s.heavy_armor {
        for side in [-1.0f32, 1.0] {
            b.box_full(
                vec3(side * 0.315 * sg, 0.995, 0.035),
                vec3(0.095, 0.150, 0.240),
                p.shoulder_dark,
            );
        }
    }
    if s.recon_antenna {
        b.cylinder_smooth_between(
            vec3(-0.145, 1.500, -0.020),
            vec3(-0.180, 1.780, -0.060),
            0.009,
            5,
            p.dark,
            false,
        );
        b.sphere_smooth(vec3(-0.180, 1.780, -0.060), 0.018, 6, 3, p.eye, true);
    }
    if s.sentinel_shield {
        b.box_full(vec3(0.0, 1.020, 0.560), vec3(0.880, 0.980, 0.040), p.dark);
        b.box_full(vec3(0.0, 1.180, 0.585), vec3(0.740, 0.060, 0.018), p.eye);
        b.box_full(vec3(0.0, 1.020, 0.585), vec3(0.040, 0.600, 0.018), p.eye);
    }

    b.dynamic_mesh(None)
}

fn build_skirt(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let g = s.girth;

    // ---- base plinth and reinforced skirt foot --------------------------
    let plinth_h = if s.heavy_armor { 0.062 } else { 0.044 };
    let plinth_r = if s.heavy_armor { 0.522 } else { 0.500 } * g;
    let plinth = [
        (plinth_r * 0.965, 0.0),
        (plinth_r, 0.012),
        (plinth_r, plinth_h * 0.62),
        (plinth_r * 0.952, plinth_h),
        (SKIRT_R0 * g, plinth_h + 0.006),
    ];
    b.lathe_smooth(Vec3::ZERO, &plinth, 48, p.dark, false, true, false);
    let accent_y = plinth_h * 0.58;
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (plinth_r * 0.999, accent_y),
            (plinth_r * 1.005, accent_y + 0.005),
            (plinth_r * 0.999, accent_y + 0.010),
        ],
        48,
        p.body_light,
        false,
        false,
        false,
    );
    let bolt_count = if s.heavy_armor { 16 } else { 12 };
    let bolt_y = plinth_h * 0.44;
    for i in 0..bolt_count {
        let a = i as f32 / bolt_count as f32 * std::f32::consts::TAU;
        let r = vec3(a.cos(), 0.0, a.sin());
        let c = vec3(r.x * plinth_r * 0.990, bolt_y, r.z * plinth_r * 0.990);
        b.sphere_smooth(c, 0.009, 6, 2, p.dark, false);
    }

    // ---- dark inner skin, visible between the raised armour bands --------
    let core = [
        (SKIRT_R0, SKIRT_Y0),
        (0.445, 0.20),
        (0.415, 0.38),
        (0.382, 0.56),
        (0.350, 0.72),
        (SKIRT_R1, SKIRT_Y1),
    ];
    let mut core_scaled = [(0.0f32, 0.0f32); 6];
    for (i, (r, y)) in core.iter().enumerate() {
        core_scaled[i] = (r * g, *y);
    }
    b.lathe_smooth(Vec3::ZERO, &core_scaled, 48, p.dark, false, false, false);

    // ---- four raised, chamfered skirt bands ----------------------------
    let bands = [
        (0.062, 0.220),
        (0.242, 0.400),
        (0.422, 0.580),
        (0.602, 0.842),
    ];
    for (y0, y1) in bands {
        let r0 = skirt_radius(y0);
        let r1 = skirt_radius(y1);
        let band = [
            ((r0 - 0.003) * g, y0),
            ((skirt_radius(y0 + 0.014) + 0.010) * g, y0 + 0.014),
            ((skirt_radius(y1 - 0.014) + 0.010) * g, y1 - 0.014),
            ((r1 - 0.003) * g, y1),
        ];
        b.lathe_smooth(Vec3::ZERO, &band, 48, p.body, false, false, false);

        let trim_y = y1 - 0.014;
        let trim_r = (skirt_radius(trim_y) + 0.0115) * g;
        b.lathe_smooth(
            Vec3::ZERO,
            &[(trim_r, trim_y), (trim_r + 0.0015 * g, y1)],
            48,
            p.body_light,
            false,
            false,
            false,
        );
    }

    // ---- evenly spaced skirt hemispheres -------------------------------
    let hemi_radius = if s.heavy_armor { 0.052 } else { 0.047 } * g;
    for (row, y) in s.hemisphere_rows.iter().enumerate() {
        let count = s.hemisphere_count;
        let offset = if row % 2 == 0 {
            0.0
        } else {
            std::f32::consts::PI / count as f32
        };
        let r = skirt_radius(*y) * g + 0.014;
        for i in 0..count {
            let a = i as f32 / count as f32 * std::f32::consts::TAU + offset;
            let c = vec3(a.cos() * r, *y, a.sin() * r);
            let color = if (i + row) % 2 == 0 {
                p.body_light
            } else {
                p.body
            };
            b.sphere_smooth(c, hemi_radius, 10, 5, color, false);
        }
    }
}

fn build_shoulders(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let sg = s.shoulder_girth;

    // ---- smoothly tapered shoulder shell --------------------------------
    let mut shoulder = [(0.0f32, 0.0f32); 9];
    for (i, (r, y)) in SHOULDER_PROFILE.iter().enumerate() {
        shoulder[i] = (r * sg, *y);
    }
    b.lathe_smooth(Vec3::ZERO, &shoulder, 48, p.shoulder, false, false, false);

    // lower bevel and upper collar rings
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.360 * sg, 0.898),
            (0.372 * sg, 0.910),
            (0.374 * sg, 0.928),
            (0.356 * sg, 0.938),
        ],
        48,
        p.shoulder_dark,
        false,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.170 * sg, 1.148),
            (0.183 * sg, 1.156),
            (0.190 * sg, 1.168),
            (0.174 * sg, 1.178),
        ],
        48,
        p.shoulder_dark,
        false,
        false,
        false,
    );

    // ---- vertical shoulder slats with rivets ---------------------------
    let y = 1.022;
    let r = profile_radius(SHOULDER_PROFILE, y) * sg;
    let tilt = -0.46;
    for i in 0..s.slat_count {
        let a = i as f32 / s.slat_count as f32 * std::f32::consts::TAU;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let rot =
            Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a) * Quat::from_rotation_x(tilt);
        let center = vec3(radial.x * (r + 0.012), y, radial.z * (r + 0.012));
        b.box_rot(center, vec3(0.047, 0.190, 0.032), rot, p.shoulder_dark);
        let out = rot * Vec3::Z;
        let up = rot * Vec3::Y;
        b.box_rot(
            center + out * 0.017,
            vec3(0.026, 0.148, 0.006),
            rot,
            p.body_light,
        );
        for side in [-1.0f32, 1.0] {
            let bolt = center + up * (side * 0.072) + out * 0.021;
            b.sphere_smooth(bolt, 0.0075, 6, 2, p.dark, false);
        }
    }

    // ---- shoulder indicator lamps --------------------------------------
    let light_colors = [
        Color::new(1.0, 0.15, 0.1, 1.0),
        Color::new(0.25, 0.7, 1.0, 1.0),
        Color::new(0.3, 1.0, 0.35, 1.0),
        Color::new(1.0, 0.7, 0.15, 1.0),
    ];
    for (i, c) in light_colors.iter().enumerate() {
        let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let ly = 0.997;
        let lr = profile_radius(SHOULDER_PROFILE, ly) * sg + 0.006;
        let base = vec3(radial.x * lr, ly, radial.z * lr);
        b.cylinder_smooth_between(
            base - radial * 0.006,
            base + radial * 0.014,
            0.026,
            8,
            p.dark,
            false,
        );
        b.sphere_smooth(base + radial * 0.016, 0.016, 8, 4, *c, true);
    }
}

fn build_neck_and_dome(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let sg = s.shoulder_girth;

    // ---- open neck cage -------------------------------------------------
    b.frustum_smooth(
        vec3(0.0, 1.152, 0.0),
        0.118 * sg,
        0.098 * sg,
        0.158,
        28,
        p.dark,
        false,
        false,
    );
    for i in 0..10 {
        let a = i as f32 / 10.0 * std::f32::consts::TAU;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let center = vec3(radial.x * 0.108 * sg, 1.228, radial.z * 0.108 * sg);
        let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a);
        b.box_rot(center, vec3(0.012, 0.124, 0.020), rot, p.shoulder_dark);
    }
    for y in [1.184f32, 1.268] {
        b.lathe_smooth(
            Vec3::ZERO,
            &[
                (0.116 * sg, y - 0.007),
                (0.128 * sg, y - 0.002),
                (0.128 * sg, y + 0.002),
                (0.116 * sg, y + 0.007),
            ],
            28,
            p.shoulder_dark,
            false,
            false,
            false,
        );
    }

    // ---- collar and dome rim -------------------------------------------
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.144 * sg, 1.282),
            (0.160 * sg, 1.289),
            (0.162 * sg, 1.298),
            (0.148 * sg, 1.306),
        ],
        40,
        p.shoulder_dark,
        false,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.188, 1.298),
            (0.203, 1.305),
            (0.207, 1.313),
            (0.196, 1.322),
        ],
        48,
        p.dark,
        false,
        false,
        false,
    );

    // ---- smooth dome ----------------------------------------------------
    let dome_center = vec3(0.0, 1.355, 0.0);
    let dome_radius = 0.205 * s.dome_scale;
    b.sphere_sector_smooth(
        dome_center,
        dome_radius,
        48,
        16,
        0.0,
        1.82,
        p.shoulder,
        false,
    );

    // panel seams: latitude bands and meridians
    for phi in [0.58f32, 0.98, 1.38] {
        b.sphere_sector_smooth(
            dome_center,
            dome_radius + 0.0025,
            48,
            2,
            phi - 0.018,
            phi + 0.018,
            p.dark,
            false,
        );
    }
    for i in 0..6 {
        let theta = i as f32 / 6.0 * std::f32::consts::TAU + 0.18;
        add_dome_meridian(
            b,
            dome_center,
            dome_radius + 0.0025,
            theta,
            0.22,
            1.54,
            11,
            p.dark,
        );
    }

    // ---- dome lamps -----------------------------------------------------
    let lamp_angles = [0.35f32, 2.35, 3.85, 5.45];
    for (i, a) in lamp_angles.iter().enumerate() {
        let phi: f32 = 0.88;
        let normal = vec3(phi.sin() * a.cos(), phi.cos(), phi.sin() * a.sin());
        let base = dome_center + normal * (dome_radius - 0.001);
        b.cylinder_smooth_between(
            base - normal * 0.004,
            base + normal * 0.008,
            0.018,
            8,
            p.dark,
            false,
        );
        let light = if i == 2 {
            Color::new(1.0, 0.92, 0.72, 1.0)
        } else {
            p.eye
        };
        b.sphere_smooth(base + normal * 0.010, 0.010, 8, 4, light, true);
    }

    add_eyestalk(b, p);
}

fn add_dome_meridian(
    b: &mut MeshBuilder,
    center: Vec3,
    radius: f32,
    theta: f32,
    phi0: f32,
    phi1: f32,
    steps: usize,
    color: Color,
) {
    let half = 0.010;
    let pos = |phi: f32, dtheta: f32| {
        center
            + vec3(
                radius * phi.sin() * (theta + dtheta).cos(),
                radius * phi.cos(),
                radius * phi.sin() * (theta + dtheta).sin(),
            )
    };
    let normal = |p: Vec3| (p - center).normalize_or_zero();
    for i in 0..steps {
        let p0 = phi0 + (phi1 - phi0) * i as f32 / steps as f32;
        let p1 = phi0 + (phi1 - phi0) * (i + 1) as f32 / steps as f32;
        let a = pos(p0, -half);
        let c = pos(p0, half);
        let d = pos(p1, half);
        let e = pos(p1, -half);
        b.quad_normals(
            [a, c, d, e],
            [
                vec2(0.0, i as f32),
                vec2(1.0, i as f32),
                vec2(1.0, (i + 1) as f32),
                vec2(0.0, (i + 1) as f32),
            ],
            color,
            false,
            [normal(a), normal(c), normal(d), normal(e)],
        );
    }
}

fn add_eyestalk(b: &mut MeshBuilder, p: &Palette) {
    let attach = vec3(0.0, 1.405, 0.150);
    let dir = vec3(0.0, 0.16, 1.0).normalize();
    let rot = Quat::from_rotation_arc(Vec3::Y, dir);
    let mut e = MeshBuilder::new();

    e.sphere_smooth(Vec3::ZERO, 0.032, 10, 5, p.dark, false);
    e.cone_smooth_between(
        vec3(0.0, 0.004, 0.0),
        vec3(0.0, 0.092, 0.0),
        0.018,
        0.014,
        10,
        p.dark,
        false,
    );
    for y in [0.034f32, 0.064] {
        e.lathe_smooth(
            Vec3::ZERO,
            &[
                (0.019, y),
                (0.023, y + 0.004),
                (0.023, y + 0.008),
                (0.019, y + 0.012),
            ],
            10,
            p.shoulder_dark,
            false,
            false,
            false,
        );
    }
    e.sphere_smooth(vec3(0.0, 0.096, 0.0), 0.027, 10, 5, p.dark, false);

    // Lens housing flares toward the front, then a machined metal rim.
    e.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.028, 0.104),
            (0.044, 0.112),
            (0.054, 0.122),
            (0.060, 0.132),
            (0.061, 0.140),
            (0.057, 0.146),
        ],
        20,
        p.dark,
        false,
        false,
        false,
    );
    e.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.061, 0.138),
            (0.067, 0.142),
            (0.067, 0.149),
            (0.059, 0.152),
        ],
        20,
        p.shoulder_dark,
        false,
        false,
        false,
    );

    // Emissive glass core and a specular highlight.
    e.sphere_sector_smooth(vec3(0.0, 0.139, 0.0), 0.046, 20, 8, 0.0, 1.48, p.eye, true);
    e.sphere_smooth(vec3(-0.012, 0.181, 0.010), 0.007, 6, 3, WHITE, true);

    for i in 0..6 {
        let a = i as f32 / 6.0 * std::f32::consts::TAU;
        let x = a.cos() * 0.059;
        let z = a.sin() * 0.059;
        e.cylinder_smooth_between(
            vec3(x, 0.145, z),
            vec3(x, 0.153, z),
            0.0055,
            6,
            p.dark,
            false,
        );
    }

    b.append(&e, Mat4::from_translation(attach) * Mat4::from_quat(rot));
}

fn build_arms(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let g = s.girth;

    // ---- manipulator arm ------------------------------------------------
    let l0 = vec3(-0.252 * g, 1.020, 0.110);
    let l1 = vec3(-0.312 * g, 0.958, 0.305);
    let l2 = vec3(-0.330 * g, 0.932, 0.435);
    b.sphere_smooth(l0, 0.042, 12, 6, p.dark, false);
    b.cone_smooth_between(l0, l1, 0.027, 0.022, 12, p.dark, false);
    b.sphere_smooth(l1, 0.034, 12, 6, p.dark, false);
    b.cone_smooth_between(l1, l2, 0.021, 0.018, 12, p.dark, false);
    let upper_dir = (l1 - l0).normalize();
    for t in [0.30f32, 0.58] {
        let c = l0.lerp(l1, t);
        b.cylinder_smooth_between(c, c + upper_dir * 0.012, 0.030, 10, p.shoulder_dark, false);
    }
    b.cylinder_smooth_between(
        l2 - (l2 - l1).normalize() * 0.012,
        l2 + (l2 - l1).normalize() * 0.006,
        0.025,
        10,
        p.shoulder_dark,
        false,
    );
    add_plunger(b, l2, l2 + vec3(-0.030 * g, -0.030, 0.160), p);

    // ---- gun arm -------------------------------------------------------
    let r0 = vec3(0.252 * g, 1.020, 0.110);
    let r1 = vec3(0.292 * g, 1.068, 0.320);
    let r2 = vec3(0.310, 1.060, 0.470);
    b.sphere_smooth(r0, 0.044, 12, 6, p.dark, false);
    b.cone_smooth_between(r0, r1, 0.030, 0.025, 12, p.dark, false);
    b.sphere_smooth(r1, 0.036, 12, 6, p.dark, false);
    let gun_dir = (r2 - r1).normalize();
    b.cone_smooth_between(r1, r1 + gun_dir * 0.055, 0.024, 0.021, 12, p.gun, false);
    let gun_right = gun_dir.cross(Vec3::Y).normalize_or_zero();
    add_gun_arm(b, p, s, r1, r2, gun_dir, gun_right);
}

fn add_plunger(b: &mut MeshBuilder, start: Vec3, end: Vec3, p: &Palette) {
    let dir = (end - start).normalize_or_zero();
    if dir.length_squared() < 1e-6 {
        return;
    }
    let mut cup = MeshBuilder::new();
    let profile = [
        (0.020, 0.000),
        (0.030, 0.012),
        (0.046, 0.035),
        (0.070, 0.075),
        (0.092, 0.118),
        (0.102, 0.140),
        (0.096, 0.148),
        (0.086, 0.140),
        (0.060, 0.100),
        (0.034, 0.062),
        (0.022, 0.035),
    ];
    cup.lathe_smooth(Vec3::ZERO, &profile, 20, p.dark, false, false, false);
    cup.lathe_smooth(
        Vec3::ZERO,
        &[(0.093, 0.132), (0.103, 0.140), (0.096, 0.148)],
        20,
        p.shoulder_dark,
        false,
        false,
        false,
    );
    for i in 0..4 {
        let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        let x = a.cos() * 0.090;
        let z = a.sin() * 0.090;
        cup.sphere_smooth(vec3(x, 0.120, z), 0.006, 6, 3, p.body_light, false);
    }
    let rot = Quat::from_rotation_arc(Vec3::Y, dir);
    b.append(&cup, Mat4::from_translation(start) * Mat4::from_quat(rot));
}

fn add_gun_arm(
    b: &mut MeshBuilder,
    p: &Palette,
    s: &DalekStyle,
    r1: Vec3,
    r2: Vec3,
    dir: Vec3,
    right: Vec3,
) {
    let at = |t: f32| r1.lerp(r2, t);

    if s.twin_cannon {
        // Heavy twin-cannon: a fat shroud feeding two parallel barrels.
        b.cone_smooth_between(at(0.10), at(0.58), 0.054, 0.046, 14, p.gun, false);
        b.cylinder_smooth_between(at(0.28), at(0.46), 0.055, 14, p.dark, false);
        for side in [-1.0f32, 1.0] {
            let offset = right * (side * 0.036);
            b.cone_smooth_between(
                at(0.54) + offset,
                at(0.975) + offset,
                0.020,
                0.017,
                10,
                p.gun,
                false,
            );
            for t in [0.62f32, 0.76, 0.90] {
                b.cylinder_smooth_between(
                    at(t) + offset,
                    at(t + 0.035) + offset,
                    0.024,
                    10,
                    p.dark,
                    false,
                );
            }
            b.cylinder_smooth_between(
                at(0.935) + offset,
                at(0.995) + offset,
                0.027,
                10,
                p.shoulder_dark,
                false,
            );
            b.sphere_smooth(at(0.988) + offset, 0.012, 8, 4, p.eye, true);
        }
        b.box_rot(
            at(0.78),
            vec3(0.028, 0.088, 0.032),
            Quat::from_rotation_arc(Vec3::Y, dir),
            p.dark,
        );
        b.sphere_smooth(at(1.005), 0.014, 8, 4, p.eye, true);
    } else if s.long_barrel {
        // Marksman rifle: a long, slim barrel with a scope rail.
        b.cone_smooth_between(at(0.18), at(0.52), 0.036, 0.028, 12, p.dark, false);
        for (t, r) in [(0.32f32, 0.040f32), (0.44, 0.036)] {
            b.cylinder_smooth_between(at(t), at(t + 0.050), r, 12, p.gun, false);
        }
        b.cone_smooth_between(at(0.52), at(1.34), 0.018, 0.013, 12, p.gun, false);
        for t in [0.62f32, 0.80, 0.98, 1.16] {
            b.cylinder_smooth_between(at(t), at(t + 0.030), 0.024, 10, p.dark, false);
        }
        b.cylinder_smooth_between(at(1.30), at(1.36), 0.026, 12, p.shoulder_dark, false);
        b.sphere_smooth(at(1.355), 0.012, 8, 4, p.eye, true);
        b.box_rot(
            at(0.86) + Vec3::Y * 0.050,
            vec3(0.020, 0.210, 0.020),
            Quat::from_rotation_arc(Vec3::Y, dir),
            p.dark,
        );
        b.sphere_smooth(at(0.96) + Vec3::Y * 0.050, 0.014, 8, 4, p.eye, true);
    } else {
        // Standard Dalek gun: bevelled housing, cooling rings and a muzzle.
        b.cone_smooth_between(at(0.18), at(0.56), 0.042, 0.034, 12, p.dark, false);
        for (t, r) in [(0.34f32, 0.045f32), (0.48, 0.042), (0.58, 0.038)] {
            b.cylinder_smooth_between(at(t), at(t + 0.050), r, 12, p.gun, false);
        }
        b.cone_smooth_between(at(0.56), at(0.965), 0.021, 0.018, 12, p.gun, false);
        for t in [0.62f32, 0.74, 0.86] {
            b.cylinder_smooth_between(at(t), at(t + 0.032), 0.028, 10, p.dark, false);
        }
        b.cylinder_smooth_between(at(0.89), at(0.995), 0.029, 12, p.shoulder_dark, false);
        b.sphere_smooth(at(0.995), 0.014, 8, 4, p.eye, true);
    }

    // Small bolts on the gun housing.
    for t in [0.22f32, 0.44] {
        let c = at(t) + right * 0.040;
        b.cylinder_smooth_between(c, c + right * 0.010, 0.0075, 6, p.body_light, false);
    }
}

fn add_heavy_armor(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let g = s.girth;
    let sg = s.shoulder_girth;

    // Eight thick, sloping skirt plates.
    let skirt_tilt = Quat::from_rotation_x(-0.18);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + std::f32::consts::PI / 8.0;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let y = 0.36;
        let r = skirt_radius(y) * g + 0.024;
        let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a) * skirt_tilt;
        let center = vec3(radial.x * r, y, radial.z * r);
        b.box_rot(center, vec3(0.192, 0.340, 0.040), rot, p.shoulder_dark);
        b.box_rot(
            center + vec3(0.0, 0.142, 0.0),
            vec3(0.202, 0.042, 0.050),
            rot,
            p.body_light,
        );
        for side in [-1.0f32, 1.0] {
            let bolt = center + vec3(0.0, side * 0.120, 0.0) + radial * 0.026;
            b.sphere_smooth(bolt, 0.008, 6, 2, p.body_light, false);
        }
    }

    // Eight armoured pods around the lower shoulder.
    let shoulder_tilt = Quat::from_rotation_x(-0.40);
    for i in 0..8 {
        let a = i as f32 / 8.0 * std::f32::consts::TAU + std::f32::consts::PI / 8.0;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let y = 0.972;
        let r = profile_radius(SHOULDER_PROFILE, y) * sg + 0.022;
        let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a) * shoulder_tilt;
        let center = vec3(radial.x * r, y, radial.z * r);
        b.box_rot(center, vec3(0.148, 0.148, 0.046), rot, p.shoulder_dark);
        b.box_rot(
            center + vec3(0.0, 0.064, 0.0),
            vec3(0.156, 0.030, 0.052),
            rot,
            p.body_light,
        );
        let bolt = center + radial * 0.030;
        b.sphere_smooth(bolt, 0.009, 6, 2, p.body_light, false);
    }

    // A heavier lip around the foot.
    let plinth_r = 0.522 * g;
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (plinth_r * 1.002, 0.024),
            (plinth_r * 1.018, 0.032),
            (plinth_r * 1.018, 0.050),
            (plinth_r * 0.990, 0.058),
        ],
        48,
        p.body_light,
        false,
        false,
        false,
    );
}

fn add_recon_sensors(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    // A slim sensor mast above the dome.
    let mast_base = vec3(-0.075, 1.480, -0.030);
    let mast_top = vec3(-0.095, 1.660, -0.060);
    b.cone_smooth_between(mast_base, mast_top, 0.007, 0.004, 6, p.dark, false);
    b.sphere_smooth(mast_top, 0.022, 10, 5, p.shoulder_dark, false);
    b.sphere_smooth(mast_top + vec3(0.0, 0.006, 0.020), 0.011, 8, 4, p.eye, true);
    b.cylinder_smooth_between(
        mast_top,
        mast_top + vec3(0.060, 0.105, 0.012),
        0.0025,
        4,
        p.dark,
        false,
    );
    b.cylinder_smooth_between(
        mast_top,
        mast_top + vec3(-0.055, 0.080, -0.020),
        0.0020,
        4,
        p.dark,
        false,
    );

    // A forward sensor pod on the left shoulder.
    let a: f32 = 2.45;
    let radial = vec3(a.cos(), 0.0, a.sin());
    let lr = profile_radius(SHOULDER_PROFILE, 0.995) * s.shoulder_girth + 0.010;
    let base = vec3(radial.x * lr, 0.995, radial.z * lr);
    b.cylinder_smooth_between(base, base + radial * 0.052, 0.026, 10, p.dark, false);
    b.sphere_smooth(base + radial * 0.058, 0.018, 8, 4, p.eye, true);

    // Low-profile fins on the opposite shoulder.
    for i in 0..2 {
        let a = 0.50 + i as f32 * 0.22;
        let radial = vec3(a.cos(), 0.0, a.sin());
        let lr = profile_radius(SHOULDER_PROFILE, 1.000) * s.shoulder_girth + 0.014;
        let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a);
        b.box_rot(
            vec3(radial.x * lr, 1.000, radial.z * lr),
            vec3(0.022, 0.102, 0.056),
            rot,
            p.shoulder_dark,
        );
    }
}

fn add_sentinel_shield(b: &mut MeshBuilder, p: &Palette, s: &DalekStyle) {
    let g = s.girth;
    let sg = s.shoulder_girth;

    // Reinforced lower-front skirt plate.
    let y = 0.48;
    let r = skirt_radius(y) * g + 0.030;
    let skirt_rot = Quat::from_rotation_x(-0.10);
    b.box_rot(
        vec3(0.0, y, r),
        vec3(0.300, 0.340, 0.055),
        skirt_rot,
        p.shoulder_dark,
    );
    b.box_rot(
        vec3(0.0, y + 0.150, r + 0.005),
        vec3(0.310, 0.035, 0.062),
        skirt_rot,
        p.body_light,
    );
    for side in [-1.0f32, 1.0] {
        b.sphere_smooth(
            vec3(side * 0.100, y + 0.100, r + 0.035),
            0.008,
            6,
            2,
            p.body_light,
            false,
        );
    }

    // Extra bevelled armour across the front of the shoulder section.
    for (i, a) in [-0.34f32, 0.0, 0.34].iter().enumerate() {
        let radial = vec3(a.sin(), 0.0, a.cos());
        let y = 1.000;
        let r = profile_radius(SHOULDER_PROFILE, y) * sg + 0.026;
        let rot = Quat::from_rotation_y(*a);
        let size = if i == 1 {
            vec3(0.190, 0.260, 0.055)
        } else {
            vec3(0.150, 0.240, 0.050)
        };
        b.box_rot(
            vec3(radial.x * r, y, radial.z * r),
            size,
            rot,
            p.shoulder_dark,
        );
        b.box_rot(
            vec3(radial.x * (r + 0.006), y + 0.130, radial.z * (r + 0.006)),
            vec3(size.x + 0.010, 0.035, 0.062),
            rot,
            p.body_light,
        );
    }

    // Shield projector pods either side of the chest.
    for side in [-1.0f32, 1.0] {
        let a = side * 0.62;
        let radial = vec3(a.sin(), 0.0, a.cos());
        let y = 1.020;
        let r = profile_radius(SHOULDER_PROFILE, y) * sg + 0.020;
        let base = vec3(radial.x * r, y, radial.z * r);
        b.cylinder_smooth_between(base, base + radial * 0.055, 0.040, 12, p.dark, false);
        b.cylinder_smooth_between(
            base + radial * 0.050,
            base + radial * 0.064,
            0.030,
            12,
            p.shoulder_dark,
            false,
        );
        b.sphere_smooth(base + radial * 0.070, 0.018, 10, 5, p.eye, true);
    }

    // Emissive projector arc and a central emitter below the eye.
    for i in -3..=3 {
        let a = i as f32 * 0.20;
        let radial = vec3(a.sin(), 0.0, a.cos());
        let y = 1.075;
        let r = profile_radius(SHOULDER_PROFILE, y) * sg + 0.014;
        b.sphere_smooth(
            vec3(radial.x * r, y, radial.z * r),
            0.013,
            8,
            4,
            p.eye,
            true,
        );
    }
    let y = 1.100;
    let r = profile_radius(SHOULDER_PROFILE, y) * sg + 0.012;
    b.cylinder_smooth_between(
        vec3(0.0, y, r),
        vec3(0.0, y, r + 0.035),
        0.045,
        12,
        p.dark,
        false,
    );
    b.sphere_smooth(vec3(0.0, y, r + 0.042), 0.026, 12, 6, p.eye, true);
}

fn add_marksman_scope(b: &mut MeshBuilder, p: &Palette, _s: &DalekStyle) {
    // A long scoped sight runs beside the standard eyestalk.
    let a = vec3(0.115, 1.430, 0.120);
    let bnd = vec3(0.135, 1.448, 0.440);
    b.cone_smooth_between(a, bnd, 0.030, 0.025, 10, p.dark, false);
    b.cylinder_smooth_between(
        a,
        a + vec3(0.0, 0.0, 0.055),
        0.034,
        10,
        p.shoulder_dark,
        false,
    );
    b.cylinder_smooth_between(
        bnd - vec3(0.0, 0.0, 0.055),
        bnd,
        0.032,
        10,
        p.shoulder_dark,
        false,
    );
    b.sphere_smooth(bnd + vec3(0.0, 0.0, 0.008), 0.024, 10, 5, p.eye, true);
    b.sphere_smooth(a - vec3(0.0, 0.0, 0.006), 0.019, 8, 4, p.eye, true);
    b.cylinder_smooth_between(
        vec3(0.100, 1.380, 0.180),
        vec3(0.112, 1.425, 0.180),
        0.008,
        6,
        p.dark,
        false,
    );

    // Slim antenna mast for a taller, sharper silhouette.
    let base = vec3(-0.085, 1.500, -0.040);
    let top = vec3(-0.140, 1.735, -0.105);
    b.cone_smooth_between(base, top, 0.006, 0.003, 6, p.dark, false);
    b.sphere_smooth(top, 0.014, 8, 4, p.eye, true);
    b.cylinder_smooth_between(
        top,
        top + vec3(-0.020, 0.055, 0.010),
        0.002,
        4,
        p.dark,
        false,
    );
}

/// The original fully procedural pistol. Kept as a fallback/reference for the
/// Blender-authored high-detail mesh embedded in `assets/phaser_hd.obj`.
#[allow(dead_code)]
/// Placeholder for series-specific enemies whose real OBJ is loaded by
/// `Assets`. Keeps the flat fallback arrays total without affecting the
/// rendered Blender models.
fn build_rd_placeholder() -> Mesh {
    let mut b = MeshBuilder::new();
    b.box_full(vec3(0.0, 0.5, 0.0), vec3(1.0, 1.0, 1.0), col(90, 70, 110));
    b.dynamic_mesh(None)
}

#[allow(dead_code)]
pub fn build_phaser() -> Mesh {
    let mut b = MeshBuilder::new();
    let body = col(72, 78, 84);
    let body_dark = col(40, 44, 49);
    let silver = col(158, 166, 172);
    let grip = col(27, 28, 30);
    let tip = Color::new(1.0, 0.22, 0.06, 1.0);
    let amber = Color::new(1.0, 0.62, 0.1, 1.0);
    let energy = Color::new(0.25, 0.85, 1.0, 1.0);

    // Main body: bevelled side rails around a recessed core.
    b.box_full(vec3(0.0, 0.025, -0.070), vec3(0.120, 0.070, 0.270), body);
    b.box_full(vec3(0.0, 0.061, -0.078), vec3(0.096, 0.030, 0.226), silver);
    b.box_full(
        vec3(0.0, 0.025, 0.065),
        vec3(0.100, 0.062, 0.035),
        body_dark,
    );
    b.box_full(
        vec3(0.0, 0.025, -0.195),
        vec3(0.104, 0.066, 0.050),
        body_dark,
    );
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.062, 0.026, -0.070),
            vec3(0.008, 0.048, 0.246),
            silver,
        );
        b.box_full(
            vec3(side * 0.046, 0.078, -0.110),
            vec3(0.016, 0.010, 0.180),
            body_dark,
        );
    }
    b.box_full(vec3(0.0, 0.078, -0.115), vec3(0.074, 0.016, 0.100), silver);
    for side in [-1.0f32, 1.0] {
        let chamfer = Quat::from_rotation_z(side * std::f32::consts::FRAC_PI_4);
        b.box_rot(
            vec3(side * 0.057, 0.057, -0.070),
            vec3(0.012, 0.012, 0.262),
            chamfer,
            silver,
        );
        b.box_rot(
            vec3(side * 0.057, -0.007, -0.070),
            vec3(0.012, 0.012, 0.262),
            chamfer,
            body_dark,
        );
    }

    // Nose block and launcher collar.
    b.box_full(
        vec3(0.0, 0.050, -0.208),
        vec3(0.096, 0.058, 0.040),
        body_dark,
    );
    b.cylinder_between(
        vec3(0.0, 0.058, -0.200),
        vec3(0.0, 0.058, -0.215),
        0.040,
        16,
        body_dark,
        false,
    );
    b.cylinder_between(
        vec3(0.0, 0.058, -0.215),
        vec3(0.0, 0.058, -0.226),
        0.034,
        16,
        silver,
        false,
    );

    // Emitter barrel with cooling rings and an emissive energy cell.
    b.cylinder_smooth_between(
        vec3(0.0, 0.058, -0.222),
        vec3(0.0, 0.058, -0.335),
        0.026,
        16,
        silver,
        false,
    );
    for z in [-0.238f32, -0.268, -0.298] {
        b.cylinder_between(
            vec3(0.0, 0.058, z),
            vec3(0.0, 0.058, z - 0.012),
            0.034,
            16,
            body_dark,
            false,
        );
    }
    b.cylinder_between(
        vec3(0.0, 0.058, -0.326),
        vec3(0.0, 0.058, -0.342),
        0.031,
        16,
        body_dark,
        false,
    );
    b.cylinder_between(
        vec3(0.0, 0.058, -0.342),
        vec3(0.0, 0.058, -0.350),
        0.022,
        16,
        tip,
        true,
    );
    b.sphere_smooth(vec3(0.0, 0.058, -0.351), 0.017, 12, 6, tip, true);
    b.cylinder_smooth_between(
        vec3(0.0, 0.083, -0.155),
        vec3(0.0, 0.083, -0.125),
        0.014,
        10,
        body_dark,
        false,
    );
    b.sphere_smooth(vec3(0.0, 0.086, -0.120), 0.010, 8, 4, energy, true);

    // Angled grip with a separate backstrap and bottom cap.
    let handle_rot = Quat::from_rotation_x(-0.34);
    b.box_rot(
        vec3(0.0, -0.095, 0.025),
        vec3(0.068, 0.170, 0.074),
        handle_rot,
        grip,
    );
    b.box_rot(
        vec3(0.0, -0.098, 0.012),
        vec3(0.050, 0.150, 0.010),
        handle_rot,
        body_dark,
    );
    b.box_rot(
        vec3(0.0, -0.175, 0.065),
        vec3(0.076, 0.045, 0.086),
        handle_rot,
        body_dark,
    );
    b.box_rot(
        vec3(0.0, -0.192, 0.073),
        vec3(0.060, 0.014, 0.070),
        handle_rot,
        silver,
    );

    // Trigger guard, trigger and sight blade.
    b.box_full(
        vec3(0.0, -0.012, -0.025),
        vec3(0.060, 0.014, 0.092),
        body_dark,
    );
    b.box_full(vec3(0.0, 0.002, 0.006), vec3(0.012, 0.030, 0.014), silver);
    b.box_full(
        vec3(0.0, 0.105, -0.178),
        vec3(0.014, 0.028, 0.018),
        body_dark,
    );
    b.box_full(
        vec3(0.0, 0.099, -0.162),
        vec3(0.028, 0.014, 0.012),
        body_dark,
    );
    b.sphere_smooth(vec3(0.0, 0.112, -0.178), 0.008, 8, 4, amber, true);
    b.box_full(
        vec3(0.0, 0.097, -0.070),
        vec3(0.008, 0.018, 0.022),
        body_dark,
    );

    // Side controls and a glowing energy-cell window.
    b.box_full(
        vec3(-0.063, 0.045, -0.080),
        vec3(0.010, 0.028, 0.032),
        amber,
    );
    b.box_full(
        vec3(-0.063, 0.015, -0.150),
        vec3(0.010, 0.018, 0.022),
        Color::new(0.9, 0.08, 0.05, 1.0),
    );
    b.box_full(vec3(0.063, 0.045, -0.080), vec3(0.010, 0.028, 0.032), amber);
    for x in [-0.025f32, 0.0, 0.025] {
        b.box_full(vec3(x, 0.086, -0.050), vec3(0.008, 0.010, 0.110), body_dark);
    }
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.055, 0.020, -0.120),
            vec3(0.005, 0.012, 0.080),
            energy,
        );
    }

    b.dynamic_mesh(None)
}

/// A glowing decoder fuse pickup for Channel 01.
pub fn build_fuse() -> Mesh {
    let mut b = MeshBuilder::new();
    let shell = col(52, 58, 64);
    let trim = col(120, 128, 134);
    let glow = Color::new(0.35, 0.95, 1.0, 1.0);
    b.cylinder_smooth_between(
        vec3(0.0, 0.05, 0.0),
        vec3(0.0, 0.32, 0.0),
        0.12,
        10,
        shell,
        false,
    );
    for y in [0.10f32, 0.27] {
        b.cylinder_smooth_between(
            vec3(0.0, y, 0.0),
            vec3(0.0, y + 0.035, 0.0),
            0.135,
            10,
            trim,
            false,
        );
    }
    b.sphere_smooth(vec3(0.0, 0.36, 0.0), 0.075, 10, 5, glow, true);
    b.box_full(vec3(0.0, 0.18, 0.0), vec3(0.30, 0.025, 0.025), trim);
    b.dynamic_mesh(None)
}

#[allow(dead_code)]
pub fn build_medkit() -> Mesh {
    let mut b = MeshBuilder::new();
    let shell = col(176, 190, 173);
    let shell_dark = col(88, 105, 93);
    let red = col(196, 36, 28);
    let green = Color::new(0.3, 1.0, 0.45, 1.0);

    b.box_full(vec3(0.0, 0.15, 0.0), vec3(0.38, 0.26, 0.30), shell);
    b.box_full(vec3(0.0, 0.285, 0.0), vec3(0.30, 0.03, 0.22), shell_dark);
    b.box_full(vec3(0.0, 0.155, 0.151), vec3(0.40, 0.05, 0.01), shell_dark);
    // red cross on top and side
    b.box_full(vec3(0.0, 0.305, 0.0), vec3(0.22, 0.02, 0.06), red);
    b.box_full(vec3(0.0, 0.305, 0.0), vec3(0.06, 0.02, 0.22), red);
    b.box_full(vec3(0.0, 0.16, 0.156), vec3(0.20, 0.05, 0.012), red);
    b.box_full(vec3(0.0, 0.16, 0.156), vec3(0.055, 0.17, 0.012), red);
    // handle
    b.box_full(vec3(0.0, 0.345, 0.0), vec3(0.16, 0.025, 0.035), shell_dark);
    b.box_full(
        vec3(-0.075, 0.32, 0.0),
        vec3(0.025, 0.06, 0.035),
        shell_dark,
    );
    b.box_full(vec3(0.075, 0.32, 0.0), vec3(0.025, 0.06, 0.035), shell_dark);
    // glowing status strip
    b.box_full(vec3(0.0, 0.045, 0.153), vec3(0.26, 0.018, 0.012), green);
    b.dynamic_mesh(None)
}

/// A small Starfleet salvage crate: gold shell, dark straps and a white
/// delta panel on the front.
#[allow(dead_code)]
pub fn build_salvage_crate() -> Mesh {
    let mut b = MeshBuilder::new();
    let gold = col(198, 152, 48);
    let gold_light = col(232, 188, 78);
    let dark = col(78, 60, 24);
    let white = col(226, 226, 214);
    let glow = Color::new(1.0, 0.82, 0.35, 1.0);

    b.box_full(vec3(0.0, 0.20, 0.0), vec3(0.50, 0.40, 0.42), gold);
    b.box_full(vec3(0.0, 0.405, 0.0), vec3(0.52, 0.03, 0.44), gold_light);
    for x in [-0.17f32, 0.17] {
        b.box_full(vec3(x, 0.20, 0.0), vec3(0.045, 0.41, 0.43), dark);
    }
    b.box_full(vec3(0.0, 0.20, 0.212), vec3(0.30, 0.20, 0.01), white);
    b.box_full(vec3(0.0, 0.235, 0.218), vec3(0.055, 0.12, 0.012), gold);
    b.box_full(vec3(-0.055, 0.275, 0.218), vec3(0.11, 0.035, 0.012), gold);
    b.box_full(vec3(0.0, 0.04, 0.212), vec3(0.32, 0.018, 0.012), glow);
    b.dynamic_mesh(None)
}

// ---------------------------------------------------------------------------
// Klingon warrior (Star Trek TOS homage cameo)
// ---------------------------------------------------------------------------

struct KlingonPalette {
    armour: Color,
    armour_light: Color,
    armour_dark: Color,
    bronze: Color,
    bronze_dark: Color,
    sash: Color,
    leather: Color,
    skin: Color,
    skin_dark: Color,
    hair: Color,
    blade: Color,
    blade_dark: Color,
    eye: Color,
    energy: Color,
}

fn klingon_palette() -> KlingonPalette {
    KlingonPalette {
        armour: col(48, 43, 38),
        armour_light: col(78, 71, 60),
        armour_dark: col(25, 22, 20),
        bronze: col(178, 121, 56),
        bronze_dark: col(110, 70, 31),
        sash: col(98, 61, 34),
        leather: col(39, 31, 26),
        skin: col(124, 89, 63),
        skin_dark: col(88, 58, 39),
        hair: col(23, 19, 17),
        blade: col(150, 155, 160),
        blade_dark: col(86, 91, 97),
        eye: Color::new(0.95, 0.68, 0.32, 1.0),
        energy: Color::new(1.0, 0.44, 0.13, 1.0),
    }
}

/// A TOS-era Klingon warrior standing 1.79 m tall, origin at the feet and
/// facing +Z so it shares the Dalek transform conventions.
pub fn build_klingon() -> Mesh {
    let p = klingon_palette();
    let mut b = MeshBuilder::new();

    build_klingon_legs(&mut b, &p);
    build_klingon_torso(&mut b, &p);
    build_klingon_arms(&mut b, &p);
    build_klingon_head(&mut b, &p);
    add_batleth(&mut b, &p);

    b.dynamic_mesh(None)
}

fn build_klingon_legs(b: &mut MeshBuilder, p: &KlingonPalette) {
    for side in [-1.0f32, 1.0] {
        let x = side * 0.135;

        // Heavy boots: a broad sole, a toe box and a tall leather shaft.
        b.box_full(
            vec3(x, 0.035, 0.030),
            vec3(0.190, 0.070, 0.320),
            p.armour_dark,
        );
        b.box_full(vec3(x, 0.095, 0.085), vec3(0.175, 0.060, 0.240), p.leather);
        b.box_full(vec3(x, 0.075, 0.225), vec3(0.170, 0.090, 0.120), p.leather);
        b.frustum_smooth(
            vec3(x, 0.110, -0.010),
            0.095,
            0.082,
            0.250,
            8,
            p.leather,
            false,
            false,
        );
        b.lathe_smooth(
            vec3(x, 0.330, -0.010),
            &[(0.086, 0.0), (0.104, 0.018), (0.104, 0.048), (0.090, 0.065)],
            8,
            p.bronze_dark,
            false,
            false,
            false,
        );
        b.box_full(
            vec3(x, 0.240, 0.078),
            vec3(0.150, 0.035, 0.060),
            p.bronze_dark,
        );

        // Armoured shin and knee.
        b.box_full(vec3(x, 0.470, 0.0), vec3(0.145, 0.220, 0.150), p.armour);
        b.box_full(
            vec3(x, 0.470, 0.080),
            vec3(0.100, 0.160, 0.025),
            p.armour_light,
        );
        b.box_rot(
            vec3(x, 0.620, 0.070),
            vec3(0.150, 0.100, 0.090),
            Quat::from_rotation_x(-0.25),
            p.bronze_dark,
        );

        // Thigh with a bronze-trimmed front plate.
        b.cone_smooth_between(
            vec3(x, 0.640, 0.0),
            vec3(x, 0.930, 0.0),
            0.095,
            0.105,
            8,
            p.armour,
            false,
        );
        b.box_rot(
            vec3(x, 0.800, 0.098),
            vec3(0.130, 0.200, 0.035),
            Quat::from_rotation_x(-0.10),
            p.armour_light,
        );
        for y in [0.715f32, 0.875] {
            b.box_full(vec3(x, y, 0.118), vec3(0.024, 0.024, 0.012), p.bronze);
        }
    }
}

fn build_klingon_torso(b: &mut MeshBuilder, p: &KlingonPalette) {
    // Hips, tunic flaps and the wide bronze-brown belt.
    b.box_full(vec3(0.0, 0.940, 0.0), vec3(0.340, 0.160, 0.240), p.armour);
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.120, 0.860, 0.090),
            vec3(0.140, 0.220, 0.050),
            Quat::from_rotation_x(-0.08),
            p.bronze_dark,
        );
    }
    b.box_full(vec3(0.0, 1.020, 0.0), vec3(0.400, 0.110, 0.280), p.sash);
    b.box_full(vec3(0.0, 1.020, 0.145), vec3(0.110, 0.100, 0.035), p.bronze);
    b.box_full(
        vec3(0.0, 1.020, 0.166),
        vec3(0.055, 0.060, 0.016),
        p.armour_dark,
    );
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.140, 1.020, 0.147),
            vec3(0.030, 0.050, 0.018),
            p.bronze_dark,
        );
    }

    // Abdomen and broad chest.
    b.box_full(vec3(0.0, 1.130, 0.0), vec3(0.340, 0.200, 0.240), p.armour);
    b.box_full(vec3(0.0, 1.300, 0.0), vec3(0.440, 0.300, 0.270), p.armour);
    b.box_full(
        vec3(0.0, 1.420, 0.0),
        vec3(0.400, 0.080, 0.250),
        p.armour_light,
    );

    // Bronze chest panel and a dark central strap.
    b.box_full(
        vec3(0.0, 1.290, 0.145),
        vec3(0.340, 0.240, 0.035),
        p.bronze_dark,
    );
    b.box_full(vec3(0.0, 1.360, 0.165), vec3(0.280, 0.050, 0.020), p.bronze);
    b.box_full(
        vec3(0.0, 1.240, 0.168),
        vec3(0.050, 0.200, 0.015),
        p.armour_dark,
    );

    // Diagonal sash from the right shoulder to the left hip.
    let sash_rot = Quat::from_rotation_z(-0.72);
    b.box_rot(
        vec3(0.020, 1.245, 0.178),
        vec3(0.105, 0.560, 0.030),
        sash_rot,
        p.sash,
    );
    b.box_rot(
        vec3(0.020, 1.245, 0.195),
        vec3(0.028, 0.540, 0.012),
        sash_rot,
        p.bronze,
    );
    b.box_rot(
        vec3(0.190, 1.445, 0.115),
        vec3(0.120, 0.080, 0.090),
        Quat::from_rotation_z(-0.30),
        p.sash,
    );

    // Collar and layered shoulder plates.
    b.box_full(
        vec3(0.0, 1.475, 0.0),
        vec3(0.280, 0.080, 0.220),
        p.armour_dark,
    );
    b.box_full(
        vec3(0.0, 1.475, 0.115),
        vec3(0.180, 0.050, 0.030),
        p.bronze_dark,
    );
    for side in [-1.0f32, 1.0] {
        let x = side * 0.290;
        b.box_rot(
            vec3(x, 1.435, 0.0),
            vec3(0.220, 0.090, 0.280),
            Quat::from_rotation_z(-side * 0.22),
            p.armour,
        );
        b.box_rot(
            vec3(x + side * 0.045, 1.390, 0.0),
            vec3(0.160, 0.075, 0.240),
            Quat::from_rotation_z(-side * 0.38),
            p.armour_light,
        );
        b.box_rot(
            vec3(x + side * 0.020, 1.478, 0.0),
            vec3(0.190, 0.025, 0.250),
            Quat::from_rotation_z(-side * 0.24),
            p.bronze_dark,
        );
        for z in [-0.075f32, 0.075] {
            b.box_full(
                vec3(x + side * 0.020, 1.468, z + 0.125),
                vec3(0.028, 0.028, 0.014),
                p.bronze,
            );
        }
    }
}

fn build_klingon_arms(b: &mut MeshBuilder, p: &KlingonPalette) {
    // Relaxed left arm, hanging at the side.
    let l_sh = vec3(-0.295, 1.400, 0.010);
    let l_el = vec3(-0.370, 1.180, 0.020);
    let l_wr = vec3(-0.360, 0.995, 0.050);
    b.sphere_smooth(l_sh, 0.086, 8, 5, p.armour, false);
    b.cone_smooth_between(l_sh, l_el, 0.076, 0.062, 8, p.armour, false);
    b.cone_smooth_between(
        l_sh.lerp(l_el, 0.50),
        l_sh.lerp(l_el, 0.62),
        0.070,
        0.070,
        8,
        p.bronze_dark,
        false,
    );
    b.sphere_smooth(l_el, 0.064, 8, 5, p.armour_dark, false);
    b.cone_smooth_between(l_el, l_wr, 0.060, 0.048, 8, p.armour, false);
    b.cone_smooth_between(
        l_wr - vec3(0.0, 0.045, 0.0),
        l_wr + vec3(0.0, 0.012, 0.0),
        0.060,
        0.055,
        8,
        p.bronze_dark,
        false,
    );
    b.box_full(
        vec3(-0.360, 0.935, 0.058),
        vec3(0.085, 0.115, 0.095),
        p.skin_dark,
    );
    b.box_full(
        vec3(-0.360, 0.900, 0.100),
        vec3(0.075, 0.070, 0.055),
        p.skin,
    );

    // Right arm bent forward to level a disruptor pistol.
    let r_sh = vec3(0.295, 1.400, 0.010);
    let r_el = vec3(0.365, 1.200, 0.020);
    let r_wr = vec3(0.335, 1.135, 0.240);
    b.sphere_smooth(r_sh, 0.086, 8, 5, p.armour, false);
    b.cone_smooth_between(r_sh, r_el, 0.076, 0.062, 8, p.armour, false);
    b.cone_smooth_between(
        r_sh.lerp(r_el, 0.50),
        r_sh.lerp(r_el, 0.62),
        0.070,
        0.070,
        8,
        p.bronze_dark,
        false,
    );
    b.sphere_smooth(r_el, 0.064, 8, 5, p.armour_dark, false);
    b.cone_smooth_between(r_el, r_wr, 0.060, 0.048, 8, p.armour, false);
    let fore = (r_wr - r_el).normalize_or_zero();
    b.cone_smooth_between(
        r_wr - fore * 0.055,
        r_wr + fore * 0.012,
        0.060,
        0.055,
        8,
        p.bronze_dark,
        false,
    );
    b.box_full(
        vec3(0.335, 1.120, 0.305),
        vec3(0.085, 0.095, 0.110),
        p.skin_dark,
    );
    b.box_full(vec3(0.335, 1.115, 0.368), vec3(0.075, 0.060, 0.060), p.skin);

    add_disruptor(b, p, vec3(0.335, 1.170, 0.440));
}

fn add_disruptor(b: &mut MeshBuilder, p: &KlingonPalette, center: Vec3) {
    // Squared TOS disruptor body with a short flared barrel.
    b.box_full(center, vec3(0.060, 0.075, 0.240), p.armour_dark);
    b.box_full(
        center + vec3(0.0, 0.010, -0.020),
        vec3(0.074, 0.048, 0.150),
        p.armour,
    );
    b.box_full(
        center + vec3(0.0, 0.045, -0.045),
        vec3(0.022, 0.026, 0.090),
        p.bronze_dark,
    );
    b.cylinder_smooth_between(
        center + vec3(0.0, 0.0, 0.120),
        center + vec3(0.0, 0.0, 0.268),
        0.024,
        8,
        p.blade_dark,
        false,
    );
    b.cylinder_smooth_between(
        center + vec3(0.0, 0.0, 0.210),
        center + vec3(0.0, 0.0, 0.232),
        0.030,
        8,
        p.bronze_dark,
        false,
    );
    b.sphere_smooth(center + vec3(0.0, 0.0, 0.272), 0.016, 6, 4, p.energy, true);
    // Grip, trigger guard and side fins.
    b.box_full(
        center + vec3(0.0, -0.090, -0.045),
        vec3(0.040, 0.100, 0.050),
        p.leather,
    );
    b.box_full(
        center + vec3(0.0, -0.055, 0.005),
        vec3(0.050, 0.014, 0.070),
        p.armour_dark,
    );
    for side in [-1.0f32, 1.0] {
        b.box_full(
            center + vec3(side * 0.039, 0.010, -0.030),
            vec3(0.012, 0.040, 0.085),
            p.bronze_dark,
        );
    }
}

fn build_klingon_head(b: &mut MeshBuilder, p: &KlingonPalette) {
    let c = vec3(0.0, 1.655, 0.010);
    b.sphere_smooth(c, 0.118, 12, 7, p.skin, false);

    // Heavy jaw, chin and goatee.
    b.box_full(
        vec3(0.0, 1.585, 0.055),
        vec3(0.145, 0.090, 0.120),
        p.skin_dark,
    );
    b.box_full(vec3(0.0, 1.558, 0.090), vec3(0.090, 0.050, 0.070), p.skin);
    b.box_full(vec3(0.0, 1.548, 0.100), vec3(0.058, 0.040, 0.030), p.hair);

    // Heavy brow and the segmented Klingon forehead ridges.
    b.box_rot(
        vec3(0.0, 1.688, 0.100),
        vec3(0.210, 0.050, 0.055),
        Quat::from_rotation_x(-0.15),
        p.skin_dark,
    );
    for i in 0..3 {
        let y = 1.712 + i as f32 * 0.030;
        let z = 0.098 - i as f32 * 0.012;
        let width = 0.180 - i as f32 * 0.020;
        for side in [-1.0f32, 1.0] {
            b.box_rot(
                vec3(side * 0.045, y, z),
                vec3(width * 0.55, 0.026, 0.045),
                Quat::from_rotation_z(-side * 0.22),
                p.skin_dark,
            );
        }
    }
    b.box_full(
        vec3(0.0, 1.735, 0.078),
        vec3(0.036, 0.060, 0.040),
        p.skin_dark,
    );

    // Eyes, nose, mouth and pointed ears.
    for side in [-1.0f32, 1.0] {
        b.sphere_smooth(vec3(side * 0.045, 1.668, 0.112), 0.016, 6, 4, p.eye, true);
        b.box_full(
            vec3(side * 0.045, 1.666, 0.128),
            vec3(0.016, 0.012, 0.008),
            p.armour_dark,
        );
        b.cone_smooth_between(
            vec3(side * 0.112, 1.645, 0.0),
            vec3(side * 0.140, 1.685, -0.010),
            0.032,
            0.006,
            5,
            p.skin,
            false,
        );
    }
    b.box_rot(
        vec3(0.0, 1.635, 0.118),
        vec3(0.040, 0.075, 0.045),
        Quat::from_rotation_x(0.20),
        p.skin,
    );
    b.box_full(
        vec3(0.0, 1.585, 0.118),
        vec3(0.078, 0.012, 0.020),
        p.armour_dark,
    );

    // Slicked-back dark hair cap plus a short ponytail.
    b.sphere_sector_smooth(
        vec3(0.0, 1.670, -0.025),
        0.122,
        12,
        4,
        0.0,
        1.50,
        p.hair,
        false,
    );
    b.cone_smooth_between(
        vec3(0.0, 1.640, -0.120),
        vec3(0.0, 1.480, -0.160),
        0.042,
        0.024,
        6,
        p.hair,
        false,
    );
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.108, 1.610, -0.030),
            vec3(0.028, 0.110, 0.070),
            p.hair,
        );
    }
}

fn add_batleth(b: &mut MeshBuilder, p: &KlingonPalette) {
    let mut bat = MeshBuilder::new();

    // Central grip and guard.
    bat.box_full(Vec3::ZERO, vec3(0.120, 0.048, 0.055), p.leather);
    bat.box_full(
        vec3(0.0, 0.046, 0.0),
        vec3(0.190, 0.030, 0.050),
        p.blade_dark,
    );
    for side in [-1.0f32, 1.0] {
        bat.box_full(
            vec3(side * 0.072, 0.020, 0.0),
            vec3(0.040, 0.062, 0.058),
            p.bronze_dark,
        );
    }

    // Two swept blades, built as a chain of tangent boxes along a quadratic
    // curve so the crescent reads clearly against the sky.
    for side in [-1.0f32, 1.0] {
        let p0 = vec3(side * 0.060, 0.040, 0.0);
        let p1 = vec3(side * 0.300, -0.105, 0.0);
        let p2 = vec3(side * 0.455, 0.300, 0.0);
        let steps = 4;
        let mut prev = p0;
        for i in 1..=steps {
            let t = i as f32 / steps as f32;
            let q = p0 * (1.0 - t) * (1.0 - t) + p1 * (2.0 * (1.0 - t) * t) + p2 * (t * t);
            let mid = prev.lerp(q, 0.5);
            let seg = q - prev;
            let len = seg.length();
            let tangent = seg.normalize_or_zero();
            let rot =
                Quat::from_rotation_z(tangent.y.atan2(tangent.x) - std::f32::consts::FRAC_PI_2);
            let width = 0.090 - 0.026 * t;
            let color = if i % 2 == 0 { p.blade } else { p.blade_dark };
            bat.box_rot(mid, vec3(width, len + 0.012, 0.040), rot, color);
            prev = q;
        }

        // Pointed tip continuing the final tangent.
        let tip_dir = (p2 - prev).normalize_or_zero();
        let tip = p2 + tip_dir * 0.135;
        bat.cone_smooth_between(p2, tip, 0.034, 0.004, 6, p.blade, false);

        // Inner barb near the handle.
        let barb = p0 + vec3(side * 0.050, 0.085, 0.0);
        bat.cone_smooth_between(p0, barb, 0.026, 0.004, 5, p.blade_dark, false);
    }

    // Strapped high on the back, tilted slightly for a more alien silhouette.
    let mat = Mat4::from_translation(vec3(0.0, 1.300, -0.280)) * Mat4::from_rotation_z(-0.10);
    b.append(&bat, mat);
}

/// A flickering hard-light Rimmer decoy for the Hologram Decoy ability.
#[allow(dead_code)]
pub fn build_rimmer_decoy() -> Mesh {
    let mut b = MeshBuilder::new();
    let holo = Color::new(0.22, 0.78, 1.0, 0.65);
    let bright = Color::new(0.65, 1.0, 1.0, 0.82);
    let dark = Color::new(0.08, 0.42, 0.68, 0.6);

    // Boots and legs.
    for side in [-1.0f32, 1.0] {
        b.box_full(vec3(side * 0.13, 0.09, 0.02), vec3(0.18, 0.16, 0.30), dark);
        b.box_full(vec3(side * 0.13, 0.48, 0.0), vec3(0.15, 0.72, 0.18), holo);
    }
    // Torso, jacket and shoulders.
    b.box_full(vec3(0.0, 1.15, 0.0), vec3(0.48, 0.56, 0.26), holo);
    b.box_full(vec3(0.0, 1.43, 0.0), vec3(0.62, 0.15, 0.30), bright);
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.12, 1.22, 0.145),
            vec3(0.16, 0.38, 0.025),
            bright,
        );
        b.box_full(vec3(side * 0.35, 1.13, 0.0), vec3(0.12, 0.52, 0.15), holo);
        b.sphere_smooth(vec3(side * 0.35, 0.86, 0.0), 0.075, 8, 4, bright, false);
    }
    // Scanline bands.
    for y in [0.98f32, 1.20, 1.38] {
        b.box_full(vec3(0.0, y, 0.0), vec3(0.52, 0.012, 0.28), bright);
    }
    // Neck, head and cap.
    b.cylinder_smooth_between(
        vec3(0.0, 1.48, 0.0),
        vec3(0.0, 1.57, 0.0),
        0.075,
        8,
        dark,
        false,
    );
    b.sphere_smooth(vec3(0.0, 1.67, 0.0), 0.145, 10, 6, holo, false);
    b.box_full(vec3(0.0, 1.78, 0.0), vec3(0.31, 0.08, 0.29), bright);
    b.box_full(vec3(0.0, 1.745, 0.17), vec3(0.31, 0.03, 0.12), dark);
    // A holographic emitter ring at the feet.
    b.cylinder_smooth_between(
        vec3(0.0, 0.015, 0.0),
        vec3(0.0, 0.03, 0.0),
        0.40,
        18,
        bright,
        true,
    );

    b.dynamic_mesh(None)
}

/// A Red Dwarf Canary survivor in yellow overalls and a hard hat, about
/// 1.9 m tall with the hat, origin at the feet and facing +Z.
#[allow(dead_code)]
pub fn build_canary() -> Mesh {
    let mut b = MeshBuilder::new();
    let yellow = col(206, 158, 42);
    let yellow_dark = col(150, 108, 24);
    let yellow_light = col(236, 196, 78);
    let skin = col(196, 154, 116);
    let skin_dark = col(152, 112, 82);
    let boot = col(48, 40, 32);
    let belt = col(72, 66, 54);
    let badge = Color::new(0.9, 0.22, 0.12, 1.0);

    for side in [-1.0f32, 1.0] {
        b.box_full(vec3(side * 0.13, 0.07, 0.03), vec3(0.18, 0.14, 0.30), boot);
        b.box_full(vec3(side * 0.13, 0.46, 0.0), vec3(0.16, 0.70, 0.18), yellow);
        b.box_full(
            vec3(side * 0.13, 0.58, 0.095),
            vec3(0.12, 0.16, 0.02),
            yellow_dark,
        );
    }

    b.box_full(vec3(0.0, 1.13, 0.0), vec3(0.46, 0.58, 0.26), yellow);
    b.box_full(vec3(0.0, 1.24, 0.14), vec3(0.30, 0.34, 0.03), yellow_light);
    b.box_full(vec3(0.0, 1.28, 0.165), vec3(0.18, 0.12, 0.02), yellow_dark);
    b.box_full(vec3(0.0, 0.84, 0.0), vec3(0.48, 0.10, 0.28), belt);
    b.box_full(vec3(0.0, 0.84, 0.15), vec3(0.10, 0.08, 0.03), yellow_light);

    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.14, 1.18, 0.145),
            vec3(0.10, 0.44, 0.03),
            yellow_dark,
        );
        b.box_full(vec3(side * 0.31, 1.12, 0.0), vec3(0.12, 0.48, 0.14), yellow);
        b.sphere_smooth(vec3(side * 0.31, 0.84, 0.0), 0.07, 8, 4, skin, false);
    }

    b.cylinder_smooth_between(
        vec3(0.0, 1.42, 0.0),
        vec3(0.0, 1.51, 0.0),
        0.07,
        8,
        skin_dark,
        false,
    );
    b.sphere_smooth(vec3(0.0, 1.60, 0.0), 0.14, 10, 6, skin, false);
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.055, 1.625, 0.13),
            vec3(0.028, 0.028, 0.02),
            boot,
        );
    }

    b.cylinder_smooth_between(
        vec3(0.0, 1.725, 0.0),
        vec3(0.0, 1.75, 0.0),
        0.205,
        14,
        yellow_light,
        false,
    );
    b.sphere_smooth(vec3(0.0, 1.75, 0.0), 0.15, 10, 5, yellow, false);
    b.box_full(vec3(0.0, 1.79, 0.0), vec3(0.05, 0.06, 0.27), yellow_dark);
    b.box_full(vec3(0.0, 1.78, 0.17), vec3(0.10, 0.08, 0.07), belt);
    b.box_full(
        vec3(0.0, 1.78, 0.21),
        vec3(0.07, 0.05, 0.015),
        Color::new(1.0, 0.9, 0.55, 1.0),
    );
    b.box_full(vec3(0.10, 1.30, 0.165), vec3(0.07, 0.07, 0.01), badge);

    b.dynamic_mesh(None)
}

// ---------------------------------------------------------------------------
// Romulan scout and commander (Star Trek TOS homage)
// ---------------------------------------------------------------------------

struct RomulanPalette {
    uniform: Color,
    uniform_light: Color,
    uniform_dark: Color,
    bronze: Color,
    bronze_dark: Color,
    leather: Color,
    skin: Color,
    skin_dark: Color,
    helmet: Color,
    helmet_light: Color,
    cape: Color,
    cape_trim: Color,
    eye: Color,
    energy: Color,
}

fn romulan_palette() -> RomulanPalette {
    RomulanPalette {
        uniform: col(58, 65, 45),
        uniform_light: col(92, 99, 68),
        uniform_dark: col(32, 36, 25),
        bronze: col(154, 112, 54),
        bronze_dark: col(98, 68, 31),
        leather: col(44, 38, 28),
        skin: col(174, 150, 121),
        skin_dark: col(136, 112, 89),
        helmet: col(66, 61, 43),
        helmet_light: col(104, 91, 60),
        cape: col(48, 54, 38),
        cape_trim: col(146, 104, 48),
        eye: Color::new(0.92, 0.82, 0.55, 1.0),
        energy: Color::new(0.45, 1.0, 0.45, 1.0),
    }
}

/// A compact TOS-era Romulan scout, about 1.84 m tall with its helmet crest.
/// Origin at the feet, facing +Z, matching the Dalek and Klingon conventions.
pub fn build_romulan_scout() -> Mesh {
    build_romulan(false)
}

/// The ornate commander variant: taller crest, shoulder mantle and cape.
pub fn build_romulan_commander() -> Mesh {
    build_romulan(true)
}

fn build_romulan(commander: bool) -> Mesh {
    let p = romulan_palette();
    let mut b = MeshBuilder::new();

    build_romulan_legs(&mut b, &p, commander);
    build_romulan_torso(&mut b, &p, commander);
    build_romulan_arms(&mut b, &p, commander);
    build_romulan_head(&mut b, &p, commander);
    if commander {
        add_romulan_cape(&mut b, &p);
    }

    b.dynamic_mesh(None)
}

fn build_romulan_legs(b: &mut MeshBuilder, p: &RomulanPalette, commander: bool) {
    for side in [-1.0f32, 1.0] {
        let x = side * 0.13;

        // Soft boots with a bronze toe cap and an ankle strap.
        b.box_full(vec3(x, 0.035, 0.040), vec3(0.170, 0.070, 0.300), p.leather);
        b.box_full(
            vec3(x, 0.085, 0.075),
            vec3(0.150, 0.055, 0.220),
            p.uniform_dark,
        );
        b.box_full(vec3(x, 0.075, 0.215), vec3(0.145, 0.075, 0.100), p.leather);
        b.box_full(
            vec3(x, 0.045, 0.255),
            vec3(0.130, 0.030, 0.050),
            p.bronze_dark,
        );
        b.frustum_smooth(
            vec3(x, 0.100, -0.005),
            0.072,
            0.065,
            0.340,
            10,
            p.uniform,
            false,
            false,
        );
        b.cylinder_smooth_between(
            vec3(x, 0.430, -0.005),
            vec3(x, 0.465, -0.005),
            0.078,
            10,
            p.bronze_dark,
            false,
        );
        b.box_full(vec3(x, 0.290, 0.072), vec3(0.085, 0.022, 0.020), p.bronze);

        // Knee guard and thigh plate with bronze piping.
        b.box_full(
            vec3(x, 0.530, 0.015),
            vec3(0.135, 0.115, 0.135),
            p.uniform_dark,
        );
        b.box_rot(
            vec3(x, 0.545, 0.075),
            vec3(0.115, 0.085, 0.045),
            Quat::from_rotation_x(-0.20),
            p.bronze_dark,
        );
        b.cone_smooth_between(
            vec3(x, 0.580, 0.0),
            vec3(x, 0.940, 0.0),
            0.082,
            0.098,
            10,
            p.uniform,
            false,
        );
        b.box_rot(
            vec3(x, 0.780, 0.090),
            vec3(0.120, 0.220, 0.030),
            Quat::from_rotation_x(-0.06),
            p.uniform_light,
        );
        for y in [0.700f32, 0.840] {
            b.box_full(vec3(x, y, 0.108), vec3(0.025, 0.025, 0.012), p.bronze);
        }

        // Commanders wear an armoured thigh plate and a hanging side tassel.
        if commander {
            b.box_rot(
                vec3(x + side * 0.095, 0.820, 0.0),
                vec3(0.055, 0.170, 0.105),
                Quat::from_rotation_z(-side * 0.12),
                p.bronze_dark,
            );
            b.box_full(
                vec3(x + side * 0.115, 0.690, 0.0),
                vec3(0.030, 0.090, 0.075),
                p.cape_trim,
            );
        }
    }
}

fn build_romulan_torso(b: &mut MeshBuilder, p: &RomulanPalette, commander: bool) {
    // Hips, tunic flaps and the wide leather belt.
    b.box_full(vec3(0.0, 0.960, 0.0), vec3(0.310, 0.160, 0.225), p.uniform);
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.105, 0.870, 0.075),
            vec3(0.130, 0.190, 0.040),
            Quat::from_rotation_x(-0.08),
            p.bronze_dark,
        );
    }
    b.box_full(vec3(0.0, 1.045, 0.0), vec3(0.355, 0.085, 0.250), p.leather);
    b.box_full(vec3(0.0, 1.045, 0.132), vec3(0.095, 0.080, 0.030), p.bronze);
    b.box_full(vec3(0.0, 1.045, 0.150), vec3(0.040, 0.045, 0.014), p.energy);
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.125, 1.045, 0.134),
            vec3(0.028, 0.045, 0.016),
            p.bronze_dark,
        );
    }

    // Abdomen and broad chest.
    b.box_full(vec3(0.0, 1.140, 0.0), vec3(0.320, 0.170, 0.235), p.uniform);
    b.box_full(vec3(0.0, 1.310, 0.0), vec3(0.410, 0.300, 0.265), p.uniform);
    b.box_full(
        vec3(0.0, 1.430, 0.0),
        vec3(0.380, 0.075, 0.245),
        p.uniform_light,
    );

    // Front tunic panel with horizontal bronze ribbing.
    b.box_full(
        vec3(0.0, 1.300, 0.142),
        vec3(0.300, 0.245, 0.035),
        p.uniform_dark,
    );
    b.box_full(vec3(0.0, 1.370, 0.162), vec3(0.240, 0.040, 0.018), p.bronze);
    b.box_full(
        vec3(0.0, 1.240, 0.162),
        vec3(0.050, 0.200, 0.015),
        p.uniform_light,
    );
    for i in 0..3 {
        b.box_full(
            vec3(0.0, 1.215 + i as f32 * 0.055, 0.166),
            vec3(0.220, 0.018, 0.014),
            p.bronze_dark,
        );
    }

    // Collar and insignia.
    b.box_full(
        vec3(0.0, 1.485, 0.0),
        vec3(0.260, 0.080, 0.215),
        p.uniform_dark,
    );
    b.box_full(
        vec3(0.0, 1.485, 0.112),
        vec3(0.170, 0.050, 0.028),
        p.bronze_dark,
    );
    b.box_full(
        vec3(-0.075, 1.500, 0.128),
        vec3(0.045, 0.030, 0.014),
        p.bronze,
    );

    // Layered shoulder plates.
    for side in [-1.0f32, 1.0] {
        let x = side * 0.265;
        b.box_rot(
            vec3(x, 1.435, 0.0),
            vec3(0.190, 0.075, 0.250),
            Quat::from_rotation_z(-side * 0.20),
            p.uniform,
        );
        b.box_rot(
            vec3(x + side * 0.035, 1.390, 0.0),
            vec3(0.145, 0.065, 0.230),
            Quat::from_rotation_z(-side * 0.36),
            p.uniform_light,
        );
        b.box_rot(
            vec3(x, 1.478, 0.0),
            vec3(0.165, 0.022, 0.240),
            Quat::from_rotation_z(-side * 0.22),
            p.bronze_dark,
        );
        for z in [-0.070f32, 0.070] {
            b.box_full(
                vec3(x + side * 0.020, 1.470, z + 0.100),
                vec3(0.025, 0.022, 0.014),
                p.bronze,
            );
        }
        if commander {
            b.box_rot(
                vec3(x + side * 0.020, 1.505, 0.0),
                vec3(0.185, 0.030, 0.255),
                Quat::from_rotation_z(-side * 0.24),
                p.cape_trim,
            );
        }
    }
}

fn build_romulan_arms(b: &mut MeshBuilder, p: &RomulanPalette, commander: bool) {
    // Left arm hangs relaxed.
    let l_sh = vec3(-0.250, 1.400, 0.010);
    let l_el = vec3(-0.315, 1.190, 0.020);
    let l_wr = vec3(-0.305, 1.020, 0.060);
    b.sphere_smooth(l_sh, 0.072, 10, 5, p.uniform, false);
    b.cone_smooth_between(l_sh, l_el, 0.066, 0.052, 10, p.uniform, false);
    let l_up = (l_el - l_sh).normalize_or_zero();
    let l_band = l_sh.lerp(l_el, 0.52);
    b.cylinder_smooth_between(
        l_band,
        l_band + l_up * 0.050,
        0.070,
        10,
        p.bronze_dark,
        false,
    );
    b.sphere_smooth(l_el, 0.055, 8, 5, p.uniform_dark, false);
    b.cone_smooth_between(l_el, l_wr, 0.052, 0.044, 10, p.uniform, false);
    let l_fore = (l_wr - l_el).normalize_or_zero();
    b.cylinder_smooth_between(l_wr - l_fore * 0.050, l_wr, 0.058, 10, p.bronze_dark, false);
    b.box_full(
        vec3(-0.305, 0.985, 0.070),
        vec3(0.080, 0.110, 0.090),
        p.skin_dark,
    );
    b.box_full(
        vec3(-0.305, 0.960, 0.105),
        vec3(0.072, 0.070, 0.060),
        p.skin,
    );

    // Right arm bends forward to level a disruptor pistol.
    let r_sh = vec3(0.250, 1.400, 0.010);
    let r_el = vec3(0.315, 1.200, 0.030);
    let r_wr = vec3(0.290, 1.145, 0.230);
    b.sphere_smooth(r_sh, 0.072, 10, 5, p.uniform, false);
    b.cone_smooth_between(r_sh, r_el, 0.066, 0.052, 10, p.uniform, false);
    let r_up = (r_el - r_sh).normalize_or_zero();
    let r_band = r_sh.lerp(r_el, 0.52);
    b.cylinder_smooth_between(
        r_band,
        r_band + r_up * 0.050,
        0.070,
        10,
        p.bronze_dark,
        false,
    );
    b.sphere_smooth(r_el, 0.055, 8, 5, p.uniform_dark, false);
    b.cone_smooth_between(r_el, r_wr, 0.052, 0.044, 10, p.uniform, false);
    let r_fore = (r_wr - r_el).normalize_or_zero();
    b.cylinder_smooth_between(r_wr - r_fore * 0.050, r_wr, 0.058, 10, p.bronze_dark, false);
    b.box_full(
        vec3(0.290, 1.110, 0.280),
        vec3(0.080, 0.100, 0.100),
        p.skin_dark,
    );
    b.box_full(vec3(0.290, 1.105, 0.340), vec3(0.072, 0.060, 0.060), p.skin);

    add_romulan_disruptor(b, p, vec3(0.290, 1.160, 0.425), commander);

    if commander {
        // Commander's braid and cuff rings.
        for side in [-1.0f32, 1.0] {
            b.box_full(
                vec3(side * 0.315, 1.330, 0.030),
                vec3(0.055, 0.020, 0.055),
                p.cape_trim,
            );
        }
    }
}

fn add_romulan_disruptor(b: &mut MeshBuilder, p: &RomulanPalette, center: Vec3, heavy: bool) {
    let s = if heavy { 1.18 } else { 1.0 };

    // Squared TOS body with a short flared barrel and a green emitter.
    b.box_full(
        center,
        vec3(0.055 * s, 0.070 * s, 0.220 * s),
        p.uniform_dark,
    );
    b.box_full(
        center + vec3(0.0, 0.012, -0.020),
        vec3(0.070 * s, 0.045 * s, 0.130 * s),
        p.uniform,
    );
    b.box_full(
        center + vec3(0.0, 0.048, -0.045),
        vec3(0.020, 0.025, 0.080),
        p.bronze_dark,
    );
    for side in [-1.0f32, 1.0] {
        b.box_full(
            center + vec3(side * 0.040 * s, 0.010, -0.030),
            vec3(0.012, 0.040, 0.085),
            p.bronze_dark,
        );
    }
    b.cylinder_smooth_between(
        center + vec3(0.0, 0.0, 0.100),
        center + vec3(0.0, 0.0, 0.250 * s),
        0.022,
        8,
        p.bronze_dark,
        false,
    );
    b.cylinder_smooth_between(
        center + vec3(0.0, 0.0, 0.190),
        center + vec3(0.0, 0.0, 0.215),
        0.030,
        8,
        p.bronze,
        false,
    );
    b.sphere_smooth(
        center + vec3(0.0, 0.0, 0.255 * s),
        0.016,
        6,
        4,
        p.energy,
        true,
    );
    b.box_full(
        center + vec3(0.0, -0.085 * s, -0.040),
        vec3(0.038, 0.100 * s, 0.050),
        p.leather,
    );
    b.box_full(
        center + vec3(0.0, -0.050, 0.005),
        vec3(0.045, 0.014, 0.070),
        p.uniform_dark,
    );
    if heavy {
        b.box_full(
            center + vec3(0.0, 0.035, 0.020),
            vec3(0.032, 0.030, 0.120),
            p.bronze,
        );
        b.sphere_smooth(
            center + vec3(0.0, 0.052, 0.020),
            0.012,
            6,
            3,
            p.energy,
            true,
        );
    }
}

fn build_romulan_head(b: &mut MeshBuilder, p: &RomulanPalette, commander: bool) {
    // Neck and skull.
    b.cylinder_smooth_between(
        vec3(0.0, 1.470, 0.0),
        vec3(0.0, 1.550, 0.0),
        0.070,
        10,
        p.skin_dark,
        false,
    );
    let c = vec3(0.0, 1.655, 0.008);
    b.sphere_smooth(c, 0.107, 12, 6, p.skin, false);

    // Jaw, cheekbones, brow, nose and mouth.
    b.box_full(
        vec3(0.0, 1.590, 0.060),
        vec3(0.130, 0.075, 0.105),
        p.skin_dark,
    );
    b.box_full(vec3(0.0, 1.565, 0.090), vec3(0.075, 0.035, 0.055), p.skin);
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.070, 1.630, 0.075),
            vec3(0.055, 0.030, 0.040),
            Quat::from_rotation_z(-side * 0.18),
            p.skin_dark,
        );
    }
    b.box_rot(
        vec3(0.0, 1.690, 0.095),
        vec3(0.185, 0.040, 0.045),
        Quat::from_rotation_x(-0.12),
        p.skin_dark,
    );
    b.box_rot(
        vec3(0.0, 1.645, 0.108),
        vec3(0.035, 0.065, 0.040),
        Quat::from_rotation_x(0.18),
        p.skin,
    );
    b.box_full(
        vec3(0.0, 1.585, 0.112),
        vec3(0.070, 0.012, 0.018),
        p.uniform_dark,
    );

    // Eyes and the signature pointed ears.
    for side in [-1.0f32, 1.0] {
        b.sphere_smooth(vec3(side * 0.042, 1.665, 0.100), 0.015, 6, 4, p.eye, true);
        b.box_full(
            vec3(side * 0.042, 1.663, 0.114),
            vec3(0.014, 0.010, 0.008),
            p.uniform_dark,
        );
        b.cone_smooth_between(
            vec3(side * 0.100, 1.645, -0.005),
            vec3(side * 0.155, 1.700, -0.015),
            0.030,
            0.005,
            5,
            p.skin,
            false,
        );
    }

    // Helmet cap, brow band and cheek guards.
    b.sphere_sector_smooth(
        vec3(0.0, 1.690, -0.012),
        0.118,
        12,
        4,
        0.0,
        1.62,
        p.helmet,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.112, 1.625),
            (0.126, 1.650),
            (0.126, 1.705),
            (0.114, 1.730),
        ],
        12,
        p.helmet_light,
        false,
        false,
        false,
    );
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.105, 1.630, 0.020),
            vec3(0.030, 0.090, 0.110),
            Quat::from_rotation_z(side * 0.10),
            p.helmet,
        );
    }

    // Swept central crest, with a sloping front and rear fin.
    b.box_rot(
        vec3(0.0, 1.790, -0.010),
        vec3(0.028, 0.085, 0.230),
        Quat::from_rotation_x(0.08),
        p.helmet_light,
    );
    b.box_rot(
        vec3(0.0, 1.770, 0.100),
        vec3(0.026, 0.060, 0.070),
        Quat::from_rotation_x(-0.55),
        p.helmet,
    );
    b.box_rot(
        vec3(0.0, 1.755, -0.135),
        vec3(0.026, 0.090, 0.100),
        Quat::from_rotation_x(0.62),
        p.helmet,
    );
    for z in [-0.080f32, 0.0, 0.080] {
        b.box_full(vec3(0.0, 1.838, z), vec3(0.016, 0.014, 0.020), p.bronze);
    }

    if commander {
        b.box_rot(
            vec3(0.0, 1.865, -0.010),
            vec3(0.026, 0.070, 0.250),
            Quat::from_rotation_x(0.06),
            p.bronze_dark,
        );
        for side in [-1.0f32, 1.0] {
            b.box_rot(
                vec3(side * 0.105, 1.790, -0.030),
                vec3(0.022, 0.060, 0.160),
                Quat::from_rotation_z(-side * 0.45),
                p.helmet_light,
            );
            b.sphere_smooth(
                vec3(side * 0.118, 1.700, 0.070),
                0.014,
                6,
                3,
                p.bronze,
                false,
            );
        }
    }
}

fn add_romulan_cape(b: &mut MeshBuilder, p: &RomulanPalette) {
    // A flared shoulder mantle over the chest.
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.300, 1.240),
            (0.360, 1.320),
            (0.345, 1.400),
            (0.280, 1.470),
        ],
        14,
        p.cape,
        false,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[(0.305, 1.235), (0.315, 1.250), (0.305, 1.265)],
        14,
        p.cape_trim,
        false,
        false,
        false,
    );

    // Layered cape panels hanging behind the legs.
    for (i, y) in [1.180f32, 0.940, 0.700].iter().enumerate() {
        let width = 0.360 + i as f32 * 0.040;
        let z = -0.160 - i as f32 * 0.015;
        b.box_rot(
            vec3(0.0, *y, z),
            vec3(width, 0.260, 0.030),
            Quat::from_rotation_x(0.10),
            p.cape,
        );
        b.box_full(
            vec3(0.0, *y - 0.120, z - 0.015),
            vec3(width * 0.98, 0.025, 0.036),
            p.cape_trim,
        );
    }

    // Ornate shoulder mantle plates and front clasps.
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.310, 1.440, 0.0),
            vec3(0.230, 0.085, 0.300),
            Quat::from_rotation_z(-side * 0.28),
            p.cape,
        );
        b.box_rot(
            vec3(side * 0.330, 1.400, 0.0),
            vec3(0.170, 0.070, 0.270),
            Quat::from_rotation_z(-side * 0.42),
            p.cape_trim,
        );
        b.sphere_smooth(
            vec3(side * 0.080, 1.440, 0.200),
            0.022,
            8,
            4,
            p.bronze,
            false,
        );
    }
}

// ---------------------------------------------------------------------------
// Gorn warrior (Star Trek TOS homage)
// ---------------------------------------------------------------------------

struct GornPalette {
    hide: Color,
    hide_light: Color,
    hide_dark: Color,
    belly: Color,
    scale: Color,
    harness: Color,
    bronze: Color,
    claw: Color,
    eye: Color,
    mouth: Color,
}

fn gorn_palette() -> GornPalette {
    GornPalette {
        hide: col(74, 98, 60),
        hide_light: col(104, 128, 78),
        hide_dark: col(44, 60, 38),
        belly: col(120, 124, 88),
        scale: col(88, 112, 66),
        harness: col(52, 40, 28),
        bronze: col(140, 112, 60),
        claw: col(214, 206, 176),
        eye: Color::new(1.0, 0.72, 0.22, 1.0),
        mouth: Color::new(0.18, 0.06, 0.05, 1.0),
    }
}

/// A bulky reptilian Gorn warrior standing about 2.11 m tall, with a broad
/// tank-like silhouette. Origin at the feet, facing +Z.
pub fn build_gorn_warrior() -> Mesh {
    let p = gorn_palette();
    let mut b = MeshBuilder::new();

    build_gorn_legs(&mut b, &p);
    build_gorn_torso(&mut b, &p);
    build_gorn_arms(&mut b, &p);
    build_gorn_head(&mut b, &p);
    add_gorn_harness(&mut b, &p);
    add_gorn_tail(&mut b, &p);

    b.dynamic_mesh(None)
}

fn build_gorn_legs(b: &mut MeshBuilder, p: &GornPalette) {
    for side in [-1.0f32, 1.0] {
        let x = side * 0.185;

        // Broad three-clawed foot.
        b.box_full(
            vec3(x, 0.055, 0.075),
            vec3(0.250, 0.110, 0.360),
            p.hide_dark,
        );
        b.box_full(vec3(x, 0.100, 0.120), vec3(0.220, 0.070, 0.280), p.hide);
        for i in -1..=1 {
            let cx = x + i as f32 * 0.070;
            b.cone_smooth_between(
                vec3(cx, 0.055, 0.240),
                vec3(cx, 0.030, 0.360),
                0.032,
                0.006,
                6,
                p.claw,
                false,
            );
        }

        // Thick calf and knee.
        b.cone_smooth_between(
            vec3(x, 0.120, -0.010),
            vec3(x, 0.550, 0.0),
            0.105,
            0.090,
            10,
            p.hide,
            false,
        );
        b.sphere_smooth(vec3(x, 0.580, 0.010), 0.105, 10, 5, p.hide, false);
        b.box_rot(
            vec3(x, 0.560, 0.095),
            vec3(0.160, 0.130, 0.040),
            Quat::from_rotation_x(-0.18),
            p.scale,
        );

        // Massive thigh with layered scutes.
        b.cone_smooth_between(
            vec3(x, 0.600, 0.0),
            vec3(x, 1.020, 0.0),
            0.120,
            0.145,
            10,
            p.hide,
            false,
        );
        for (dy, dz) in [(0.720f32, 0.115f32), (0.840, 0.125), (0.950, 0.120)] {
            b.box_full(vec3(x, dy, dz), vec3(0.120, 0.055, 0.035), p.scale);
        }
        b.box_full(
            vec3(x + side * 0.090, 0.800, 0.0),
            vec3(0.035, 0.230, 0.090),
            p.hide_dark,
        );
    }
}

fn build_gorn_torso(b: &mut MeshBuilder, p: &GornPalette) {
    // Hips and belly plate.
    b.box_full(vec3(0.0, 1.030, 0.0), vec3(0.500, 0.200, 0.340), p.hide);
    b.box_full(vec3(0.0, 1.050, 0.155), vec3(0.340, 0.160, 0.060), p.belly);

    // Barrel torso, widest at the chest.
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.280, 1.020),
            (0.360, 1.120),
            (0.430, 1.300),
            (0.460, 1.480),
            (0.380, 1.630),
            (0.260, 1.720),
        ],
        14,
        p.hide,
        false,
        true,
        true,
    );

    // Ventral scutes and a ridge of dorsal plates.
    for i in 0..4 {
        let i = i as f32;
        b.box_full(
            vec3(0.0, 1.120 + i * 0.120, 0.345 - i * 0.006),
            vec3(0.340 - i * 0.030, 0.090, 0.045),
            p.belly,
        );
    }
    for i in 0..4 {
        let i = i as f32;
        b.box_rot(
            vec3(0.0, 1.180 + i * 0.120, -0.340),
            vec3(0.220, 0.070, 0.060),
            Quat::from_rotation_x(-0.30),
            p.scale,
        );
    }

    // Broad shoulders with layered scale caps.
    for side in [-1.0f32, 1.0] {
        let x = side * 0.440;
        b.sphere_smooth(vec3(x, 1.550, 0.0), 0.170, 10, 6, p.hide, false);
        b.box_rot(
            vec3(x + side * 0.020, 1.610, 0.0),
            vec3(0.200, 0.060, 0.260),
            Quat::from_rotation_z(-side * 0.22),
            p.scale,
        );
        b.box_rot(
            vec3(x + side * 0.060, 1.540, 0.0),
            vec3(0.150, 0.050, 0.230),
            Quat::from_rotation_z(-side * 0.38),
            p.hide_dark,
        );
        for z in [-0.080f32, 0.080] {
            b.box_full(
                vec3(x + side * 0.020, 1.600, z),
                vec3(0.060, 0.040, 0.050),
                p.scale,
            );
        }
    }

    // Thick neck.
    b.cylinder_smooth_between(
        vec3(0.0, 1.660, 0.020),
        vec3(0.0, 1.800, 0.030),
        0.120,
        10,
        p.hide_dark,
        false,
    );
}

fn build_gorn_arms(b: &mut MeshBuilder, p: &GornPalette) {
    for side in [-1.0f32, 1.0] {
        let sh = vec3(side * 0.470, 1.530, 0.0);
        let el = vec3(side * 0.570, 1.250, 0.040);
        let wr = vec3(side * 0.540, 1.000, 0.120);

        b.sphere_smooth(sh, 0.140, 10, 5, p.hide, false);
        b.cone_smooth_between(sh, el, 0.125, 0.095, 10, p.hide, false);

        // Upper-arm scutes.
        let up = (el - sh).normalize_or_zero();
        for t in [0.34f32, 0.64] {
            let c = sh.lerp(el, t);
            b.box_rot(
                c + up.cross(Vec3::Y).normalize_or_zero() * side * 0.100,
                vec3(0.060, 0.080, 0.045),
                Quat::from_rotation_arc(Vec3::Y, up),
                p.scale,
            );
        }

        b.sphere_smooth(el, 0.090, 8, 5, p.hide_dark, false);
        b.cone_smooth_between(el, wr, 0.090, 0.075, 10, p.hide, false);

        // Forearm bands.
        let fore = (wr - el).normalize_or_zero();
        for t in [0.30f32, 0.62] {
            let c = el.lerp(wr, t);
            b.cylinder_smooth_between(c, c + fore * 0.035, 0.092, 8, p.scale, false);
        }

        // Heavy hand and three broad claws.
        b.box_full(
            wr + vec3(0.0, -0.050, 0.070),
            vec3(0.140, 0.130, 0.160),
            p.hide_dark,
        );
        for i in -1..=1 {
            let cx = wr.x + i as f32 * 0.045;
            b.cone_smooth_between(
                vec3(cx, wr.y - 0.100, wr.z + 0.130),
                vec3(cx + i as f32 * 0.008, wr.y - 0.160, wr.z + 0.220),
                0.028,
                0.005,
                5,
                p.claw,
                false,
            );
        }
        b.cone_smooth_between(
            wr + vec3(-side * 0.070, -0.050, 0.070),
            wr + vec3(-side * 0.100, -0.120, 0.150),
            0.026,
            0.005,
            5,
            p.claw,
            false,
        );
    }
}

fn build_gorn_head(b: &mut MeshBuilder, p: &GornPalette) {
    let c = vec3(0.0, 1.900, 0.060);
    b.sphere_smooth(c, 0.170, 12, 6, p.hide, false);

    // Tapered snout and jaws.
    b.cone_smooth_between(
        vec3(0.0, 1.870, 0.160),
        vec3(0.0, 1.820, 0.350),
        0.130,
        0.080,
        10,
        p.hide,
        false,
    );
    b.box_full(
        vec3(0.0, 1.840, 0.230),
        vec3(0.200, 0.100, 0.120),
        p.hide_dark,
    );
    b.box_full(vec3(0.0, 1.795, 0.250), vec3(0.170, 0.050, 0.100), p.mouth);
    for i in -2..=2 {
        let x = i as f32 * 0.035;
        b.cone_smooth_between(
            vec3(x, 1.775, 0.325),
            vec3(x, 1.800, 0.330),
            0.012,
            0.002,
            4,
            p.claw,
            false,
        );
    }

    // Amber eyes under heavy brow ridges and nostril bumps.
    for side in [-1.0f32, 1.0] {
        b.sphere_smooth(vec3(side * 0.085, 1.940, 0.190), 0.030, 8, 4, p.eye, true);
        b.box_rot(
            vec3(side * 0.090, 1.975, 0.190),
            vec3(0.080, 0.035, 0.060),
            Quat::from_rotation_z(-side * 0.20),
            p.hide_dark,
        );
        b.sphere_smooth(
            vec3(side * 0.040, 1.855, 0.330),
            0.012,
            6,
            3,
            p.hide_dark,
            false,
        );
        b.cone_smooth_between(
            vec3(side * 0.150, 1.840, 0.020),
            vec3(side * 0.230, 1.790, -0.020),
            0.045,
            0.008,
            5,
            p.hide_dark,
            false,
        );
    }

    // Low dorsal head crest.
    for i in 0..3 {
        let i = i as f32;
        b.box_rot(
            vec3(0.0, 2.055 - i * 0.050, 0.020 - i * 0.045),
            vec3(0.120 - i * 0.020, 0.055, 0.080),
            Quat::from_rotation_x(-0.35),
            p.scale,
        );
    }
    b.cone_smooth_between(
        vec3(0.0, 2.050, -0.060),
        vec3(0.0, 2.110, -0.110),
        0.035,
        0.006,
        6,
        p.claw,
        false,
    );
    b.box_full(
        vec3(0.0, 1.895, 0.215),
        vec3(0.140, 0.045, 0.035),
        p.hide_light,
    );
}

fn add_gorn_harness(b: &mut MeshBuilder, p: &GornPalette) {
    // Belt and central buckle.
    b.box_full(vec3(0.0, 1.045, 0.0), vec3(0.520, 0.120, 0.370), p.harness);
    b.box_full(vec3(0.0, 1.045, 0.195), vec3(0.130, 0.100, 0.030), p.bronze);

    // Diagonal chest straps crossing at a bronze ring.
    for side in [-1.0f32, 1.0] {
        b.box_rot(
            vec3(side * 0.105, 1.350, 0.410),
            vec3(0.100, 0.550, 0.030),
            Quat::from_rotation_z(-side * 0.55),
            p.harness,
        );
        b.box_rot(
            vec3(side * 0.140, 1.360, -0.395),
            vec3(0.090, 0.520, 0.030),
            Quat::from_rotation_z(side * 0.48),
            p.harness,
        );
    }
    b.sphere_smooth(vec3(0.0, 1.365, 0.425), 0.045, 10, 5, p.bronze, false);
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.230, 1.270, 0.390),
            vec3(0.055, 0.055, 0.030),
            p.bronze,
        );
        b.box_full(
            vec3(side * 0.270, 1.120, -0.370),
            vec3(0.045, 0.045, 0.030),
            p.bronze,
        );
    }
}

fn add_gorn_tail(b: &mut MeshBuilder, p: &GornPalette) {
    let base = vec3(0.0, 1.020, -0.220);
    let p1 = vec3(0.0, 0.820, -0.480);
    let p2 = vec3(0.0, 0.520, -0.620);
    let p3 = vec3(0.0, 0.250, -0.600);

    b.cone_smooth_between(base, p1, 0.130, 0.100, 8, p.hide, false);
    b.cone_smooth_between(p1, p2, 0.100, 0.070, 8, p.hide, false);
    b.cone_smooth_between(p2, p3, 0.070, 0.035, 8, p.hide_dark, false);
    b.cone_smooth_between(
        p3,
        p3 + vec3(0.0, -0.030, -0.120),
        0.035,
        0.008,
        6,
        p.hide_dark,
        false,
    );
    for t in [0.35f32, 0.65] {
        let c = p1.lerp(p2, t);
        b.box_rot(
            c + vec3(0.0, 0.050, 0.0),
            vec3(0.090, 0.040, 0.060),
            Quat::from_rotation_x(-0.35),
            p.scale,
        );
    }
}

// ---------------------------------------------------------------------------
// Support drones
// ---------------------------------------------------------------------------

/// Kryten's little floating repair drone: rounded white shell, green hover
/// ring, two articulated tool arms and green/white status lights.
#[allow(dead_code)]
pub fn build_kryten_drone() -> Mesh {
    let mut b = MeshBuilder::new();
    let shell = col(214, 218, 206);
    let shell_dark = col(120, 132, 120);
    let metal = col(70, 78, 74);
    let green = Color::new(0.35, 1.0, 0.5, 1.0);
    let white = Color::new(0.92, 1.0, 0.94, 1.0);

    // Hover ring with an emissive underside band.
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.260, 0.160),
            (0.340, 0.190),
            (0.340, 0.230),
            (0.260, 0.260),
        ],
        14,
        metal,
        false,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[(0.265, 0.165), (0.270, 0.175), (0.265, 0.185)],
        14,
        green,
        true,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[(0.200, 0.150), (0.250, 0.160)],
        14,
        green,
        true,
        false,
        false,
    );

    // Rounded body shell.
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.100, 0.300),
            (0.200, 0.360),
            (0.250, 0.460),
            (0.250, 0.620),
            (0.200, 0.740),
            (0.110, 0.800),
        ],
        14,
        shell,
        false,
        true,
        true,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[(0.252, 0.520), (0.262, 0.540), (0.252, 0.560)],
        14,
        shell_dark,
        false,
        false,
        false,
    );

    // Face plate and sensor eye.
    b.sphere_smooth(vec3(0.0, 0.580, 0.200), 0.100, 8, 4, metal, false);
    b.sphere_smooth(vec3(0.0, 0.600, 0.270), 0.035, 6, 4, green, true);
    b.sphere_smooth(vec3(-0.050, 0.630, 0.258), 0.012, 6, 3, white, true);

    // Antenna mast.
    b.cylinder_smooth_between(
        vec3(0.0, 0.790, 0.0),
        vec3(0.0, 0.870, 0.0),
        0.012,
        6,
        metal,
        false,
    );
    b.sphere_smooth(vec3(0.0, 0.880, 0.0), 0.022, 6, 4, green, true);

    // Two little tool arms.
    for side in [-1.0f32, 1.0] {
        let a = vec3(side * 0.220, 0.550, 0.050);
        let e = vec3(side * 0.310, 0.480, 0.150);
        b.sphere_smooth(a, 0.040, 6, 3, metal, false);
        b.cone_smooth_between(a, e, 0.025, 0.018, 5, metal, false);
        b.cone_smooth_between(
            e,
            e + vec3(side * 0.040, -0.050, 0.040),
            0.018,
            0.006,
            4,
            metal,
            false,
        );
        b.sphere_smooth(
            e + vec3(side * 0.005, -0.010, 0.030),
            0.014,
            6,
            3,
            green,
            true,
        );
    }

    // White status pips around the shell.
    for i in 0..2 {
        let a = i as f32 / 2.0 * std::f32::consts::TAU + 0.5;
        b.sphere_smooth(
            vec3(a.cos() * 0.248, 0.680, a.sin() * 0.248),
            0.012,
            6,
            3,
            white,
            true,
        );
    }

    b.dynamic_mesh(None)
}

/// Friendly boxy cargo escort drone with a hover skirt and amber/cyan lights.
#[allow(dead_code)]
pub fn build_escort_drone() -> Mesh {
    let mut b = MeshBuilder::new();
    let shell = col(196, 198, 190);
    let shell_dark = col(88, 96, 102);
    let metal = col(64, 72, 78);
    let amber = Color::new(1.0, 0.66, 0.16, 1.0);
    let cyan = Color::new(0.30, 0.90, 1.0, 1.0);

    // Hover skirt and cyan glow band.
    b.lathe_smooth(
        Vec3::ZERO,
        &[
            (0.300, 0.120),
            (0.380, 0.150),
            (0.380, 0.190),
            (0.300, 0.220),
        ],
        14,
        metal,
        false,
        false,
        false,
    );
    b.lathe_smooth(
        Vec3::ZERO,
        &[(0.305, 0.125), (0.315, 0.138), (0.305, 0.150)],
        14,
        cyan,
        true,
        false,
        false,
    );

    // Boxy central cargo body, top hatch and front sensor panel.
    b.box_full(vec3(0.0, 0.400, 0.0), vec3(0.420, 0.300, 0.380), shell);
    b.box_full(vec3(0.0, 0.570, 0.0), vec3(0.300, 0.100, 0.280), shell_dark);
    b.box_full(vec3(0.0, 0.400, 0.195), vec3(0.300, 0.180, 0.030), metal);
    b.sphere_smooth(vec3(0.0, 0.460, 0.215), 0.030, 8, 4, cyan, true);

    // Clamp pods with amber marker strips.
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.270, 0.400, 0.0),
            vec3(0.120, 0.220, 0.300),
            shell_dark,
        );
        b.box_full(
            vec3(side * 0.270, 0.530, 0.0),
            vec3(0.100, 0.030, 0.260),
            amber,
        );
        b.box_full(
            vec3(side * 0.270, 0.310, 0.0),
            vec3(0.100, 0.030, 0.260),
            metal,
        );
        b.cylinder_smooth_between(
            vec3(side * 0.150, 0.100, 0.0),
            vec3(side * 0.150, 0.160, 0.0),
            0.050,
            8,
            metal,
            false,
        );
        b.sphere_smooth(vec3(side * 0.150, 0.100, 0.0), 0.026, 6, 3, cyan, true);
    }

    // Top canister, dome cap and antenna.
    b.cylinder_smooth_between(
        vec3(0.0, 0.600, 0.0),
        vec3(0.0, 0.720, 0.0),
        0.100,
        10,
        shell,
        false,
    );
    b.sphere_sector_smooth(
        vec3(0.0, 0.720, 0.0),
        0.100,
        10,
        3,
        0.0,
        1.55,
        shell_dark,
        false,
    );
    b.cylinder_smooth_between(
        vec3(0.120, 0.720, 0.0),
        vec3(0.150, 0.860, 0.0),
        0.008,
        5,
        metal,
        false,
    );
    b.sphere_smooth(vec3(0.150, 0.870, 0.0), 0.018, 6, 4, cyan, true);

    // Amber running lights around the cargo body.
    for (x, z) in [(-0.180f32, 0.198f32), (0.180, 0.198)] {
        b.sphere_smooth(vec3(x, 0.520, z), 0.014, 6, 3, amber, true);
    }
    for side in [-1.0f32, 1.0] {
        b.box_full(
            vec3(side * 0.215, 0.400, 0.195),
            vec3(0.030, 0.120, 0.012),
            amber,
        );
    }

    b.dynamic_mesh(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dalek_meshes_fit_u16_and_triangle_budget() {
        let mut total_tris = 0usize;
        for kind in EnemyKind::ALL {
            if kind.faction() != Faction::Dalek {
                continue;
            }
            let mesh = build_dalek(kind);
            let tris = mesh.indices.len() / 3;
            total_tris += tris;
            println!(
                "{:<22} {:>6} verts {:>6} tris",
                kind.name(),
                mesh.vertices.len(),
                tris
            );
            assert!(
                mesh.vertices.len() <= u16::MAX as usize,
                "{} exceeds the u16 vertex limit",
                kind.name()
            );
        }
        println!("TOTAL {total_tris} tris");
        // Eight full Dalek models now share the prebuilt mesh budget.
        assert!(total_tris < 150_000, "total Dalek triangle budget exceeded");

        let mut lod_tris = 0usize;
        for kind in EnemyKind::ALL {
            if kind.faction() != Faction::Dalek {
                continue;
            }
            let mesh = build_dalek_lod(kind);
            let tris = mesh.indices.len() / 3;
            lod_tris += tris;
            assert!(
                mesh.vertices.len() <= u16::MAX as usize,
                "{} LOD exceeds the u16 vertex limit",
                kind.name()
            );
        }
        println!("LOD TOTAL {lod_tris} tris");
        assert!(lod_tris < 12_000, "LOD Dalek triangle budget exceeded");

        let phaser = build_phaser();
        println!(
            "{:<22} {:>6} verts {:>6} tris",
            "TYPE-II PHASER",
            phaser.vertices.len(),
            phaser.indices.len() / 3
        );
        assert!(phaser.vertices.len() <= u16::MAX as usize);
    }

    #[test]
    fn canary_mesh_fits_the_budget() {
        let canary = build_canary();
        let tris = canary.indices.len() / 3;
        println!(
            "{:<22} {:>6} verts {:>6} tris",
            "CANARY",
            canary.vertices.len(),
            tris
        );
        assert!(canary.vertices.len() <= u16::MAX as usize);
        assert!(tris < 2_000, "Canary triangle budget exceeded");
    }

    #[test]
    fn salvage_crate_fits_the_budget() {
        let crate_mesh = build_salvage_crate();
        let tris = crate_mesh.indices.len() / 3;
        assert!(crate_mesh.vertices.len() <= u16::MAX as usize);
        assert!(tris < 1_000, "salvage crate triangle budget exceeded");
    }

    #[test]
    fn faction_taxonomy_is_explicit() {
        assert_eq!(EnemyKind::Klingon.faction(), Faction::Klingon);
        assert_eq!(EnemyKind::RomulanScout.faction(), Faction::Romulan);
        assert_eq!(EnemyKind::RomulanCommander.faction(), Faction::Romulan);
        assert_eq!(EnemyKind::GornWarrior.faction(), Faction::Gorn);
        assert_eq!(EnemyKind::Drone.faction(), Faction::Dalek);
        assert!(Faction::Klingon.is_trek());
        assert!(Faction::Romulan.is_trek());
        assert!(Faction::Gorn.is_trek());
        assert!(!Faction::Dalek.is_trek());

        assert_eq!(EnemyKind::ALL.len(), 18);
        assert_eq!(EnemyKind::RomulanScout.index(), 9);
        assert_eq!(EnemyKind::RomulanCommander.index(), 10);
        assert_eq!(EnemyKind::GornWarrior.index(), 11);
        assert_eq!(EnemyKind::Polymorph.index(), 12);
        assert_eq!(EnemyKind::Simulant.index(), 13);
        assert_eq!(EnemyKind::Gelf.index(), 14);
        assert_eq!(EnemyKind::WaxDroid.index(), 15);
        assert_eq!(EnemyKind::Skutter.index(), 16);
        assert_eq!(EnemyKind::Inquisitor.index(), 17);
        assert_eq!(EnemyKind::RomulanScout.name(), "ROMULAN SCOUT");
        assert_eq!(EnemyKind::RomulanCommander.name(), "ROMULAN COMMANDER");
        assert_eq!(EnemyKind::GornWarrior.name(), "GORN WARRIOR");
        assert_eq!(EnemyKind::Inquisitor.name(), "THE INQUISITOR");
        assert_eq!(EnemyKind::Inquisitor.faction(), Faction::RedDwarf);
        assert!(!Faction::RedDwarf.is_trek());
        for (i, kind) in EnemyKind::ALL.iter().enumerate() {
            assert_eq!(kind.index(), i, "{} index mismatch", kind.name());
        }
    }

    fn mesh_bounds(mesh: &Mesh) -> (f32, f32) {
        let min_y = mesh
            .vertices
            .iter()
            .map(|v| v.position.y)
            .fold(f32::INFINITY, f32::min);
        let max_y = mesh
            .vertices
            .iter()
            .map(|v| v.position.y)
            .fold(f32::NEG_INFINITY, f32::max);
        (min_y, max_y)
    }

    fn assert_mesh_budget(name: &str, mesh: &Mesh, tris: std::ops::RangeInclusive<usize>) {
        let tri_count = mesh.indices.len() / 3;
        println!(
            "{:<22} {:>6} verts {:>6} tris",
            name,
            mesh.vertices.len(),
            tri_count
        );
        assert!(!mesh.vertices.is_empty(), "{name} mesh has no vertices");
        assert!(!mesh.indices.is_empty(), "{name} mesh has no triangles");
        assert!(
            mesh.vertices.len() <= u16::MAX as usize,
            "{name} exceeds the u16 vertex limit"
        );
        assert!(
            tris.contains(&tri_count),
            "{name} triangle budget exceeded: {tri_count}"
        );
    }

    #[test]
    fn romulan_models_fit_u16_and_triangle_budget() {
        let scout = build_romulan_scout();
        assert_mesh_budget("ROMULAN SCOUT", &scout, 2_000..=3_500);
        let (min_y, max_y) = mesh_bounds(&scout);
        println!("ROMULAN SCOUT bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y.abs() < 0.02, "Romulan feet not at y=0: {min_y}");
        assert!(
            (1.72..=1.90).contains(&max_y),
            "Romulan scout height out of range: {max_y}"
        );

        let commander = build_romulan_commander();
        assert_mesh_budget("ROMULAN COMMANDER", &commander, 2_500..=4_000);
        let (min_y, max_y) = mesh_bounds(&commander);
        println!("ROMULAN COMMANDER bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y.abs() < 0.02, "Commander feet not at y=0: {min_y}");
        assert!(
            (1.75..=1.98).contains(&max_y),
            "Romulan commander height out of range: {max_y}"
        );
    }

    #[test]
    fn gorn_warrior_fits_u16_and_triangle_budget() {
        let mesh = build_gorn_warrior();
        assert_mesh_budget("GORN WARRIOR", &mesh, 2_500..=4_500);
        let (min_y, max_y) = mesh_bounds(&mesh);
        println!("GORN WARRIOR bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y.abs() < 0.02, "Gorn feet not at y=0: {min_y}");
        assert!(
            (2.02..=2.20).contains(&max_y),
            "Gorn height out of range: {max_y}"
        );
    }

    #[test]
    fn support_drones_fit_u16_and_triangle_budget() {
        let kryten = build_kryten_drone();
        assert_mesh_budget("KRYTEN DRONE", &kryten, 400..=800);
        let (min_y, max_y) = mesh_bounds(&kryten);
        println!("KRYTEN DRONE bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y >= -0.01, "Kryten drone dips below the floor: {min_y}");
        assert!(
            (0.80..=1.00).contains(&max_y),
            "Kryten drone height out of range: {max_y}"
        );

        let escort = build_escort_drone();
        assert_mesh_budget("ESCORT DRONE", &escort, 400..=800);
        let (min_y, max_y) = mesh_bounds(&escort);
        println!("ESCORT DRONE bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y >= -0.01, "Escort drone dips below the floor: {min_y}");
        assert!(
            (0.80..=1.00).contains(&max_y),
            "Escort drone height out of range: {max_y}"
        );
    }

    #[test]
    fn enemy_dispatch_matches_all_kinds() {
        for kind in EnemyKind::ALL {
            let full = build_enemy(kind);
            let lod = build_enemy_lod(kind);
            assert!(!full.vertices.is_empty(), "{} missing mesh", kind.name());
            assert!(!lod.vertices.is_empty(), "{} missing LOD mesh", kind.name());
            assert!(
                full.vertices.len() <= u16::MAX as usize,
                "{} full mesh exceeds u16",
                kind.name()
            );
            assert!(
                lod.vertices.len() <= u16::MAX as usize,
                "{} LOD mesh exceeds u16",
                kind.name()
            );
        }
    }

    #[test]
    fn klingon_warrior_fits_u16_and_triangle_budget() {
        let mesh = build_klingon();
        let tris = mesh.indices.len() / 3;
        println!(
            "{:<22} {:>6} verts {:>6} tris",
            "KLINGON WARRIOR",
            mesh.vertices.len(),
            tris
        );

        assert!(!mesh.vertices.is_empty(), "Klingon mesh has no vertices");
        assert!(!mesh.indices.is_empty(), "Klingon mesh has no triangles");
        assert!(
            mesh.vertices.len() <= u16::MAX as usize,
            "Klingon mesh exceeds the u16 vertex limit"
        );
        assert!(
            (2_000..=5_000).contains(&tris),
            "Klingon mesh triangle budget exceeded: {tris}"
        );

        let min_y = mesh
            .vertices
            .iter()
            .map(|v| v.position.y)
            .fold(f32::INFINITY, f32::min);
        let max_y = mesh
            .vertices
            .iter()
            .map(|v| v.position.y)
            .fold(f32::NEG_INFINITY, f32::max);
        println!("KLINGON bounds y {min_y:.3}..{max_y:.3}");
        assert!(min_y.abs() < 0.02, "Klingon feet are not at y=0: {min_y}");
        assert!(
            (1.75..=1.90).contains(&max_y),
            "Klingon height out of range: {max_y}"
        );
        assert_eq!(EnemyKind::Klingon.index(), 8);
        assert_eq!(EnemyKind::Klingon.name(), "KLINGON WARRIOR");
    }
}
