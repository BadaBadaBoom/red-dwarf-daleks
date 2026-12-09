use macroquad::prelude::*;

use crate::gfx::MeshBuilder;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DalekKind {
    Drone,
    Silver,
    Special,
    Supreme,
    Recon,
    Heavy,
}

impl DalekKind {
    pub const ALL: [DalekKind; 6] = [
        DalekKind::Drone,
        DalekKind::Silver,
        DalekKind::Special,
        DalekKind::Supreme,
        DalekKind::Recon,
        DalekKind::Heavy,
    ];

    pub fn index(self) -> usize {
        match self {
            DalekKind::Drone => 0,
            DalekKind::Silver => 1,
            DalekKind::Special => 2,
            DalekKind::Supreme => 3,
            DalekKind::Recon => 4,
            DalekKind::Heavy => 5,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            DalekKind::Drone => "DALEK DRONE",
            DalekKind::Silver => "SILVER DALEK",
            DalekKind::Special => "SPECIAL WEAPONS DALEK",
            DalekKind::Supreme => "SUPREME DALEK",
            DalekKind::Recon => "RECON DALEK",
            DalekKind::Heavy => "HEAVY WEAPONS DALEK",
        }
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

fn palette(kind: DalekKind) -> Palette {
    match kind {
        DalekKind::Drone => Palette {
            body: col(151, 96, 47),
            body_light: col(184, 128, 68),
            dark: col(48, 40, 34),
            shoulder: col(194, 151, 71),
            shoulder_dark: col(116, 85, 35),
            eye: col(96, 213, 255),
            gun: col(60, 52, 44),
        },
        DalekKind::Silver => Palette {
            body: col(151, 163, 175),
            body_light: col(196, 205, 214),
            dark: col(53, 59, 68),
            shoulder: col(206, 215, 224),
            shoulder_dark: col(101, 112, 125),
            eye: col(82, 183, 255),
            gun: col(45, 49, 58),
        },
        DalekKind::Special => Palette {
            body: col(137, 34, 29),
            body_light: col(176, 60, 43),
            dark: col(46, 20, 18),
            shoulder: col(188, 76, 45),
            shoulder_dark: col(95, 28, 17),
            eye: col(255, 122, 51),
            gun: col(44, 34, 30),
        },
        DalekKind::Supreme => Palette {
            body: col(52, 46, 38),
            body_light: col(79, 69, 52),
            dark: col(26, 25, 22),
            shoulder: col(201, 162, 65),
            shoulder_dark: col(113, 86, 30),
            eye: col(82, 255, 122),
            gun: col(30, 29, 25),
        },
        DalekKind::Recon => Palette {
            body: col(54, 58, 62),
            body_light: col(86, 92, 98),
            dark: col(22, 24, 28),
            shoulder: col(102, 108, 116),
            shoulder_dark: col(52, 56, 62),
            eye: col(255, 96, 40),
            gun: col(30, 32, 36),
        },
        DalekKind::Heavy => Palette {
            body: col(120, 104, 54),
            body_light: col(158, 138, 74),
            dark: col(42, 38, 28),
            shoulder: col(146, 122, 52),
            shoulder_dark: col(88, 72, 30),
            eye: col(255, 60, 40),
            gun: col(52, 46, 34),
        },
    }
}

pub fn build_dalek(kind: DalekKind) -> Mesh {
    let p = palette(kind);
    let mut b = MeshBuilder::new();

    // ---- skirt ------------------------------------------------------------
    b.frustum(
        vec3(0.0, 0.03, 0.0),
        0.48,
        0.32,
        0.88,
        28,
        p.body,
        false,
        true,
    );

    // horizontal grooves
    for (y, r) in [(0.26, 0.425), (0.54, 0.375), (0.80, 0.338)] {
        b.cylinder_between(
            vec3(0.0, y, 0.0),
            vec3(0.0, y + 0.025, 0.0),
            r + 0.012,
            28,
            p.body_light,
            false,
        );
    }

    // the characteristic skirt hemispheres
    let rows = [(0.20, 0.448), (0.44, 0.394), (0.68, 0.354)];
    for (ri, (y, r)) in rows.iter().enumerate() {
        let offset = if ri % 2 == 0 {
            0.0
        } else {
            std::f32::consts::PI / 12.0
        };
        for i in 0..12 {
            let a = i as f32 / 12.0 * std::f32::consts::TAU + offset;
            let c = vec3(a.cos() * (r + 0.008), *y, a.sin() * (r + 0.008));
            let color = if (i + ri) % 2 == 0 {
                p.body_light
            } else {
                p.body
            };
            b.sphere(c, 0.047, 7, 4, color, false);
        }
    }

    // ---- shoulder section -------------------------------------------------
    b.frustum(
        vec3(0.0, 0.90, 0.0),
        0.36,
        0.165,
        0.25,
        24,
        p.shoulder,
        false,
        true,
    );
    for i in 0..12 {
        let a = i as f32 / 12.0 * std::f32::consts::TAU;
        let center = vec3(a.cos() * 0.255, 1.025, a.sin() * 0.255);
        let rot = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2 - a);
        b.box_rot(center, vec3(0.045, 0.19, 0.035), rot, p.shoulder_dark);
    }
    // four indicator lights
    let light_colors = [
        Color::new(1.0, 0.15, 0.1, 1.0),
        Color::new(0.25, 0.7, 1.0, 1.0),
        Color::new(0.3, 1.0, 0.35, 1.0),
        Color::new(1.0, 0.7, 0.15, 1.0),
    ];
    for (i, c) in light_colors.iter().enumerate() {
        let a = i as f32 / 4.0 * std::f32::consts::TAU + 0.4;
        b.sphere(
            vec3(a.cos() * 0.30, 1.00, a.sin() * 0.30),
            0.037,
            8,
            4,
            *c,
            true,
        );
    }

    // ---- neck and dome ----------------------------------------------------
    b.cylinder_between(
        vec3(0.0, 1.13, 0.0),
        vec3(0.0, 1.28, 0.0),
        0.105,
        12,
        p.dark,
        false,
    );
    b.sphere(vec3(0.0, 1.38, 0.0), 0.19, 20, 10, p.shoulder, false);
    // collar
    b.cylinder_between(
        vec3(0.0, 1.27, 0.0),
        vec3(0.0, 1.30, 0.0),
        0.135,
        16,
        p.dark,
        false,
    );

    // eyestalk
    b.cylinder_between(
        vec3(0.0, 1.38, 0.11),
        vec3(0.0, 1.42, 0.27),
        0.017,
        8,
        p.dark,
        false,
    );
    b.sphere(vec3(0.0, 1.42, 0.28), 0.052, 12, 6, p.dark, false);
    b.sphere(vec3(0.0, 1.42, 0.315), 0.038, 12, 6, p.eye, true);
    b.sphere(vec3(0.0, 1.424, 0.342), 0.016, 8, 4, WHITE, true);

    // dome side sensors
    for s in [-1.0f32, 1.0] {
        b.sphere(vec3(s * 0.175, 1.34, 0.0), 0.035, 8, 4, p.dark, false);
        b.sphere(vec3(s * 0.185, 1.34, 0.0), 0.016, 6, 3, p.eye, true);
    }

    // ---- manipulator arms -------------------------------------------------
    let arm_l0 = vec3(-0.26, 1.02, 0.10);
    let arm_l1 = vec3(-0.33, 0.93, 0.44);
    b.cylinder_between(arm_l0, arm_l1, 0.022, 8, p.dark, false);
    b.sphere(arm_l1, 0.05, 8, 4, p.dark, false);
    add_plunger(&mut b, arm_l1, arm_l1 + vec3(-0.03, -0.03, 0.16), p.dark);

    let arm_r0 = vec3(0.26, 1.02, 0.10);
    let arm_r1 = vec3(0.31, 1.08, 0.47);
    b.cylinder_between(arm_r0, arm_r1, 0.018, 8, p.gun, false);
    for t in [0.55f32, 0.75] {
        let p0 = arm_r0.lerp(arm_r1, t);
        let p1 = arm_r0.lerp(arm_r1, t + 0.05);
        b.cylinder_between(p0, p1, 0.033, 8, p.dark, false);
    }
    b.sphere(arm_r1, 0.036, 8, 4, p.dark, false);
    b.sphere(arm_r1 + vec3(0.0, 0.0, 0.025), 0.022, 8, 4, p.eye, true);

    // base ring shadow detail
    b.cylinder_between(
        vec3(0.0, 0.015, 0.0),
        vec3(0.0, 0.04, 0.0),
        0.49,
        28,
        p.dark,
        false,
    );

    b.dynamic_mesh(None)
}

fn add_plunger(b: &mut MeshBuilder, start: Vec3, end: Vec3, color: Color) {
    let dir = (end - start).normalize_or_zero();
    if dir.length_squared() < 1e-6 {
        return;
    }
    let mut cup = MeshBuilder::new();
    cup.frustum(Vec3::ZERO, 0.035, 0.095, 0.10, 14, color, false, true);
    let rot = Quat::from_rotation_arc(Vec3::Y, dir);
    let mat = Mat4::from_translation(start) * Mat4::from_quat(rot);
    b.append(&cup, mat);
}

pub fn build_phaser() -> Mesh {
    let mut b = MeshBuilder::new();
    let body = col(72, 78, 84);
    let body_dark = col(40, 44, 49);
    let silver = col(158, 166, 172);
    let grip = col(27, 28, 30);
    let tip = Color::new(1.0, 0.22, 0.06, 1.0);
    let amber = Color::new(1.0, 0.62, 0.1, 1.0);

    // main body slab
    b.box_full(vec3(0.0, 0.025, -0.07), vec3(0.12, 0.07, 0.27), body);
    b.box_full(vec3(0.0, 0.062, -0.08), vec3(0.095, 0.032, 0.225), silver);
    b.box_full(vec3(0.0, 0.025, 0.065), vec3(0.10, 0.062, 0.035), body_dark);
    // nose block
    b.box_full(vec3(0.0, 0.05, -0.205), vec3(0.10, 0.062, 0.045), body_dark);
    b.box_full(vec3(0.0, 0.082, -0.12), vec3(0.075, 0.018, 0.10), silver);

    // emitter barrel
    b.cylinder_between(
        vec3(0.0, 0.058, -0.20),
        vec3(0.0, 0.058, -0.335),
        0.032,
        12,
        silver,
        false,
    );
    for z in [-0.24f32, -0.30] {
        b.cylinder_between(
            vec3(0.0, 0.058, z),
            vec3(0.0, 0.058, z - 0.014),
            0.039,
            12,
            body_dark,
            false,
        );
    }
    b.cylinder_between(
        vec3(0.0, 0.058, -0.335),
        vec3(0.0, 0.058, -0.35),
        0.026,
        12,
        tip,
        true,
    );
    b.sphere(vec3(0.0, 0.058, -0.352), 0.018, 8, 4, tip, true);

    // angled handle
    let handle_rot = Quat::from_rotation_x(-0.34);
    b.box_rot(
        vec3(0.0, -0.095, 0.025),
        vec3(0.07, 0.17, 0.075),
        handle_rot,
        grip,
    );
    b.box_rot(
        vec3(0.0, -0.175, 0.065),
        vec3(0.075, 0.045, 0.085),
        handle_rot,
        body_dark,
    );
    // trigger guard
    b.box_full(
        vec3(0.0, -0.012, -0.025),
        vec3(0.06, 0.012, 0.09),
        body_dark,
    );
    // side controls
    b.box_full(vec3(-0.063, 0.045, -0.08), vec3(0.01, 0.028, 0.032), amber);
    b.box_full(
        vec3(-0.063, 0.015, -0.15),
        vec3(0.01, 0.018, 0.022),
        Color::new(0.9, 0.08, 0.05, 1.0),
    );
    b.box_full(vec3(0.063, 0.045, -0.08), vec3(0.01, 0.028, 0.032), amber);
    // top rib
    for x in [-0.025f32, 0.0, 0.025] {
        b.box_full(vec3(x, 0.086, -0.05), vec3(0.008, 0.01, 0.11), body_dark);
    }

    b.dynamic_mesh(None)
}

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
