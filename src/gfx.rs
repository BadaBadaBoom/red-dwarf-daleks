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
    let n = if normal.length_squared() > 1e-8 {
        normal.normalize()
    } else {
        Vec3::Y
    };
    let ndl = n.dot(LIGHT).max(0.0);
    let f = 0.44 + 0.64 * ndl;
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

/// CPU-side mesh builder with flat-shaded procedural primitives.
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
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_squared() < 1e-10 {
            n = Vec3::Y;
        } else {
            n = n.normalize();
        }
        let w = if emissive { 1.0 } else { 0.0 };
        let i0 = self.vertices.len() as u16;
        for i in 0..4 {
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

    pub fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3], base: Color, emissive: bool) {
        let mut n = (p[1] - p[0]).cross(p[2] - p[0]);
        if n.length_squared() < 1e-10 {
            n = Vec3::Y;
        } else {
            n = n.normalize();
        }
        let w = if emissive { 1.0 } else { 0.0 };
        let i0 = self.vertices.len() as u16;
        for i in 0..3 {
            self.vertices.push(Vertex {
                position: p[i],
                uv: uv[i],
                color: c8(base),
                normal: vec4(n.x, n.y, n.z, w),
            });
        }
        self.indices.extend_from_slice(&[i0, i0 + 1, i0 + 2]);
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
    pub fn static_mesh(mut self, texture: Option<Texture2D>) -> Mesh {
        for v in &mut self.vertices {
            let base = col8(v.color);
            if v.normal.w < 0.5 {
                let n = vec3(v.normal.x, v.normal.y, v.normal.z);
                v.color = c8(shade(base, n));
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
