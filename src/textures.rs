use macroquad::prelude::*;

use crate::font;

type Rgba = [u8; 4];

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Rgba {
    [r, g, b, a]
}

fn scale(c: Rgba, f: f32) -> Rgba {
    rgba(
        (c[0] as f32 * f).clamp(0.0, 255.0) as u8,
        (c[1] as f32 * f).clamp(0.0, 255.0) as u8,
        (c[2] as f32 * f).clamp(0.0, 255.0) as u8,
        c[3],
    )
}

fn blend(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    rgba(
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
        (a[3] as f32 + (b[3] as f32 - a[3] as f32) * t) as u8,
    )
}

fn hash(mut x: u32, mut y: u32, seed: u32) -> u32 {
    x = x.wrapping_mul(0x8da6_b343) ^ seed;
    y = y.wrapping_mul(0xd8163841);
    let mut h = x ^ y;
    h ^= h >> 13;
    h = h.wrapping_mul(0x85eb_ca6b);
    h ^= h >> 16;
    h
}

fn noise(x: u32, y: u32, seed: u32) -> f32 {
    hash(x, y, seed) as f32 / u32::MAX as f32
}

fn smooth_noise(x: u32, y: u32, cell: u32, seed: u32) -> f32 {
    let gx = x / cell;
    let gy = y / cell;
    noise(gx, gy, seed) * 0.6 + noise(x / (cell / 2).max(1), y / (cell / 2).max(1), seed + 7) * 0.4
}

fn make_image(w: u32, h: u32, f: impl Fn(u32, u32) -> Rgba) -> Image {
    let mut bytes = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            bytes.extend_from_slice(&f(x, y));
        }
    }
    Image {
        bytes,
        width: w as u16,
        height: h as u16,
    }
}

fn image_texture(image: &Image) -> Texture2D {
    let tex = Texture2D::from_image(image);
    tex.set_filter(FilterMode::Linear);
    tex
}

fn make_texture(w: u32, h: u32, f: impl Fn(u32, u32) -> Rgba) -> Texture2D {
    image_texture(&make_image(w, h, f))
}

fn build_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let mut c = rgba(52, 61, 71, 255);
        let n = smooth_noise(x, y, 32, 11);
        c = scale(c, 0.82 + n * 0.3);
        // riveted plate seams
        let sx = x % 64;
        let sy = y % 64;
        if sx < 2 || sy < 2 {
            c = rgba(16, 19, 23, 255);
        } else if sx == 2 || sy == 2 {
            c = rgba(78, 87, 94, 255);
        }
        // rivets near plate corners
        let rx = sx as i32 - 8;
        let ry = sy as i32 - 8;
        let d = ((rx * rx + ry * ry) as f32).sqrt();
        if d < 2.7 {
            c = if d < 1.4 {
                rgba(105, 112, 115, 255)
            } else {
                rgba(44, 50, 55, 255)
            };
        }
        // grime streaks and scratches
        let streak = noise(x / 3, y / 24, 23);
        if streak > 0.82 {
            c = scale(c, 0.72);
        }
        let scratch = hash(x, y, 91);
        if scratch < 180 {
            c = scale(c, 0.8);
        } else if scratch > 4_294_000_000 {
            c = blend(c, rgba(92, 88, 72, 255), 0.35);
        }
        // faint painted warning band near the top
        if (sy as i32 - 52).abs() < 2 && sx > 6 && sx < 58 {
            c = blend(c, rgba(120, 38, 25, 255), 0.55);
        }
        c
    })
}

fn build_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 32;
        let sy = y % 32;
        let bar = sy < 9 || sx < 5;
        let mut c = if bar {
            rgba(84, 92, 98, 255)
        } else {
            rgba(15, 18, 23, 255)
        };
        if bar {
            let grain = noise(x, y, 41);
            c = scale(c, 0.72 + grain * 0.45);
            if sy == 0 || sx == 0 {
                c = rgba(91, 98, 100, 255);
            }
            if sy == 8 || sx == 4 {
                c = rgba(24, 27, 30, 255);
            }
            // rust
            if noise(x / 2, y / 2, 77) > 0.86 {
                c = blend(c, rgba(102, 55, 28, 255), 0.45);
            }
        } else {
            c = scale(c, 0.7 + noise(x, y, 5) * 0.5);
        }
        c
    })
}

fn build_ceiling() -> Texture2D {
    make_texture(128, 128, |x, y| {
        let mut c = rgba(42, 48, 56, 255);
        c = scale(c, 0.75 + noise(x, y, 61) * 0.35);
        let sx = x % 64;
        let sy = y % 64;
        if sx < 2 || sy < 2 {
            c = rgba(8, 10, 12, 255);
        }
        let d = (((sx as i32 - 8).pow(2) + (sy as i32 - 8).pow(2)) as f32).sqrt();
        if d < 2.2 {
            c = rgba(78, 84, 88, 255);
        }
        if smooth_noise(x, y, 16, 33) > 0.78 {
            c = scale(c, 0.7);
        }
        c
    })
}

fn build_crate() -> Texture2D {
    let w = 256;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(84, 92, 58, 255);
        let grain = noise(x, y, 101);
        c = scale(c, 0.8 + grain * 0.3);
        // outer frame
        if x < 9 || y < 9 || x >= w - 9 || y >= h - 9 {
            c = rgba(118, 126, 78, 255);
        }
        if x == 9 || y == 9 || x == w - 10 || y == h - 10 {
            c = rgba(27, 31, 20, 255);
        }
        // panel seams
        if (x as i32 - 128).abs() < 2 || (y as i32 - 128).abs() < 2 {
            c = scale(c, 0.55);
        }
        // rivets
        for (rx, ry) in [(20, 20), (236, 20), (20, 236), (236, 236)] {
            let d = (((x as i32 - rx).pow(2) + (y as i32 - ry).pow(2)) as f32).sqrt();
            if d < 4.0 {
                c = if d < 2.0 {
                    rgba(135, 140, 92, 255)
                } else {
                    rgba(35, 39, 25, 255)
                };
            }
        }
        // hazard band
        if y > 208 && y < 238 && x > 12 && x < 244 {
            let stripe = ((x + y) / 14) % 2 == 0;
            c = if stripe {
                rgba(177, 142, 34, 255)
            } else {
                rgba(21, 21, 17, 255)
            };
        }
        // scratches
        if hash(x / 2, y / 2, 55) > 4_200_000_000 {
            c = scale(c, 0.7);
        }
        c
    });
    // stencil markings
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "RD-7",
        62,
        78,
        9,
        [211, 205, 160, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "CARGO",
        87,
        150,
        5,
        [173, 169, 134, 220],
    );
    image_texture(&image)
}

fn build_hazard() -> Texture2D {
    make_texture(128, 128, |x, y| {
        let stripe = ((x + y) / 18) % 2 == 0;
        let mut c = if stripe {
            rgba(177, 143, 33, 255)
        } else {
            rgba(20, 20, 17, 255)
        };
        c = scale(c, 0.72 + noise(x, y, 71) * 0.4);
        if noise(x / 4, y / 4, 17) > 0.9 {
            c = scale(c, 0.65);
        }
        c
    })
}

fn build_sign() -> Texture2D {
    let w = 1024;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(9, 12, 15, 255);
        c = scale(c, 0.8 + noise(x, y, 31) * 0.35);
        if x < 8 || y < 8 || x >= w - 8 || y >= h - 8 {
            c = rgba(118, 28, 20, 255);
        }
        if (x as i32 - 16).abs() < 2 || (y as i32 - 16).abs() < 2 {
            c = rgba(58, 62, 65, 255);
        }
        if x % 256 < 2 {
            c = rgba(8, 10, 12, 255);
        }
        c
    });
    // chromatic title
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "RED DWARF",
        52,
        42,
        16,
        [92, 16, 12, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "RED DWARF",
        44,
        34,
        16,
        [152, 148, 126, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "CARGO BAY 3",
        360,
        166,
        8,
        [172, 98, 30, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "EMERGENCY VENTING AUTHORISED",
        266,
        226,
        3,
        [124, 131, 126, 255],
    );
    image_texture(&image)
}

fn build_warning() -> Texture2D {
    let w = 512;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let border = x < 18 || y < 18 || x >= w - 18 || y >= h - 18;
        let mut c = rgba(15, 16, 14, 255);
        if border {
            let stripe = ((x + y) / 16) % 2 == 0;
            c = if stripe {
                rgba(178, 142, 30, 255)
            } else {
                rgba(18, 18, 15, 255)
            };
        }
        c = scale(c, 0.8 + noise(x, y, 8) * 0.3);
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DANGER",
        104,
        66,
        12,
        [224, 48, 27, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DALEK CONTAINMENT",
        122,
        172,
        4,
        [214, 205, 173, 255],
    );
    image_texture(&image)
}

fn build_glow() -> Texture2D {
    make_texture(64, 64, |x, y| {
        let dx = (x as f32 - 31.5) / 31.5;
        let dy = (y as f32 - 31.5) / 31.5;
        let d = (dx * dx + dy * dy).sqrt();
        let a = (1.0 - d).max(0.0);
        let a = a * a * a;
        rgba(255, 255, 255, (a * 255.0) as u8)
    })
}

fn build_vignette() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let dx = (x as f32 - 127.5) / 127.5;
        let dy = (y as f32 - 127.5) / 127.5;
        let d = (dx * dx + dy * dy).sqrt();
        let a = ((d - 0.38) / 0.62).clamp(0.0, 1.0);
        let a = a * a * (3.0 - 2.0 * a);
        rgba(0, 0, 0, (a * 150.0) as u8)
    })
}

pub struct Textures {
    pub wall: Texture2D,
    pub floor: Texture2D,
    pub ceiling: Texture2D,
    pub crate_tex: Texture2D,
    pub hazard: Texture2D,
    pub sign: Texture2D,
    pub warning: Texture2D,
    pub glow: Texture2D,
    pub vignette: Texture2D,
}

impl Textures {
    pub fn new() -> Self {
        Self {
            wall: build_wall(),
            floor: build_floor(),
            ceiling: build_ceiling(),
            crate_tex: build_crate(),
            hazard: build_hazard(),
            sign: build_sign(),
            warning: build_warning(),
            glow: build_glow(),
            vignette: build_vignette(),
        }
    }
}
