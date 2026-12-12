use macroquad::prelude::*;

/// A warm key light from above-left. Baked into static geometry and applied
/// per-vertex to procedural models as they move.
pub const LIGHT: Vec3 = vec3(-0.458, 0.814, 0.356);

pub mod pal {
    use macroquad::prelude::Color;

    pub const RED: Color = Color::new(0.88, 0.095, 0.07, 1.0);
    pub const AMBER: Color = Color::new(1.0, 0.58, 0.13, 1.0);
    pub const AMBER_DIM: Color = Color::new(0.62, 0.32, 0.06, 1.0);
    pub const CYAN: Color = Color::new(0.32, 0.88, 0.92, 1.0);
    pub const GREEN: Color = Color::new(0.35, 1.0, 0.48, 1.0);
    pub const WHITE: Color = Color::new(0.93, 0.95, 0.90, 1.0);
}

pub fn c8(c: Color) -> [u8; 4] {
    [
        (c.r.clamp(0.0, 1.0) * 255.0) as u8,
        (c.g.clamp(0.0, 1.0) * 255.0) as u8,
        (c.b.clamp(0.0, 1.0) * 255.0) as u8,
        (c.a.clamp(0.0, 1.0) * 255.0) as u8,
    ]
}

pub fn col8(c: [u8; 4]) -> Color {
    Color::new(
        c[0] as f32 / 255.0,
        c[1] as f32 / 255.0,
        c[2] as f32 / 255.0,
        c[3] as f32 / 255.0,
    )
}

pub fn shade(base: Color, normal: Vec3) -> Color {
    shade_with(base, normal, 0.44, 0.64)
}

/// Baked light with an explicit ambient/directional split. Channel 01's large
/// industrial volumes use a higher ambient bounce than the single-room arenas.
pub fn shade_with(base: Color, normal: Vec3, ambient: f32, directional: f32) -> Color {
    let n = if normal.length_squared() > 1e-8 {
        normal.normalize()
    } else {
        Vec3::Y
    };
    let ndl = n.dot(LIGHT).max(0.0);
    let f = ambient + directional * ndl;
    Color::new(
        (base.r * f + 0.008).min(1.0),
        (base.g * f + 0.010).min(1.0),
        (base.b * f + 0.013).min(1.0),
        base.a,
    )
}

pub fn tint(base: Color, t: Color) -> Color {
    Color::new(
        (base.r * t.r).min(1.0),
        (base.g * t.g).min(1.0),
        (base.b * t.b).min(1.0),
        (base.a * t.a).min(1.0),
    )
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

fn face_normal(p: &[Vec3]) -> Vec3 {
    let mut n = (p[1] - p[0]).cross(p[2] - p[0]);
    if n.length_squared() < 1e-10 {
        n = Vec3::Y;
    } else {
        n = n.normalize();
    }
    n
}

/// CPU-side mesh builder for flat-shaded primitives, with smooth-normal
/// variants for curved surfaces.
#[derive(Default, Clone)]
pub struct MeshBuilder {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u16>,
}

impl MeshBuilder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4], base: Color, emissive: bool) {
        let n = face_normal(&p);
        self.quad_normals(p, uv, base, emissive, [n; 4]);
    }

    pub fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], base: Color, emissive: bool) {
        let n = face_normal(&p);
        self.tri_normals(p, uv, base, emissive, [n; 3]);
    }

    /// Like [`Self::quad`], but with explicit per-vertex normals for smooth
    /// shading across a curved surface.
    pub fn quad_normals(
        &mut self,
        p: [Vec3; 4],
        uv: [Vec2; 4],
        base: Color,
        emissive: bool,
        normals: [Vec3; 4],
    ) {
        let w = if emissive { 1.0 } else { 0.0 };
        let i0 = self.vertices.len() as u16;
        for i in 0..4 {
            let n = normals[i].normalize_or_zero();
            let n = if n.length_squared() > 1e-8 {
                n
            } else {
                Vec3::Y
            };
            self.vertices.push(Vertex {
                position: p[i],
                uv: uv[i],
                color: c8(base),
                normal: vec4(n.x, n.y, n.z, w),
            });
        }
        self.indices
            .extend_from_slice(&[i0, i0 + 1, i0 + 2, i0, i0 + 2, i0 + 3]);
    }

    /// Like [`Self::tri`], but with explicit per-vertex normals for smooth
    /// shading across a curved surface.
    pub fn tri_normals(
        &mut self,
        p: [Vec3; 3],
        uv: [Vec2; 3],
        base: Color,
        emissive: bool,
        normals: [Vec3; 3],
    ) {
        let w = if emissive { 1.0 } else { 0.0 };
        let i0 = self.vertices.len() as u16;
        for i in 0..3 {
            let n = normals[i].normalize_or_zero();
            let n = if n.length_squared() > 1e-8 {
                n
            } else {
                Vec3::Y
            };
            self.vertices.push(Vertex {
                position: p[i],
                uv: uv[i],
                color: c8(base),
                normal: vec4(n.x, n.y, n.z, w),
            });
        }
        self.indices.extend_from_slice(&[i0, i0 + 1, i0 + 2]);
    }

    fn push_vertex(
        &mut self,
        position: Vec3,
        uv: Vec2,
        base: Color,
        emissive: bool,
        normal: Vec3,
    ) -> u16 {
        let index = self.vertices.len() as u16;
        let n = normal.normalize_or_zero();
        let n = if n.length_squared() > 1e-8 {
            n
        } else {
            Vec3::Y
        };
        self.vertices.push(Vertex {
            position,
            uv,
            color: c8(base),
            normal: vec4(n.x, n.y, n.z, if emissive { 1.0 } else { 0.0 }),
        });
        index
    }

    fn box_faces() -> [([usize; 4], [f32; 2]); 6] {
        // Corner order: 0..3 bottom (z-,z+ pairs), 4..7 top.
        // UV dimensions are (width, depth/height) of the face in world units.
        [
            ([3, 7, 6, 2], [1.0, 1.0]), // +Y
            ([0, 1, 5, 4], [1.0, 1.0]), // -Y
            ([4, 5, 6, 7], [1.0, 1.0]), // +Z
            ([1, 0, 3, 2], [1.0, 1.0]), // -Z
            ([0, 4, 7, 3], [1.0, 1.0]), // -X
            ([5, 1, 2, 6], [1.0, 1.0]), // +X
        ]
    }

    pub fn box_full(&mut self, center: Vec3, size: Vec3, color: Color) {
        self.box_impl(center, size, color, None, None);
    }

    pub fn box_rot(&mut self, center: Vec3, size: Vec3, rot: Quat, color: Color) {
        self.box_impl(center, size, color, None, Some(rot));
    }

    fn box_impl(
        &mut self,
        center: Vec3,
        size: Vec3,
        color: Color,
        uv_scale: Option<f32>,
        rot: Option<Quat>,
    ) {
        let h = size * 0.5;
        let local = [
            vec3(-h.x, -h.y, -h.z),
            vec3(h.x, -h.y, -h.z),
            vec3(h.x, h.y, -h.z),
            vec3(-h.x, h.y, -h.z),
            vec3(-h.x, -h.y, h.z),
            vec3(h.x, -h.y, h.z),
            vec3(h.x, h.y, h.z),
            vec3(-h.x, h.y, h.z),
        ];
        let q = rot.unwrap_or(Quat::IDENTITY);
        let mut corners = [Vec3::ZERO; 8];
        for i in 0..8 {
            corners[i] = center + q.mul_vec3(local[i]);
        }
        let dims = [
            [size.x, size.z],
            [size.x, size.z],
            [size.x, size.y],
            [size.x, size.y],
            [size.z, size.y],
            [size.z, size.y],
        ];
        for (f, (idx, _)) in Self::box_faces().iter().enumerate() {
            let (u, v) = match uv_scale {
                Some(s) => (dims[f][0] * s, dims[f][1] * s),
                None => (1.0, 1.0),
            };
            let p = [
                corners[idx[0]],
                corners[idx[1]],
                corners[idx[2]],
                corners[idx[3]],
            ];
            let uv = [vec2(0.0, 0.0), vec2(u, 0.0), vec2(u, v), vec2(0.0, v)];
            self.quad(p, uv, color, false);
        }
    }

    /// Flat-shaded frustum, kept as a general-purpose builder primitive.
    #[allow(dead_code)]
    pub fn frustum(
        &mut self,
        base: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        segments: usize,
        color: Color,
        emissive: bool,
        caps: bool,
    ) {
        let segments = segments.max(3);
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let b0 = base + vec3(a0.cos() * r_bottom, 0.0, a0.sin() * r_bottom);
            let b1 = base + vec3(a1.cos() * r_bottom, 0.0, a1.sin() * r_bottom);
            let t0 = base + vec3(a0.cos() * r_top, height, a0.sin() * r_top);
            let t1 = base + vec3(a1.cos() * r_top, height, a1.sin() * r_top);
            let u0 = i as f32 / segments as f32 * 2.0;
            let u1 = (i + 1) as f32 / segments as f32 * 2.0;
            self.quad(
                [b0, t0, t1, b1],
                [vec2(u0, 0.0), vec2(u0, 1.0), vec2(u1, 1.0), vec2(u1, 0.0)],
                color,
                emissive,
            );
        }
        if caps {
            let top_center = base + vec3(0.0, height, 0.0);
            for i in 0..segments {
                let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
                let b0 = base + vec3(a0.cos() * r_bottom, 0.0, a0.sin() * r_bottom);
                let b1 = base + vec3(a1.cos() * r_bottom, 0.0, a1.sin() * r_bottom);
                let t0 = base + vec3(a0.cos() * r_top, height, a0.sin() * r_top);
                let t1 = base + vec3(a1.cos() * r_top, height, a1.sin() * r_top);
                self.tri(
                    [top_center, t1, t0],
                    [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                    color,
                    emissive,
                );
                self.tri(
                    [base, b0, b1],
                    [vec2(0.5, 0.5), vec2(0.0, 0.5), vec2(0.5, 0.0)],
                    color,
                    emissive,
                );
            }
        }
    }

    /// Frustum with smooth side normals, flat caps and hard silhouette edges.
    pub fn frustum_smooth(
        &mut self,
        base: Vec3,
        r_bottom: f32,
        r_top: f32,
        height: f32,
        segments: usize,
        color: Color,
        emissive: bool,
        caps: bool,
    ) {
        let segments = segments.max(3);
        let nr = height;
        let ny = r_bottom - r_top;
        let ring_normal = |a: f32| {
            let n = vec3(a.cos() * nr, ny, a.sin() * nr);
            if n.length_squared() > 1e-8 {
                n.normalize()
            } else {
                vec3(a.cos(), 0.0, a.sin())
            }
        };
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let b0 = base + vec3(a0.cos() * r_bottom, 0.0, a0.sin() * r_bottom);
            let b1 = base + vec3(a1.cos() * r_bottom, 0.0, a1.sin() * r_bottom);
            let t0 = base + vec3(a0.cos() * r_top, height, a0.sin() * r_top);
            let t1 = base + vec3(a1.cos() * r_top, height, a1.sin() * r_top);
            let u0 = i as f32 / segments as f32 * 2.0;
            let u1 = (i + 1) as f32 / segments as f32 * 2.0;
            let n0 = ring_normal(a0);
            let n1 = ring_normal(a1);
            self.quad_normals(
                [b0, t0, t1, b1],
                [vec2(u0, 0.0), vec2(u0, 1.0), vec2(u1, 1.0), vec2(u1, 0.0)],
                color,
                emissive,
                [n0, n0, n1, n1],
            );
        }
        if caps {
            let top_center = base + vec3(0.0, height, 0.0);
            for i in 0..segments {
                let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
                let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
                let b0 = base + vec3(a0.cos() * r_bottom, 0.0, a0.sin() * r_bottom);
                let b1 = base + vec3(a1.cos() * r_bottom, 0.0, a1.sin() * r_bottom);
                let t0 = base + vec3(a0.cos() * r_top, height, a0.sin() * r_top);
                let t1 = base + vec3(a1.cos() * r_top, height, a1.sin() * r_top);
                self.tri(
                    [top_center, t1, t0],
                    [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                    color,
                    emissive,
                );
                self.tri(
                    [base, b0, b1],
                    [vec2(0.5, 0.5), vec2(0.0, 0.5), vec2(0.5, 0.0)],
                    color,
                    emissive,
                );
            }
        }
    }

    /// Smooth-shaded lathe around the Y axis. `profile` is a bottom-to-top
    /// list of `(radius, height)` pairs. Hard edges happen between separate
    /// lathe calls; within one profile, bevels are rounded by averaged normals.
    pub fn lathe_smooth(
        &mut self,
        base: Vec3,
        profile: &[(f32, f32)],
        segments: usize,
        color: Color,
        emissive: bool,
        cap_bottom: bool,
        cap_top: bool,
    ) {
        if profile.len() < 2 {
            return;
        }
        let segments = segments.max(3);
        let mut profile_normals = vec![Vec3::ZERO; profile.len()];
        for i in 0..profile.len() - 1 {
            let dr = profile[i + 1].0 - profile[i].0;
            let dy = profile[i + 1].1 - profile[i].1;
            let mut nr = dy;
            let mut ny = -dr;
            let len = (nr * nr + ny * ny).sqrt();
            if len < 1e-6 {
                nr = 1.0;
                ny = 0.0;
            } else {
                nr /= len;
                ny /= len;
            }
            let n = vec3(nr, ny, 0.0);
            profile_normals[i] += n;
            profile_normals[i + 1] += n;
        }
        for n in &mut profile_normals {
            if n.length_squared() > 1e-8 {
                *n = n.normalize();
            } else {
                *n = vec3(1.0, 0.0, 0.0);
            }
        }
        let point_normal = |angle: f32, n: Vec3| {
            let v = vec3(angle.cos() * n.x, n.y, angle.sin() * n.x);
            if v.length_squared() > 1e-8 {
                v.normalize()
            } else {
                vec3(angle.cos(), 0.0, angle.sin())
            }
        };
        let ring_start = self.vertices.len() as u16;
        for (j, (r, y)) in profile.iter().enumerate() {
            let n = profile_normals[j];
            for s in 0..segments {
                let a = s as f32 / segments as f32 * std::f32::consts::TAU;
                let p = base + vec3(a.cos() * *r, *y, a.sin() * *r);
                self.push_vertex(
                    p,
                    vec2(s as f32 / segments as f32 * 2.0, *y),
                    color,
                    emissive,
                    point_normal(a, n),
                );
            }
        }
        for j in 0..profile.len() - 1 {
            for s in 0..segments {
                let next = (s + 1) % segments;
                let b0 = ring_start + (j * segments + s) as u16;
                let b1 = ring_start + (j * segments + next) as u16;
                let t0 = ring_start + ((j + 1) * segments + s) as u16;
                let t1 = ring_start + ((j + 1) * segments + next) as u16;
                self.indices.extend_from_slice(&[b0, t0, t1, b0, t1, b1]);
            }
        }
        if cap_bottom {
            let (r, y) = profile[0];
            if r > 1e-4 {
                let center = base + vec3(0.0, y, 0.0);
                for s in 0..segments {
                    let a0 = s as f32 / segments as f32 * std::f32::consts::TAU;
                    let a1 = (s + 1) as f32 / segments as f32 * std::f32::consts::TAU;
                    let b0 = base + vec3(a0.cos() * r, y, a0.sin() * r);
                    let b1 = base + vec3(a1.cos() * r, y, a1.sin() * r);
                    self.tri(
                        [center, b1, b0],
                        [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                        color,
                        emissive,
                    );
                }
            }
        }
        if cap_top {
            let (r, y) = *profile.last().unwrap();
            if r > 1e-4 {
                let center = base + vec3(0.0, y, 0.0);
                for s in 0..segments {
                    let a0 = s as f32 / segments as f32 * std::f32::consts::TAU;
                    let a1 = (s + 1) as f32 / segments as f32 * std::f32::consts::TAU;
                    let t0 = base + vec3(a0.cos() * r, y, a0.sin() * r);
                    let t1 = base + vec3(a1.cos() * r, y, a1.sin() * r);
                    self.tri(
                        [center, t1, t0],
                        [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                        color,
                        emissive,
                    );
                }
            }
        }
    }

    /// Flat-shaded sphere, kept as a general-purpose builder primitive.
    #[allow(dead_code)]
    pub fn sphere(
        &mut self,
        center: Vec3,
        radius: f32,
        segments: usize,
        rings: usize,
        color: Color,
        emissive: bool,
    ) {
        let segments = segments.max(3);
        let rings = rings.max(2);
        for ring in 0..rings {
            let p0 = std::f32::consts::PI * ring as f32 / rings as f32;
            let p1 = std::f32::consts::PI * (ring + 1) as f32 / rings as f32;
            for s in 0..segments {
                let t0 = std::f32::consts::TAU * s as f32 / segments as f32;
                let t1 = std::f32::consts::TAU * (s + 1) as f32 / segments as f32;
                let pos = |theta: f32, phi: f32| {
                    center
                        + vec3(
                            radius * phi.sin() * theta.cos(),
                            radius * phi.cos(),
                            radius * phi.sin() * theta.sin(),
                        )
                };
                let a = pos(t0, p0);
                let b = pos(t1, p0);
                let c = pos(t1, p1);
                let d = pos(t0, p1);
                if ring == 0 {
                    self.tri(
                        [center + Vec3::Y * radius, b, a],
                        [
                            vec2(0.5, 0.0),
                            vec2(t1 / std::f32::consts::TAU, 0.1),
                            vec2(t0 / std::f32::consts::TAU, 0.1),
                        ],
                        color,
                        emissive,
                    );
                } else if ring == rings - 1 {
                    self.tri(
                        [center - Vec3::Y * radius, a, b],
                        [
                            vec2(0.5, 1.0),
                            vec2(t0 / std::f32::consts::TAU, 0.9),
                            vec2(t1 / std::f32::consts::TAU, 0.9),
                        ],
                        color,
                        emissive,
                    );
                } else {
                    self.quad(
                        [a, b, c, d],
                        [
                            vec2(t0 / std::f32::consts::TAU, ring as f32 / rings as f32),
                            vec2(t1 / std::f32::consts::TAU, ring as f32 / rings as f32),
                            vec2(t1 / std::f32::consts::TAU, (ring + 1) as f32 / rings as f32),
                            vec2(t0 / std::f32::consts::TAU, (ring + 1) as f32 / rings as f32),
                        ],
                        color,
                        emissive,
                    );
                }
            }
        }
    }

    /// Sphere with analytic smooth normals. Seam and pole vertices are still
    /// duplicated, but their normals agree, so lighting is continuous.
    pub fn sphere_smooth(
        &mut self,
        center: Vec3,
        radius: f32,
        segments: usize,
        rings: usize,
        color: Color,
        emissive: bool,
    ) {
        self.sphere_sector_smooth(
            center,
            radius,
            segments,
            rings,
            0.0,
            std::f32::consts::PI,
            color,
            emissive,
        );
    }

    /// A latitude band of a sphere, from `phi_start` (top pole = 0) to
    /// `phi_end` (bottom pole = PI), with analytic smooth normals. Open at
    /// both ends unless a pole is included.
    pub fn sphere_sector_smooth(
        &mut self,
        center: Vec3,
        radius: f32,
        segments: usize,
        rings: usize,
        phi_start: f32,
        phi_end: f32,
        color: Color,
        emissive: bool,
    ) {
        let segments = segments.max(3);
        let rings = rings.max(1);
        let phi_start = phi_start.clamp(0.0, std::f32::consts::PI);
        let phi_end = phi_end.clamp(phi_start, std::f32::consts::PI);
        let top_pole = phi_start <= 1e-5;
        let bottom_pole = phi_end >= std::f32::consts::PI - 1e-5;
        if rings == 1 && top_pole && bottom_pole {
            return;
        }
        let pos = |theta: f32, phi: f32| {
            center
                + vec3(
                    radius * phi.sin() * theta.cos(),
                    radius * phi.cos(),
                    radius * phi.sin() * theta.sin(),
                )
        };
        let nrm = |p: Vec3| {
            let n = p - center;
            if n.length_squared() > 1e-8 {
                n.normalize()
            } else {
                Vec3::Y
            }
        };
        let mut row_start = Vec::with_capacity(rings + 1);
        for ring in 0..=rings {
            let phi = phi_start + (phi_end - phi_start) * ring as f32 / rings as f32;
            row_start.push(self.vertices.len() as u16);
            let at_pole = (ring == 0 && top_pole) || (ring == rings && bottom_pole);
            if at_pole {
                let p = if ring == 0 {
                    center + Vec3::Y * radius
                } else {
                    center - Vec3::Y * radius
                };
                let n = if ring == 0 { Vec3::Y } else { -Vec3::Y };
                self.push_vertex(
                    p,
                    vec2(0.5, if ring == 0 { 0.0 } else { 1.0 }),
                    color,
                    emissive,
                    n,
                );
            } else {
                for s in 0..segments {
                    let theta = std::f32::consts::TAU * s as f32 / segments as f32;
                    let p = pos(theta, phi);
                    self.push_vertex(
                        p,
                        vec2(s as f32 / segments as f32, phi / std::f32::consts::PI),
                        color,
                        emissive,
                        nrm(p),
                    );
                }
            }
        }
        for ring in 0..rings {
            let next_ring = ring + 1;
            for s in 0..segments {
                let next = (s + 1) % segments;
                let s0 = s as u16;
                let s1 = next as u16;
                if ring == 0 && top_pole {
                    let pole = row_start[0];
                    let r1 = row_start[next_ring];
                    self.indices.extend_from_slice(&[pole, r1 + s1, r1 + s0]);
                } else if ring == rings - 1 && bottom_pole {
                    let r0 = row_start[ring];
                    let pole = row_start[rings];
                    self.indices.extend_from_slice(&[pole, r0 + s0, r0 + s1]);
                } else {
                    let a = row_start[ring] + s0;
                    let b = row_start[ring] + s1;
                    let c = row_start[next_ring] + s1;
                    let d = row_start[next_ring] + s0;
                    self.indices.extend_from_slice(&[a, b, c, a, c, d]);
                }
            }
        }
    }

    /// Tapered tube with smooth side normals and flat caps.
    pub fn cone_smooth_between(
        &mut self,
        a: Vec3,
        b: Vec3,
        r_a: f32,
        r_b: f32,
        segments: usize,
        color: Color,
        emissive: bool,
    ) {
        let dir = b - a;
        let len = dir.length();
        if len < 1e-6 {
            return;
        }
        let dir = dir / len;
        let helper = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = dir.cross(helper).normalize();
        let v = dir.cross(u).normalize();
        let segments = segments.max(3);
        let nr = len;
        let ny = r_a - r_b;
        let ring_normal = |ang: f32| {
            let n = (u * ang.cos() + v * ang.sin()) * nr + dir * ny;
            if n.length_squared() > 1e-8 {
                n.normalize()
            } else {
                (u * ang.cos() + v * ang.sin()).normalize()
            }
        };
        let ring_start = self.vertices.len() as u16;
        for s in 0..segments {
            let ang = s as f32 / segments as f32 * std::f32::consts::TAU;
            let radial = u * ang.cos() + v * ang.sin();
            let n = ring_normal(ang);
            self.push_vertex(
                a + radial * r_a,
                vec2(s as f32 / segments as f32 * 2.0, 0.0),
                color,
                emissive,
                n,
            );
            self.push_vertex(
                b + radial * r_b,
                vec2(s as f32 / segments as f32 * 2.0, 1.0),
                color,
                emissive,
                n,
            );
        }
        for s in 0..segments {
            let next = (s + 1) % segments;
            let b0 = ring_start + s as u16;
            let b1 = ring_start + next as u16;
            let t0 = ring_start + (segments + s) as u16;
            let t1 = ring_start + (segments + next) as u16;
            self.indices.extend_from_slice(&[b0, t0, t1, b0, t1, b1]);
        }
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let p =
                |base: Vec3, ang: f32, radius: f32| base + (u * ang.cos() + v * ang.sin()) * radius;
            let b0 = p(a, a0, r_a);
            let b1 = p(a, a1, r_a);
            let t0 = p(b, a0, r_b);
            let t1 = p(b, a1, r_b);
            self.tri(
                [b, t1, t0],
                [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                color,
                emissive,
            );
            self.tri(
                [a, b0, b1],
                [vec2(0.5, 0.5), vec2(0.0, 0.5), vec2(0.5, 0.0)],
                color,
                emissive,
            );
        }
    }

    /// Cylinder with smooth side normals, built between two world points.
    pub fn cylinder_smooth_between(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius: f32,
        segments: usize,
        color: Color,
        emissive: bool,
    ) {
        self.cone_smooth_between(a, b, radius, radius, segments, color, emissive);
    }

    pub fn cylinder_between(
        &mut self,
        a: Vec3,
        b: Vec3,
        radius: f32,
        segments: usize,
        color: Color,
        emissive: bool,
    ) {
        let dir = b - a;
        let len = dir.length();
        if len < 1e-6 {
            return;
        }
        let dir = dir / len;
        let helper = if dir.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = dir.cross(helper).normalize();
        let v = dir.cross(u).normalize();
        let segments = segments.max(3);
        for i in 0..segments {
            let a0 = i as f32 / segments as f32 * std::f32::consts::TAU;
            let a1 = (i + 1) as f32 / segments as f32 * std::f32::consts::TAU;
            let p = |base: Vec3, ang: f32| base + (u * ang.cos() + v * ang.sin()) * radius;
            let b0 = p(a, a0);
            let b1 = p(a, a1);
            let t0 = p(b, a0);
            let t1 = p(b, a1);
            let uv0 = i as f32 / segments as f32 * 2.0;
            let uv1 = (i + 1) as f32 / segments as f32 * 2.0;
            self.quad(
                [b0, t0, t1, b1],
                [
                    vec2(uv0, 0.0),
                    vec2(uv0, 1.0),
                    vec2(uv1, 1.0),
                    vec2(uv1, 0.0),
                ],
                color,
                emissive,
            );
            self.tri(
                [b, t1, t0],
                [vec2(0.5, 0.5), vec2(0.5, 0.0), vec2(0.0, 0.5)],
                color,
                emissive,
            );
            self.tri(
                [a, b0, b1],
                [vec2(0.5, 0.5), vec2(0.0, 0.5), vec2(0.5, 0.0)],
                color,
                emissive,
            );
        }
    }

    /// Append another builder transformed by `mat` (used to rotate horizontal cylinders).
    pub fn append(&mut self, other: &MeshBuilder, mat: Mat4) {
        let offset = self.vertices.len() as u16;
        for v in &other.vertices {
            let n = mat.transform_vector3(vec3(v.normal.x, v.normal.y, v.normal.z));
            let n = if n.length_squared() > 1e-8 {
                n.normalize()
            } else {
                Vec3::Y
            };
            self.vertices.push(Vertex {
                position: mat.transform_point3(v.position),
                uv: v.uv,
                color: v.color,
                normal: vec4(n.x, n.y, n.z, v.normal.w),
            });
        }
        for i in &other.indices {
            self.indices.push(offset + *i);
        }
    }

    /// Bake baked lighting into vertex colours. Use for static level geometry.
    pub fn static_mesh(self, texture: Option<Texture2D>) -> Mesh {
        self.static_mesh_ambient(texture, 0.44, 0.64)
    }

    /// Bake lighting with a custom ambient/directional split. Channel 01 uses
    /// this to keep its tall rooms readable without changing other arenas.
    pub fn static_mesh_ambient(
        mut self,
        texture: Option<Texture2D>,
        ambient: f32,
        directional: f32,
    ) -> Mesh {
        for v in &mut self.vertices {
            let base = col8(v.color);
            if v.normal.w < 0.5 {
                let n = vec3(v.normal.x, v.normal.y, v.normal.z);
                v.color = c8(shade_with(base, n, ambient, directional));
            }
            v.normal = Vec4::ZERO;
        }
        Mesh {
            vertices: self.vertices,
            indices: self.indices,
            texture,
        }
    }

    /// Keep base colours and normals; lighting is applied when drawn.
    pub fn dynamic_mesh(self, texture: Option<Texture2D>) -> Mesh {
        Mesh {
            vertices: self.vertices,
            indices: self.indices,
            texture,
        }
    }
}

/// Draw a mesh with a model transform, lighting each vertex in world space.
pub fn draw_model(mesh: &Mesh, model: Mat4, tint_color: Color) {
    if mesh.vertices.is_empty() {
        return;
    }
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    for v in &mesh.vertices {
        let pos = model.transform_point3(v.position);
        let base = col8(v.color);
        let color = if v.normal.w > 0.5 {
            base
        } else {
            let n = model.transform_vector3(vec3(v.normal.x, v.normal.y, v.normal.z));
            shade(base, n)
        };
        vertices.push(Vertex {
            position: pos,
            uv: v.uv,
            color: c8(tint(color, tint_color)),
            normal: Vec4::ZERO,
        });
    }
    let mesh = Mesh {
        vertices,
        indices: mesh.indices.clone(),
        texture: mesh.texture.clone(),
    };
    draw_mesh(&mesh);
    // Macroquad batches consecutive untextured meshes into one draw call and
    // offsets their indices with a u16. Several high-detail models in one batch
    // would cross that 65,535-vertex boundary, so close the batch after each
    // model. The cost is one extra draw call per visible model.
    unsafe {
        macroquad::window::get_internal_gl().flush();
    }
}

/// Draw several transformed meshes as one batch, with a single flush.
///
/// Rigged models are split into many rigid parts, but their combined vertex
/// count still fits under macroquad's `u16` index limit. Merging the
/// transformed parts avoids one draw call and one vertex-buffer allocation per
/// limb. If a model ever exceeds the limit, fall back to per-part draws.
pub fn draw_model_parts(parts: &[(&Mesh, Mat4)], tint_color: Color) {
    let total_vertices: usize = parts.iter().map(|(mesh, _)| mesh.vertices.len()).sum();
    if total_vertices == 0 {
        return;
    }
    if total_vertices > u16::MAX as usize {
        for (mesh, model) in parts {
            draw_model(mesh, *model, tint_color);
        }
        return;
    }
    let total_indices: usize = parts.iter().map(|(mesh, _)| mesh.indices.len()).sum();
    let mut vertices = Vec::with_capacity(total_vertices);
    let mut indices = Vec::with_capacity(total_indices);
    for (mesh, model) in parts {
        let base = vertices.len() as u32;
        for v in &mesh.vertices {
            let pos = model.transform_point3(v.position);
            let base_color = col8(v.color);
            let color = if v.normal.w > 0.5 {
                base_color
            } else {
                let n = model.transform_vector3(vec3(v.normal.x, v.normal.y, v.normal.z));
                shade(base_color, n)
            };
            vertices.push(Vertex {
                position: pos,
                uv: v.uv,
                color: c8(tint(color, tint_color)),
                normal: Vec4::ZERO,
            });
        }
        for index in &mesh.indices {
            indices.push((base + *index as u32) as u16);
        }
    }
    let mesh = Mesh {
        vertices,
        indices,
        texture: None,
    };
    draw_mesh(&mesh);
    unsafe {
        macroquad::window::get_internal_gl().flush();
    }
}

/// Pre-shade a static mesh in its local frame and return a GPU-ready mesh.
/// Used for crates: they never rotate or tint, so the per-frame CPU vertex
/// transform in `draw_model` is unnecessary.
pub fn bake_model(mesh: &Mesh) -> Mesh {
    bake_model_tinted(mesh, WHITE)
}

/// Like [`bake_model`], but multiplies the base colors by a per-instance tint
/// before shading. Used for the four tribble color variants.
pub fn bake_model_tinted(mesh: &Mesh, tint_color: Color) -> Mesh {
    let mut vertices = Vec::with_capacity(mesh.vertices.len());
    for v in &mesh.vertices {
        let base = tint(col8(v.color), tint_color);
        let color = if v.normal.w > 0.5 {
            base
        } else {
            shade(base, vec3(v.normal.x, v.normal.y, v.normal.z))
        };
        vertices.push(Vertex {
            position: v.position,
            uv: v.uv,
            color: c8(color),
            normal: Vec4::ZERO,
        });
    }
    Mesh {
        vertices,
        indices: mesh.indices.clone(),
        texture: mesh.texture.clone(),
    }
}

/// Draw a baked static mesh through macroquad's model matrix. The caller must
/// keep the per-model flush to avoid the u16 batch-offset hazard.
pub fn draw_model_baked(mesh: &Mesh, model: Mat4) {
    if mesh.vertices.is_empty() {
        return;
    }
    unsafe {
        let mut gl = macroquad::window::get_internal_gl();
        gl.quad_gl.push_model_matrix(model);
        draw_mesh(mesh);
        gl.quad_gl.pop_model_matrix();
        gl.flush();
    }
}

#[derive(Clone, Copy)]
pub struct Billboard {
    pub pos: Vec3,
    pub size: f32,
    pub color: Color,
}

/// Draw camera-facing soft glow quads, sorted back-to-front.
pub fn draw_billboards(items: &[Billboard], cam_pos: Vec3, cam_target: Vec3, texture: &Texture2D) {
    if items.is_empty() {
        return;
    }
    let f = (cam_target - cam_pos).normalize_or_zero();
    if f.length_squared() < 1e-8 {
        return;
    }
    let r = f.cross(Vec3::Y).normalize_or_zero();
    let u = r.cross(f);
    let mut indices: Vec<usize> = (0..items.len()).collect();
    indices.sort_by(|&a, &b| {
        let da = (items[a].pos - cam_pos).length_squared();
        let db = (items[b].pos - cam_pos).length_squared();
        db.partial_cmp(&da).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut vertices = Vec::with_capacity(items.len() * 4);
    let mut tris = Vec::with_capacity(items.len() * 6);
    for (vi, &idx) in indices.iter().enumerate() {
        let b = items[idx];
        let c = b.pos;
        let s = b.size;
        let p = [
            c - r * s - u * s,
            c + r * s - u * s,
            c + r * s + u * s,
            c - r * s + u * s,
        ];
        let base = vi as u16 * 4;
        for (i, point) in p.iter().enumerate() {
            let uv = match i {
                0 => vec2(0.0, 0.0),
                1 => vec2(1.0, 0.0),
                2 => vec2(1.0, 1.0),
                _ => vec2(0.0, 1.0),
            };
            vertices.push(Vertex {
                position: *point,
                uv,
                color: c8(b.color),
                normal: Vec4::ZERO,
            });
        }
        tris.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mesh = Mesh {
        vertices,
        indices: tris,
        texture: Some(texture.clone()),
    };
    draw_mesh(&mesh);
}
