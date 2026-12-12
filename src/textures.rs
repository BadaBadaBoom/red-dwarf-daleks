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

fn build_starfield() -> Texture2D {
    let w = 1024;
    let h = 256;
    make_texture(w, h, |x, y| {
        let fx = x as f32 / w as f32;
        let fy = y as f32 / h as f32;
        let mut c = rgba(1, 3, 8, 255);

        // Deep-space gradient with a faint galactic band.
        let band = (fy - (0.50 + (fx - 0.5) * 0.08)).abs();
        let band = (1.0 - band * 2.8).max(0.0);
        let cloud = smooth_noise(x / 3, y / 3, 24, 1337);
        let haze = band * (0.45 + cloud * 0.55);
        c = blend(c, rgba(16, 25, 52, 255), haze * 0.80);

        let violet = smooth_noise(x / 2 + 37, y / 2 + 91, 16, 55);
        if violet > 0.63 {
            c = blend(c, rgba(45, 26, 68, 255), (violet - 0.63) * 1.10);
        }
        let teal = smooth_noise(x / 4 + 151, y / 4 + 23, 24, 809);
        if teal > 0.72 {
            c = blend(c, rgba(20, 60, 72, 255), (teal - 0.72) * 0.85);
        }

        // Two layers of stars: mostly pinpricks, plus a handful of brighter
        // 2x2 points that survive the linear upscale.
        if hash(x, y, 313) > 4_289_900_000 {
            let bright = 0.50 + noise(x, y, 911) * 0.50;
            c = blend(c, rgba(214, 226, 255, 255), bright);
        }
        if hash(x / 2, y / 2, 707) > 4_284_500_000 {
            let bright = 0.58 + noise(x, y, 401) * 0.42;
            c = blend(c, rgba(238, 244, 255, 255), bright);
        }

        // A distant red sun, low and to the right of the viewscreen.
        let dx = x as f32 - 781.0;
        let dy = y as f32 - 83.0;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 40.0 {
            let halo = (1.0 - d / 40.0).powf(2.2);
            c = blend(c, rgba(168, 52, 24, 255), halo * 0.55);
        }
        if d < 13.0 {
            let glow = 1.0 - d / 13.0;
            c = blend(c, rgba(255, 150, 76, 255), glow * 0.85);
        }
        if d < 5.5 {
            c = blend(c, rgba(255, 232, 190, 255), 1.0 - d / 5.5 * 0.6);
        }
        c
    })
}

/// "Starfleet Salvage" placard: a TOS homage sign for the cargo bay.
fn build_salvage_sign() -> Texture2D {
    let w = 640;
    let h = 224;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(12, 18, 26, 255);
        c = scale(c, 0.82 + noise(x, y, 733) * 0.3);
        if x < 8 || y < 8 || x >= w - 8 || y >= h - 8 {
            c = rgba(104, 122, 134, 255);
        }
        if (x as i32 - 16).abs() < 2 || (y as i32 - 16).abs() < 2 {
            c = rgba(40, 52, 62, 255);
        }
        // blue/gold rail and a hazard stripe along the bottom.
        if y > 26 && y < 32 {
            c = if x % 128 < 64 {
                rgba(40, 94, 142, 255)
            } else {
                rgba(182, 146, 48, 255)
            };
        }
        if y > (h as u32 - 26) {
            let stripe = ((x / 18) % 2) == 0;
            c = if stripe {
                rgba(172, 132, 28, 255)
            } else {
                rgba(18, 18, 18, 255)
            };
        }
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "STARFLEET SURPLUS",
        34,
        52,
        8,
        [212, 226, 232, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "UNITED FEDERATION OF PLANETS",
        38,
        126,
        3,
        [96, 154, 196, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "SALVAGE LOT 7 // DO NOT OPEN",
        38,
        158,
        3,
        [196, 156, 62, 255],
    );
    image_texture(&image)
}

fn build_drive_sign() -> Texture2D {
    let w = 1024;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(8, 13, 19, 255);
        c = scale(c, 0.82 + noise(x, y, 211) * 0.35);
        // steel frame and inner keyline
        if x < 7 || y < 7 || x >= w - 7 || y >= h - 7 {
            c = rgba(110, 118, 122, 255);
        }
        if (x as i32 - 13).abs() < 2 || (y as i32 - 13).abs() < 2 {
            c = rgba(39, 46, 52, 255);
        }
        // subtle panel divisions and scanlines
        if x % 256 < 2 {
            c = rgba(20, 27, 33, 255);
        }
        if y % 4 == 0 {
            c = scale(c, 0.92);
        }
        // amber and blue status rails
        if y > 22 && y < 27 {
            c = if x % 96 < 48 {
                rgba(182, 92, 19, 255)
            } else {
                rgba(24, 74, 112, 255)
            };
        }
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DRIVE ROOM",
        95,
        55,
        14,
        [98, 26, 18, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DRIVE ROOM",
        88,
        47,
        14,
        [224, 214, 181, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "NAVIGATION CONTROL",
        194,
        164,
        5,
        [192, 126, 46, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DECK 1 // RED DWARF",
        322,
        214,
        4,
        [112, 154, 168, 255],
    );
    image_texture(&image)
}

/// Cool blue deck plating for the Observation Deck: large plates, bevelled
/// seams and faint holographic circuit traces.
fn build_obs_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(20, 36, 46, 255);
        let n = smooth_noise(x, y, 32, 303);
        c = scale(c, 0.80 + n * 0.34);
        // Big plate seams with a cool bevelled lip.
        if sx < 2 || sy < 2 {
            c = rgba(5, 10, 14, 255);
        } else if sx < 5 || sy < 5 {
            c = rgba(44, 72, 84, 255);
        }
        // Recessed inner panel and a faint radial brushed finish.
        if sx == 32 || sy == 32 {
            c = scale(c, 0.68);
        }
        if sx > 8 && sx < 56 && sy > 8 && sy < 56 {
            let inner = ((sx as i32 - 32).pow(2) + (sy as i32 - 32).pow(2)) as f32;
            if inner > 900.0 {
                c = blend(c, rgba(30, 58, 70, 255), 0.35);
            }
        }
        // Sparse cyan service traces.
        if sy == 14 || sx == 50 {
            if (x / 4 + y / 7) % 9 < 2 {
                c = blend(c, rgba(48, 138, 150, 255), 0.55);
            }
        }
        // Corner rivets.
        for (rx, ry) in [(8, 8), (56, 8), (8, 56), (56, 56)] {
            let d = (((x as i32 % 64 - rx).pow(2) + (y as i32 % 64 - ry).pow(2)) as f32).sqrt();
            if d < 3.0 {
                c = if d < 1.5 {
                    rgba(96, 132, 142, 255)
                } else {
                    rgba(10, 18, 22, 255)
                };
            }
        }
        // Grime and scuffs.
        if noise(x / 3, y / 22, 29) > 0.83 {
            c = scale(c, 0.74);
        }
        if hash(x / 2, y / 2, 411) > 4_294_500_000 {
            c = blend(c, rgba(58, 82, 92, 255), 0.4);
        }
        c
    })
}

/// Observation Deck signage, matching the in-world placard style but in the
/// gallery's blue/teal palette.
fn build_obs_sign() -> Texture2D {
    let w = 1024;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(6, 14, 22, 255);
        c = scale(c, 0.82 + noise(x, y, 227) * 0.35);
        // Steel frame and inner keyline.
        if x < 7 || y < 7 || x >= w - 7 || y >= h - 7 {
            c = rgba(96, 118, 128, 255);
        }
        if (x as i32 - 13).abs() < 2 || (y as i32 - 13).abs() < 2 {
            c = rgba(26, 44, 56, 255);
        }
        // Panel divisions and faint scanlines.
        if x % 256 < 2 {
            c = rgba(15, 28, 38, 255);
        }
        if y % 4 == 0 {
            c = scale(c, 0.92);
        }
        // Blue/teal status rails with occasional amber tick.
        if y > 21 && y < 27 {
            c = if x % 128 < 96 {
                rgba(32, 116, 148, 255)
            } else {
                rgba(28, 62, 82, 255)
            };
        }
        if y > 228 && y < 233 && x % 64 < 40 {
            c = rgba(52, 146, 158, 255);
        }
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "OBSERVATION DECK",
        84,
        52,
        9,
        [16, 58, 82, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "OBSERVATION DECK",
        81,
        46,
        9,
        [216, 234, 240, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "PANORAMIC VIEWING GALLERY",
        206,
        146,
        4,
        [104, 196, 206, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DECK 1 // RED DWARF",
        270,
        204,
        4,
        [150, 180, 196, 255],
    );
    image_texture(&image)
}

/// A bluer starfield variant for the gallery window, with a teal nebula and a
/// distant ringed planet instead of the Drive Room's red sun.
fn build_obs_starfield() -> Texture2D {
    let w = 1024;
    let h = 256;
    make_texture(w, h, |x, y| {
        let fx = x as f32 / w as f32;
        let fy = y as f32 / h as f32;
        let mut c = rgba(1, 4, 10, 255);

        // Deep galactic gradient, strongest toward the lower third.
        let band = (fy - (0.58 + (fx - 0.5) * 0.06)).abs();
        let band = (1.0 - band * 2.6).max(0.0);
        let cloud = smooth_noise(x / 3, y / 3, 24, 9101);
        let haze = band * (0.42 + cloud * 0.58);
        c = blend(c, rgba(12, 30, 58, 255), haze * 0.85);

        let teal = smooth_noise(x / 4 + 61, y / 4 + 17, 16, 3301);
        if teal > 0.62 {
            c = blend(c, rgba(14, 58, 70, 255), (teal - 0.62) * 1.15);
        }
        let blue = smooth_noise(x / 2 + 211, y / 2 + 73, 24, 611);
        if blue > 0.70 {
            c = blend(c, rgba(28, 48, 108, 255), (blue - 0.70) * 0.95);
        }

        // Layered stars.
        if hash(x, y, 181) > 4_289_300_000 {
            let bright = 0.50 + noise(x, y, 733) * 0.50;
            c = blend(c, rgba(206, 226, 255, 255), bright);
        }
        if hash(x / 2, y / 2, 947) > 4_284_200_000 {
            let bright = 0.58 + noise(x, y, 127) * 0.42;
            c = blend(c, rgba(236, 246, 255, 255), bright);
        }

        // Distant ringed planet, upper middle-left.
        let px = 372.0;
        let py = 92.0;
        let pr = 27.0;
        let dx = x as f32 - px;
        let dy = y as f32 - py;
        let d = (dx * dx + dy * dy).sqrt();
        if d < pr {
            let lit = ((dx * 0.55 + dy * 0.84) / pr).clamp(-1.0, 1.0);
            let shade = 0.35 + 0.65 * (lit * 0.5 + 0.5);
            c = blend(c, rgba(56, 108, 132, 255), shade);
            if d > pr - 2.0 {
                c = blend(c, rgba(154, 200, 214, 255), 0.55);
            }
        }
        // Tilted ring ellipse passing behind/around the disc.
        let rx = dx * 0.94 + dy * 0.20;
        let ry = dy * 0.94 - dx * 0.20;
        let ring_d = ((rx / 54.0).powi(2) + (ry / 9.0).powi(2)).sqrt();
        if ring_d > 0.83 && ring_d < 1.10 {
            let ring = 1.0 - (ring_d - 0.965).abs() * 5.5;
            if ring > 0.0 {
                c = blend(c, rgba(154, 196, 206, 255), ring * 0.55);
            }
        }

        // A faint cool glow at the horizon centre, as if the ship is lit from
        // outside by a nearby star.
        let hx = x as f32 - w as f32 * 0.5;
        let hy = y as f32 - h as f32 * 1.05;
        let hd = (hx * hx + hy * hy).sqrt();
        if hd < 130.0 {
            c = blend(c, rgba(40, 100, 124, 255), (1.0 - hd / 130.0) * 0.18);
        }
        c
    })
}

/// Dark diamond-tread deck plating for the Engine Room: heavy graphite
/// plates, raised tread ridges, oil staining and worn amber walkway paint.
fn build_engine_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(27, 30, 33, 255);
        let n = smooth_noise(x, y, 32, 617);
        c = scale(c, 0.78 + n * 0.34);

        // Heavy plate seams with a bright chamfered lip.
        if sx < 3 || sy < 3 {
            c = rgba(7, 9, 11, 255);
        } else if sx < 6 || sy < 6 {
            c = rgba(58, 64, 68, 255);
        }

        // Raised diamond tread: two opposing diagonal ridge sets per plate.
        let tx = sx as i32 - 32;
        let ty = sy as i32 - 32;
        let d1 = (tx + ty).rem_euclid(16);
        let d2 = (tx - ty).rem_euclid(16);
        if d1 < 3 || d2 < 3 {
            let ridge = 0.55 + noise(x / 2, y / 2, 73) * 0.45;
            c = blend(c, rgba(88, 94, 98, 255), ridge * 0.55);
            if d1 == 0 || d2 == 0 {
                c = scale(c, 0.68);
            }
        }

        // Worn amber walkway paint patches, heavily scuffed.
        let paint = smooth_noise(x / 5 + 13, y / 5 + 7, 16, 427);
        if paint > 0.68 && sy > 12 && sy < 52 {
            c = blend(c, rgba(142, 98, 22, 255), (paint - 0.68) * 1.8);
            if hash(x / 3, y / 3, 811) > 4_100_000_000 {
                c = scale(c, 0.62);
            }
        }

        // Oil pooling and rust creeping out of the seams.
        if noise(x / 9, y / 9, 191) > 0.80 {
            c = blend(c, rgba(12, 13, 14, 255), 0.45);
        }
        if (sx < 10 || sy < 10) && noise(x, y, 353) > 0.66 {
            c = blend(c, rgba(96, 53, 26, 255), 0.40);
        }
        if hash(x / 2, y / 2, 877) > 4_294_700_000 {
            c = blend(c, rgba(104, 110, 112, 255), 0.35);
        }
        c
    })
}

/// Painted and heat-stained service pipe skin. The texture is deliberately
/// desaturated so vertex-colour tinting can make red, green and amber runs.
fn build_engine_pipe() -> Texture2D {
    make_texture(128, 128, |x, y| {
        let mut c = rgba(142, 138, 128, 255);
        let n = smooth_noise(x, y, 16, 929);
        c = scale(c, 0.76 + n * 0.42);

        // Longitudinal weld seam and circumferential flange bands.
        if (x as i32 - 20).abs() < 2 {
            c = scale(c, 0.55);
        }
        for band in [0u32, 60, 124] {
            if (y as i32 - band as i32).abs() < 3 {
                c = scale(c, 0.56);
            } else if (y as i32 - band as i32).abs() < 6 {
                c = blend(c, rgba(190, 184, 168, 255), 0.28);
            }
        }

        // Heat discolouration, grime and paint chipping.
        let heat = smooth_noise(x / 3 + 31, y / 3 + 9, 16, 233);
        if heat > 0.62 {
            c = blend(c, rgba(104, 58, 30, 255), (heat - 0.62) * 1.3);
        }
        if noise(x / 4, y, 97) > 0.84 {
            c = scale(c, 0.64);
        }
        if hash(x, y, 177) > 4_294_200_000 {
            c = blend(c, rgba(58, 60, 58, 255), 0.55);
        }
        c
    })
}

/// Engine Room entry signage in the room's red/amber emergency palette.
fn build_engine_sign() -> Texture2D {
    let w = 1024;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let mut c = rgba(12, 8, 7, 255);
        c = scale(c, 0.80 + noise(x, y, 733) * 0.38);
        // Steel frame and inner keyline.
        if x < 7 || y < 7 || x >= w - 7 || y >= h - 7 {
            c = rgba(118, 106, 94, 255);
        }
        if (x as i32 - 13).abs() < 2 || (y as i32 - 13).abs() < 2 {
            c = rgba(58, 38, 30, 255);
        }
        if x % 256 < 2 {
            c = rgba(26, 15, 12, 255);
        }
        if y % 4 == 0 {
            c = scale(c, 0.92);
        }
        // Red and amber status rails.
        if y > 21 && y < 28 {
            c = if x % 112 < 72 {
                rgba(176, 38, 22, 255)
            } else {
                rgba(190, 106, 20, 255)
            };
        }
        if y > 226 && y < 232 && x % 72 < 44 {
            c = rgba(154, 48, 20, 255);
        }
        // Hazard chevrons in the lower band.
        if y > 236 && x % 28 < 14 {
            c = rgba(160, 112, 24, 255);
        }
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "ENGINE ROOM",
        104,
        54,
        13,
        [86, 20, 12, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "ENGINE ROOM",
        98,
        47,
        13,
        [234, 208, 170, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "REACTOR CORE // DECK 7",
        198,
        158,
        5,
        [226, 118, 34, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "AUTHORISED PERSONNEL ONLY",
        282,
        206,
        3,
        [158, 138, 116, 255],
    );
    image_texture(&image)
}

/// Reactor hazard placard: a hotter, red-bordered warning for the Engine Room.
fn build_reactor_warning() -> Texture2D {
    let w = 512;
    let h = 256;
    let mut image = make_image(w, h, |x, y| {
        let border = x < 18 || y < 18 || x >= w - 18 || y >= h - 18;
        let mut c = rgba(18, 10, 8, 255);
        if border {
            let stripe = ((x + y) / 16) % 2 == 0;
            c = if stripe {
                rgba(188, 84, 22, 255)
            } else {
                rgba(22, 14, 11, 255)
            };
        }
        c = scale(c, 0.78 + noise(x, y, 407) * 0.34);
        // Faint radial heat bloom behind the text.
        let dx = x as f32 - w as f32 * 0.5;
        let dy = y as f32 - h as f32 * 0.5;
        let d = (dx * dx + dy * dy).sqrt();
        if d < 180.0 {
            c = blend(c, rgba(112, 26, 12, 255), (1.0 - d / 180.0) * 0.22);
        }
        c
    });
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "DANGER",
        96,
        58,
        14,
        [238, 58, 30, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "REACTOR CORE",
        112,
        134,
        7,
        [232, 208, 166, 255],
    );
    font::stamp_bytes(
        &mut image.bytes,
        w,
        h,
        "CLASS 4 THERMAL HAZARD",
        92,
        196,
        3,
        [224, 138, 44, 255],
    );
    image_texture(&image)
}

/// A 4x4 sheet of little painted stencils and maintenance decals. Each cell is
/// a separate label so arenas can stamp obscure in-jokes onto lockers, bays and
/// corridor walls without adding a texture per label.
fn build_decals() -> Texture2D {
    const CELL: u32 = 256;
    let w = 1024;
    let h = 1024;
    let mut image = make_image(w, h, |x, y| {
        let cell_x = x % CELL;
        let cell_y = y % CELL;
        let idx = (y / CELL) * 4 + (x / CELL);
        let mut c = match idx % 4 {
            0 => rgba(21, 27, 29, 255),
            1 => rgba(30, 26, 20, 255),
            2 => rgba(17, 24, 31, 255),
            _ => rgba(31, 22, 19, 255),
        };
        c = scale(c, 0.80 + noise(x, y, 913 + idx * 37) * 0.35);
        // Heavy painted frame and inner keyline.
        if cell_x < 6 || cell_y < 6 || cell_x >= CELL - 6 || cell_y >= CELL - 6 {
            c = rgba(112, 106, 86, 255);
        }
        if cell_x < 11 || cell_y < 11 || cell_x >= CELL - 11 || cell_y >= CELL - 11 {
            c = scale(c, 0.58);
        }
        // Faint panel seam through the middle of the sticker.
        if (cell_x as i32 - 128).abs() < 2 || (cell_y as i32 - 128).abs() < 2 {
            c = scale(c, 0.72);
        }
        // Corner rivets.
        for (rx, ry) in [(22u32, 22u32), (234, 22), (22, 234), (234, 234)] {
            let dx = cell_x as i32 - rx as i32;
            let dy = cell_y as i32 - ry as i32;
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 4.0 {
                c = if d < 2.0 {
                    rgba(154, 142, 112, 255)
                } else {
                    rgba(11, 13, 14, 255)
                };
            }
        }
        // Coloured status band across the top of each cell.
        if cell_y > 17 && cell_y < 25 {
            c = match idx % 3 {
                0 => rgba(146, 62, 24, 255),
                1 => rgba(30, 94, 110, 255),
                _ => rgba(126, 118, 32, 255),
            };
        }
        // Scuffs and grime.
        if noise(x / 3, y / 3, 77 + idx) > 0.90 {
            c = scale(c, 0.70);
        }
        if hash(x / 2, y / 2, 611 + idx) > 4_293_000_000 {
            c = scale(c, 0.82);
        }
        c
    });

    let labels: [(&str, i32); 16] = [
        ("SMEG", 10),
        ("STARBUG", 6),
        ("HOLLY", 8),
        ("SELF-SEALING", 3),
        ("JEFFERIES TUBE", 3),
        ("KOBAYASHI MARU", 2),
        ("TEA. EARL GREY.", 2),
        ("RURA PENTHE", 3),
        ("TARDIS", 7),
        ("GALLIFREY", 4),
        ("JELLY BABY", 4),
        ("42", 18),
        ("HAL 9000", 5),
        ("NOSTROMO", 5),
        ("SERENITY", 5),
        ("FHLOSTON", 4),
    ];
    for (i, (text, px)) in labels.iter().enumerate() {
        let col = (i % 4) as u32;
        let row = (i / 4) as u32;
        let ox = col * CELL;
        let oy = row * CELL;
        let tw = font::stencil_width(text, *px as f32);
        let x = ox as i32 + ((CELL as f32 - tw) * 0.5) as i32;
        let y = oy as i32 + if i == 3 || i == 6 || i == 15 { 88 } else { 106 };
        let color = match i % 3 {
            0 => [216, 204, 166, 255],
            1 => [178, 214, 220, 255],
            _ => [224, 170, 94, 255],
        };
        font::stamp_bytes(&mut image.bytes, w, h, text, x, y, *px, color);
        // A few labels need a second line to stay legible in a 256 px cell.
        let second = match i {
            3 => Some(("STEM BOLT", 3, oy as i32 + 142)),
            6 => Some(("HOT.", 5, oy as i32 + 146)),
            15 => Some(("PARADISE", 4, oy as i32 + 146)),
            _ => None,
        };
        if let Some((line, px2, y2)) = second {
            let w2 = font::stencil_width(line, px2 as f32);
            let x2 = ox as i32 + ((CELL as f32 - w2) * 0.5) as i32;
            font::stamp_bytes(&mut image.bytes, w, h, line, x2, y2, px2, color);
        }
    }
    image_texture(&image)
}

/// Oil-stained cargo deck plating for the Diesel Decks entry bay.
fn build_diesel_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(40, 33, 26, 255);
        c = scale(c, 0.78 + noise(x, y, 1201) * 0.38);
        // Heavy plate seams with a worn bronze chamfer.
        if sx < 2 || sy < 2 {
            c = rgba(9, 8, 7, 255);
        } else if sx < 5 || sy < 5 {
            c = rgba(92, 76, 53, 255);
        }
        // Sparse diamond tread, worn almost smooth in the walk lanes.
        let tx = sx as i32 - 32;
        let ty = sy as i32 - 32;
        let d1 = (tx + ty).rem_euclid(18);
        let d2 = (tx - ty).rem_euclid(18);
        if (d1 < 2 || d2 < 2) && noise(x / 4, y / 4, 1301) > 0.42 {
            c = blend(c, rgba(102, 87, 64, 255), 0.42);
        }
        // Old dock-side hazard paint, scuffed away at the plate edges.
        if sx > 9 && sx < 19 && (y / 24) % 3 != 0 {
            c = blend(c, rgba(154, 118, 28, 255), 0.34);
        }
        // Oil pooling and rust creeping from the seams.
        if noise(x / 8, y / 8, 1277) > 0.78 {
            c = blend(c, rgba(7, 7, 7, 255), 0.52);
        }
        if (sx < 11 || sy < 11) && noise(x, y, 1319) > 0.62 {
            c = blend(c, rgba(112, 57, 24, 255), 0.42);
        }
        if hash(x / 2, y / 2, 1327) > 4_294_600_000 {
            c = blend(c, rgba(104, 101, 92, 255), 0.30);
        }
        c
    })
}

/// Worn lino and mildewed carpet tiles from the crew bunk room.
fn build_bunk_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let checker = ((x / 64) + (y / 64)) % 2 == 0;
        let mut c = if checker {
            rgba(72, 64, 44, 255)
        } else {
            rgba(47, 54, 38, 255)
        };
        c = scale(c, 0.80 + noise(x, y, 1409) * 0.32);
        // Tile seams and a scuffed vinyl bevel.
        if sx < 2 || sy < 2 {
            c = rgba(20, 20, 15, 255);
        } else if sx < 4 || sy < 4 {
            c = blend(c, rgba(126, 112, 78, 255), 0.34);
        }
        // Faded 1970s fleck pattern.
        if hash(x / 2, y / 2, 1423) > 4_294_500_000 {
            c = blend(c, rgba(146, 132, 98, 255), 0.30);
        }
        // Curry spills, boot scuffs and damp patches.
        if smooth_noise(x / 7, y / 7, 16, 1439) > 0.72 {
            c = blend(c, rgba(128, 64, 20, 255), 0.28);
        }
        if noise(x / 13, y / 13, 1451) > 0.84 {
            c = blend(c, rgba(16, 19, 15, 255), 0.45);
        }
        if noise(x / 31, y / 31, 1459) > 0.80 {
            c = blend(c, rgba(64, 78, 66, 255), 0.35);
        }
        c
    })
}

/// Painted bunk-room wall panels: institutional beige over olive steel.
fn build_bunk_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(91, 82, 60, 255);
        c = scale(c, 0.82 + smooth_noise(x, y, 32, 1471) * 0.30);
        // Riveted panel seams.
        if sx < 2 || sy < 2 {
            c = rgba(24, 23, 18, 255);
        } else if sx < 4 || sy < 4 {
            c = rgba(137, 124, 92, 255);
        }
        // Faded unit stripe across the upper panel.
        if sy > 44 && sy < 52 {
            c = blend(c, rgba(44, 67, 79, 255), 0.55);
        }
        if sy > 84 && sy < 87 {
            c = blend(c, rgba(148, 116, 48, 255), 0.35);
        }
        // Water staining, fingerprints and a little curry.
        if noise(x / 5, y / 19, 1483) > 0.80 {
            c = scale(c, 0.72);
        }
        if smooth_noise(x / 9, y / 9, 16, 1499) > 0.76 {
            c = blend(c, rgba(112, 62, 24, 255), 0.25);
        }
        if hash(x, y, 1511) > 4_294_700_000 {
            c = blend(c, rgba(154, 146, 116, 255), 0.30);
        }
        c
    })
}

/// Wet blue service tiles for the laundry floor.
fn build_laundry_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 32;
        let sy = y % 32;
        let mut c = if ((x / 32) + (y / 32)) % 2 == 0 {
            rgba(49, 66, 70, 255)
        } else {
            rgba(37, 51, 55, 255)
        };
        c = scale(c, 0.80 + noise(x, y, 1601) * 0.32);
        if sx < 2 || sy < 2 {
            c = rgba(13, 18, 19, 255);
        } else if sx < 3 || sy < 3 {
            c = blend(c, rgba(114, 132, 133, 255), 0.32);
        }
        // Standing water and soap scum.
        if smooth_noise(x / 11, y / 11, 16, 1613) > 0.70 {
            c = blend(c, rgba(42, 86, 96, 255), 0.34);
        }
        if hash(x / 3, y / 3, 1627) > 4_294_300_000 {
            c = blend(c, rgba(176, 193, 190, 255), 0.28);
        }
        // Central drain grate motif.
        let dx = (sx as i32 - 16).abs();
        let dy = (sy as i32 - 16).abs();
        if dx < 5 && dy < 5 && (dx + dy) % 2 == 0 {
            c = rgba(13, 16, 17, 255);
        }
        c
    })
}

/// White-blue ceramic wall tiles with grout and mould for the laundry.
fn build_laundry_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 32;
        let sy = y % 32;
        let mut c = rgba(122, 139, 139, 255);
        c = scale(c, 0.84 + noise(x, y, 1709) * 0.24);
        if sx < 2 || sy < 2 {
            c = rgba(45, 57, 58, 255);
        } else if sx < 4 || sy < 4 {
            c = rgba(164, 181, 177, 255);
        }
        if sy > 22 {
            c = blend(c, rgba(70, 100, 105, 255), 0.20);
        }
        // Mould creeping out of the grout lines.
        if (sx < 5 || sy < 5) && noise(x, y, 1721) > 0.55 {
            c = blend(c, rgba(38, 61, 47, 255), 0.45);
        }
        if noise(x / 6, y / 14, 1733) > 0.82 {
            c = scale(c, 0.74);
        }
        c
    })
}

/// Red-and-cream galley checker tile, grease-stained around the stoves.
fn build_galley_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let checker = ((x / 64) + (y / 64)) % 2 == 0;
        let mut c = if checker {
            rgba(113, 45, 32, 255)
        } else {
            rgba(133, 119, 91, 255)
        };
        c = scale(c, 0.80 + noise(x, y, 1801) * 0.30);
        if sx < 2 || sy < 2 {
            c = rgba(28, 22, 18, 255);
        } else if sx < 4 || sy < 4 {
            c = blend(c, rgba(188, 176, 146, 255), 0.28);
        }
        // Grease and turmeric stains.
        if smooth_noise(x / 9, y / 9, 16, 1811) > 0.68 {
            c = blend(c, rgba(82, 44, 16, 255), 0.34);
        }
        if noise(x / 17, y / 17, 1823) > 0.82 {
            c = blend(c, rgba(180, 112, 22, 255), 0.25);
        }
        if hash(x / 2, y / 2, 1831) > 4_294_600_000 {
            c = scale(c, 0.70);
        }
        c
    })
}

/// Brushed stainless kitchen panels with heat bloom and curry splashes.
fn build_galley_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(101, 104, 101, 255);
        c = scale(c, 0.78 + noise(x / 2, y, 1901) * 0.30);
        // Vertical brushed grain.
        if x % 3 == 0 {
            c = scale(c, 0.92);
        }
        if sx < 2 || sy < 2 {
            c = rgba(33, 35, 34, 255);
        } else if sx < 4 || sy < 4 {
            c = blend(c, rgba(172, 176, 170, 255), 0.34);
        }
        // Heat discolouration above the ranges.
        if smooth_noise(x / 13, y / 13, 16, 1913) > 0.66 {
            c = blend(c, rgba(112, 72, 40, 255), 0.26);
        }
        if noise(x / 5, y / 9, 1929) > 0.84 {
            c = blend(c, rgba(120, 58, 20, 255), 0.35);
        }
        if hash(x, y, 1931) > 4_294_600_000 {
            c = blend(c, rgba(190, 190, 178, 255), 0.28);
        }
        c
    })
}

/// Drive Room deck: blue-grey plates with cable ducts and Holly tracer lines.
fn build_drive_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(28, 39, 49, 255);
        c = scale(c, 0.80 + noise(x, y, 2003) * 0.34);
        if sx < 2 || sy < 2 {
            c = rgba(7, 12, 16, 255);
        } else if sx < 5 || sy < 5 {
            c = rgba(58, 82, 96, 255);
        }
        // Recessed cable channel down the plate centre.
        if sx > 26 && sx < 38 {
            c = scale(c, 0.72);
            if sx == 32 {
                c = blend(c, rgba(34, 126, 142, 255), 0.42);
            }
        }
        // Holly-blue service traces and status ticks.
        if sy == 14 || sy == 50 {
            if (x / 5 + y / 9) % 11 < 2 {
                c = blend(c, rgba(46, 152, 166, 255), 0.45);
            }
        }
        if noise(x / 7, y / 7, 2017) > 0.84 {
            c = blend(c, rgba(8, 10, 12, 255), 0.45);
        }
        if hash(x / 2, y / 2, 2029) > 4_294_500_000 {
            c = blend(c, rgba(84, 116, 128, 255), 0.30);
        }
        c
    })
}

/// Room-name and channel banners for the Diesel Decks. 4x2 cells of 512x256.
fn build_diesel_signs() -> Texture2D {
    const CELL_W: u32 = 512;
    const CELL_H: u32 = 256;
    let w = CELL_W * 4;
    let h = CELL_H * 2;
    let mut image = make_image(w, h, |x, y| {
        let cx = x % CELL_W;
        let cy = y % CELL_H;
        let idx = (y / CELL_H) * 4 + (x / CELL_W);
        let mut c = match idx {
            0 => rgba(27, 24, 18, 255),
            1 => rgba(30, 27, 20, 255),
            2 => rgba(14, 24, 32, 255),
            3 => rgba(18, 29, 31, 255),
            4 => rgba(33, 20, 16, 255),
            5 => rgba(15, 22, 33, 255),
            6 => rgba(28, 18, 15, 255),
            _ => rgba(24, 20, 14, 255),
        };
        c = scale(c, 0.84 + noise(x, y, 2111 + idx * 31) * 0.28);
        // Steel frame, inner keyline and rivets.
        if cx < 8 || cy < 8 || cx >= CELL_W - 8 || cy >= CELL_H - 8 {
            c = rgba(126, 116, 94, 255);
        }
        if cx < 14 || cy < 14 || cx >= CELL_W - 14 || cy >= CELL_H - 14 {
            c = scale(c, 0.52);
        }
        for (rx, ry) in [(26u32, 26u32), (486, 26), (26, 230), (486, 230)] {
            let dx = cx as i32 - rx as i32;
            let dy = cy as i32 - ry as i32;
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 4.0 {
                c = if d < 2.0 {
                    rgba(164, 152, 122, 255)
                } else {
                    rgba(12, 12, 10, 255)
                };
            }
        }
        // Accent rail and bottom stencil band.
        let accent = match idx {
            0 => rgba(188, 140, 28, 255),
            1 => rgba(174, 106, 34, 255),
            2 => rgba(40, 132, 160, 255),
            3 => rgba(42, 146, 152, 255),
            4 => rgba(190, 78, 28, 255),
            5 => rgba(52, 120, 190, 255),
            6 => rgba(196, 68, 30, 255),
            _ => rgba(196, 154, 42, 255),
        };
        if cy > 20 && cy < 27 {
            c = accent;
        }
        if cy > 222 && cy < 230 {
            c = blend(c, accent, 0.45);
        }
        // Panel seams.
        if cx % 256 < 2 {
            c = rgba(10, 10, 8, 255);
        }
        c
    });

    let labels: [(&str, &str, u8); 8] = [
        ("CARGO BAY", "DOCKING CRADLE 01", 0),
        ("BUNK ROOM", "SMEG HEADS ONLY", 1),
        ("OBSERVATION", "GAZPACHO LOUNGE", 2),
        ("LAUNDRY", "SERVICE CORRIDOR", 3),
        ("GALLEY", "CURRY NIGHT", 4),
        ("DRIVE ROOM", "HOLLY HUB", 5),
        ("ENGINE ROOM", "REALITY DOOR", 6),
        ("DIESEL DECKS", "CHANNEL 01 // RED DWARF", 7),
    ];
    let colors = [
        [236, 208, 142, 255],
        [238, 204, 156, 255],
        [196, 230, 240, 255],
        [190, 232, 232, 255],
        [242, 196, 148, 255],
        [198, 220, 246, 255],
        [240, 190, 150, 255],
        [244, 214, 128, 255],
    ];
    for (i, (main, sub, _)) in labels.iter().enumerate() {
        let col = (i % 4) as u32;
        let row = (i / 4) as u32;
        let ox = col * CELL_W;
        let oy = row * CELL_H;
        let main_px = 7;
        let tw = font::stencil_width(main, main_px as f32);
        let x = ox as i32 + ((CELL_W as f32 - tw) * 0.5) as i32;
        font::stamp_bytes(
            &mut image.bytes,
            w,
            h,
            main,
            x + 2,
            oy as i32 + 78,
            main_px,
            [18, 16, 12, 255],
        );
        font::stamp_bytes(
            &mut image.bytes,
            w,
            h,
            main,
            x,
            oy as i32 + 74,
            main_px,
            colors[i],
        );
        let sub_px = 3;
        let sw = font::stencil_width(sub, sub_px as f32);
        let sx = ox as i32 + ((CELL_W as f32 - sw) * 0.5) as i32;
        font::stamp_bytes(
            &mut image.bytes,
            w,
            h,
            sub,
            sx,
            oy as i32 + 152,
            sub_px,
            [190, 198, 188, 255],
        );
    }
    image_texture(&image)
}

/// Red Dwarf-only sticker atlas for the Diesel Decks. 4x4 cells of 256x256.
/// Deliberately excludes references owned by other shows.
fn build_diesel_decals() -> Texture2D {
    const CELL: u32 = 256;
    let w = 1024;
    let h = 1024;
    let mut image = make_image(w, h, |x, y| {
        let cx = x % CELL;
        let cy = y % CELL;
        let idx = (y / CELL) * 4 + (x / CELL);
        let mut c = match idx % 4 {
            0 => rgba(29, 25, 17, 255),
            1 => rgba(23, 31, 33, 255),
            2 => rgba(31, 20, 17, 255),
            _ => rgba(19, 27, 24, 255),
        };
        c = scale(c, 0.80 + noise(x, y, 2203 + idx * 43) * 0.34);
        if cx < 6 || cy < 6 || cx >= CELL - 6 || cy >= CELL - 6 {
            c = rgba(126, 112, 82, 255);
        }
        if cx < 11 || cy < 11 || cx >= CELL - 11 || cy >= CELL - 11 {
            c = scale(c, 0.56);
        }
        if (cx as i32 - 128).abs() < 2 || (cy as i32 - 128).abs() < 2 {
            c = scale(c, 0.72);
        }
        for (rx, ry) in [(22u32, 22u32), (234, 22), (22, 234), (234, 234)] {
            let dx = cx as i32 - rx as i32;
            let dy = cy as i32 - ry as i32;
            let d = ((dx * dx + dy * dy) as f32).sqrt();
            if d < 4.0 {
                c = if d < 2.0 {
                    rgba(162, 146, 104, 255)
                } else {
                    rgba(13, 12, 10, 255)
                };
            }
        }
        if cy > 17 && cy < 25 {
            c = match idx % 3 {
                0 => rgba(176, 134, 30, 255),
                1 => rgba(30, 116, 142, 255),
                _ => rgba(154, 68, 26, 255),
            };
        }
        if noise(x / 3, y / 3, 2213 + idx) > 0.90 {
            c = scale(c, 0.70);
        }
        c
    });

    let labels: [(&str, i32); 16] = [
        ("SMEG", 10),
        ("STARBUG", 6),
        ("HOLLY", 8),
        ("VINDALOO", 4),
        ("GAZPACHO", 5),
        ("CURRY", 8),
        ("BUNK 3", 8),
        ("LAUNDRY", 6),
        ("GALLEY", 8),
        ("DRIVE", 9),
        ("ENGINE", 8),
        ("REALITY", 7),
        ("NO SMEG", 6),
        ("FUSE 1", 7),
        ("FUSE 2", 7),
        ("FUSE 3", 7),
    ];
    let colors = [
        [236, 220, 170, 255],
        [182, 222, 226, 255],
        [170, 220, 246, 255],
        [236, 172, 104, 255],
        [206, 230, 206, 255],
        [244, 192, 104, 255],
        [210, 210, 160, 255],
        [186, 224, 226, 255],
        [236, 204, 150, 255],
        [178, 208, 236, 255],
        [222, 176, 140, 255],
        [164, 238, 226, 255],
        [238, 184, 140, 255],
        [250, 220, 130, 255],
        [250, 220, 130, 255],
        [250, 220, 130, 255],
    ];
    for (i, (text, px)) in labels.iter().enumerate() {
        let col = (i % 4) as u32;
        let row = (i / 4) as u32;
        let ox = col * CELL;
        let oy = row * CELL;
        let tw = font::stencil_width(text, *px as f32);
        let x = ox as i32 + ((CELL as f32 - tw) * 0.5) as i32;
        let y = oy as i32 + if i == 11 { 82 } else { 106 };
        font::stamp_bytes(&mut image.bytes, w, h, text, x, y, *px, colors[i]);
        if i == 11 {
            let w2 = font::stencil_width("DOOR", 8.0);
            let x2 = ox as i32 + ((CELL as f32 - w2) * 0.5) as i32;
            font::stamp_bytes(
                &mut image.bytes,
                w,
                h,
                "DOOR",
                x2,
                oy as i32 + 144,
                8,
                colors[i],
            );
        }
        if i == 5 {
            let w2 = font::stencil_width("NIGHT", 8.0);
            let x2 = ox as i32 + ((CELL as f32 - w2) * 0.5) as i32;
            font::stamp_bytes(
                &mut image.bytes,
                w,
                h,
                "NIGHT",
                x2,
                oy as i32 + 144,
                8,
                colors[i],
            );
        }
    }
    image_texture(&image)
}

/// Flickering "reality door" holo-screen texture: a cold starfield vortex
/// behind a Holly-blue scanline frame.
fn build_reality_door() -> Texture2D {
    make_texture(512, 512, |x, y| {
        let dx = (x as f32 - 255.5) / 255.5;
        let dy = (y as f32 - 255.5) / 255.5;
        let r = (dx * dx + dy * dy).sqrt();
        let angle = dy.atan2(dx);
        let mut c = rgba(4, 10, 16, 255);
        // Swirling rings and a bright vertical reality tear.
        let rings = ((r * 22.0 - angle * 2.0).sin() * 0.5 + 0.5).powf(2.4);
        c = blend(
            c,
            rgba(24, 118, 138, 255),
            rings * (1.0 - r).max(0.0) * 0.70,
        );
        let tear = (1.0 - dx.abs() * 18.0).max(0.0);
        c = blend(c, rgba(120, 238, 228, 255), tear * 0.55);
        // Starfield speckle.
        if hash(x, y, 2309) > 4_294_800_000 {
            c = blend(c, rgba(196, 234, 240, 255), 0.55);
        }
        // Scanlines, screen bezel and corner brackets.
        if y % 6 == 0 {
            c = scale(c, 0.84);
        }
        if x < 8 || y < 8 || x >= 504 || y >= 504 {
            c = rgba(78, 112, 118, 255);
        }
        if (x as i32 - 48).abs() < 3 || (y as i32 - 48).abs() < 3 {
            c = blend(c, rgba(104, 210, 206, 255), 0.42);
        }
        // Low-level static bands.
        if noise(x / 17, y / 2, 2311) > 0.90 {
            c = blend(c, rgba(16, 34, 42, 255), 0.45);
        }
        c
    })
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

/// Doom-style tech-base floor: dark, scuffed steel plates with rivets,
/// rust creeping from the seams and old blood in the tread.
fn build_doom_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(46, 42, 35, 255);
        c = scale(c, 0.72 + noise(x, y, 2401) * 0.40);
        if sx < 2 || sy < 2 {
            c = rgba(8, 8, 7, 255);
        } else if sx < 4 || sy < 4 {
            c = rgba(82, 70, 52, 255);
        }
        // Corner rivets on every plate.
        let rx = (sx as i32 - 9).abs();
        let ry = (sy as i32 - 9).abs();
        if rx < 2 && ry < 2 {
            c = rgba(104, 90, 64, 255);
        }
        // Diamond tread, worn through in the walk lanes.
        let tx = sx as i32 - 32;
        let ty = sy as i32 - 32;
        if ((tx + ty).rem_euclid(20) < 2 || (tx - ty).rem_euclid(20) < 2)
            && noise(x / 3, y / 3, 2411) > 0.38
        {
            c = blend(c, rgba(96, 82, 60, 255), 0.34);
        }
        // Oil, rust and old blood.
        if noise(x / 7, y / 7, 2417) > 0.79 {
            c = blend(c, rgba(12, 11, 9, 255), 0.52);
        }
        if (sx < 12 || sy < 12) && noise(x, y, 2423) > 0.61 {
            c = blend(c, rgba(108, 48, 20, 255), 0.40);
        }
        if smooth_noise(x / 11, y / 11, 12, 2429) > 0.84 {
            c = blend(c, rgba(74, 16, 12, 255), 0.36);
        }
        c
    })
}

/// Doom-style wall: brown-grey riveted panels, vent slits, green-tinted
/// corrosion around the lower seams.
fn build_doom_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(60, 52, 41, 255);
        c = scale(c, 0.80 + smooth_noise(x, y, 32, 2437) * 0.30);
        // Heavy panel grid with a raised bevel.
        if sx < 3 || sy < 3 {
            c = rgba(10, 9, 8, 255);
        } else if sx < 6 || sy < 6 {
            c = rgba(94, 80, 58, 255);
        }
        // Rivets down the vertical seams.
        if (sx as i32 - 9).abs() < 2 && sy % 32 < 3 {
            c = blend(c, rgba(118, 102, 72, 255), 0.65);
        }
        // Vent slits in the upper half of alternate panels.
        if (sy > 34 && sy < 52) && (sx > 18 && sx < 46) && (sy % 5 < 2) {
            c = rgba(12, 12, 10, 255);
        }
        // Corrosion and grime creeping up from the floor.
        if y > 170 && noise(x / 8, y / 8, 2441) > 0.58 {
            c = blend(c, rgba(70, 58, 26, 255), 0.30);
        }
        if noise(x / 13, y / 13, 2447) > 0.86 {
            c = blend(c, rgba(20, 17, 12, 255), 0.50);
        }
        c
    })
}

/// Doom-style ceiling: near-black service panels and recessed grates.
fn build_doom_ceiling() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(34, 31, 27, 255);
        c = scale(c, 0.78 + noise(x, y, 2453) * 0.32);
        if sx < 2 || sy < 2 {
            c = rgba(6, 6, 5, 255);
        } else if sx < 5 || sy < 5 {
            c = rgba(66, 58, 44, 255);
        }
        if sx > 22 && sx < 42 && sy > 22 && sy < 42 {
            c = blend(c, rgba(12, 12, 10, 255), 0.58);
            if sx % 5 < 2 || sy % 5 < 2 {
                c = rgba(48, 43, 34, 255);
            }
        }
        if noise(x / 9, y / 9, 2459) > 0.88 {
            c = blend(c, rgba(58, 40, 18, 255), 0.28);
        }
        c
    })
}

/// Doom-style hazard trim: worn yellow/black diagonal stripes.
fn build_doom_hazard() -> Texture2D {
    make_texture(128, 128, |x, y| {
        let stripe = ((x + y) / 20) % 2 == 0;
        let mut c = if stripe {
            rgba(176, 138, 30, 255)
        } else {
            rgba(18, 17, 14, 255)
        };
        c = scale(c, 0.68 + noise(x, y, 2467) * 0.44);
        if noise(x / 3, y / 3, 2473) > 0.88 {
            c = scale(c, 0.62);
        }
        if smooth_noise(x / 17, y / 17, 20, 2477) > 0.82 {
            c = blend(c, rgba(84, 52, 20, 255), 0.34);
        }
        c
    })
}

/// Portal-style floor: clean light-grey tiles with precise seams and a
/// faint blue-grey sheen.
fn build_portal_floor() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(178, 184, 186, 255);
        c = scale(c, 0.94 + noise(x, y, 2501) * 0.10);
        if sx < 2 || sy < 2 {
            c = rgba(74, 82, 86, 255);
        } else if sx < 4 || sy < 4 {
            c = rgba(208, 214, 216, 255);
        }
        // Subtle tile bevel highlight.
        if (sx == 4 || sy == 4) && hash(x, y, 2503) > 2_000_000_000 {
            c = blend(c, rgba(232, 236, 238, 255), 0.35);
        }
        // Sparse scuffs and dust, not grime.
        if noise(x / 6, y / 6, 2507) > 0.90 {
            c = blend(c, rgba(150, 158, 162, 255), 0.30);
        }
        if smooth_noise(x / 23, y / 23, 16, 2511) > 0.86 {
            c = blend(c, rgba(170, 178, 182, 255), 0.22);
        }
        c
    })
}

/// Portal-style wall: white modular panels with grey seams and a soft
/// blue-grey bounce light.
fn build_portal_wall() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 128;
        let sy = y % 128;
        let mut c = rgba(216, 221, 223, 255);
        c = scale(c, 0.97 + smooth_noise(x, y, 48, 2519) * 0.05);
        if sx < 3 || sy < 3 {
            c = rgba(108, 118, 122, 255);
        } else if sx < 6 || sy < 6 {
            c = rgba(238, 241, 242, 255);
        }
        // Panel inset shadow along the bottom and right edges.
        if sx > 118 || sy > 118 {
            c = blend(c, rgba(172, 180, 184, 255), 0.45);
        }
        // Faint cool bounce in the lower half.
        if y > 150 {
            c = blend(c, rgba(196, 210, 214, 255), 0.18);
        }
        // Very sparse handling marks.
        if noise(x / 9, y / 9, 2521) > 0.94 {
            c = blend(c, rgba(188, 194, 196, 255), 0.30);
        }
        c
    })
}

/// Portal-style ceiling: pale modular panels with narrow seams.
fn build_portal_ceiling() -> Texture2D {
    make_texture(256, 256, |x, y| {
        let sx = x % 64;
        let sy = y % 64;
        let mut c = rgba(198, 204, 206, 255);
        c = scale(c, 0.97 + noise(x, y, 2527) * 0.05);
        if sx < 2 || sy < 2 {
            c = rgba(118, 128, 132, 255);
        } else if sx < 4 || sy < 4 {
            c = rgba(222, 227, 229, 255);
        }
        if sx > 30 && sx < 34 && sy > 30 && sy < 34 {
            c = rgba(232, 236, 238, 255);
        }
        c
    })
}

/// Portal-style hazard trim: orange/white chevrons, clean and graphic.
fn build_portal_hazard() -> Texture2D {
    make_texture(128, 128, |x, y| {
        let stripe = ((x + y) / 22) % 2 == 0;
        let mut c = if stripe {
            rgba(232, 116, 36, 255)
        } else {
            rgba(236, 240, 241, 255)
        };
        c = scale(c, 0.96 + noise(x, y, 2531) * 0.06);
        if x < 4 || y < 4 || x >= 124 || y >= 124 {
            c = rgba(120, 130, 134, 255);
        }
        c
    })
}

pub struct Textures {
    pub wall: Texture2D,
    pub floor: Texture2D,
    pub ceiling: Texture2D,
    pub crate_tex: Texture2D,
    pub hazard: Texture2D,
    pub sign: Texture2D,
    pub salvage_sign: Texture2D,
    pub warning: Texture2D,
    pub starfield: Texture2D,
    pub drive_sign: Texture2D,
    pub obs_floor: Texture2D,
    pub obs_sign: Texture2D,
    pub obs_starfield: Texture2D,
    pub engine_floor: Texture2D,
    pub engine_pipe: Texture2D,
    pub engine_sign: Texture2D,
    pub reactor_warning: Texture2D,
    pub decals: Texture2D,
    pub diesel_floor: Texture2D,
    pub bunk_floor: Texture2D,
    pub bunk_wall: Texture2D,
    pub laundry_floor: Texture2D,
    pub laundry_wall: Texture2D,
    pub galley_floor: Texture2D,
    pub galley_wall: Texture2D,
    pub drive_floor: Texture2D,
    pub diesel_signs: Texture2D,
    pub diesel_decals: Texture2D,
    pub doom_floor: Texture2D,
    pub doom_wall: Texture2D,
    pub doom_ceiling: Texture2D,
    pub doom_hazard: Texture2D,
    pub portal_floor: Texture2D,
    pub portal_wall: Texture2D,
    pub portal_ceiling: Texture2D,
    pub portal_hazard: Texture2D,
    pub reality_door: Texture2D,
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
            salvage_sign: build_salvage_sign(),
            warning: build_warning(),
            starfield: build_starfield(),
            drive_sign: build_drive_sign(),
            obs_floor: build_obs_floor(),
            obs_sign: build_obs_sign(),
            obs_starfield: build_obs_starfield(),
            engine_floor: build_engine_floor(),
            engine_pipe: build_engine_pipe(),
            engine_sign: build_engine_sign(),
            reactor_warning: build_reactor_warning(),
            decals: build_decals(),
            diesel_floor: build_diesel_floor(),
            bunk_floor: build_bunk_floor(),
            bunk_wall: build_bunk_wall(),
            laundry_floor: build_laundry_floor(),
            laundry_wall: build_laundry_wall(),
            galley_floor: build_galley_floor(),
            galley_wall: build_galley_wall(),
            drive_floor: build_drive_floor(),
            diesel_signs: build_diesel_signs(),
            diesel_decals: build_diesel_decals(),
            doom_floor: build_doom_floor(),
            doom_wall: build_doom_wall(),
            doom_ceiling: build_doom_ceiling(),
            doom_hazard: build_doom_hazard(),
            portal_floor: build_portal_floor(),
            portal_wall: build_portal_wall(),
            portal_ceiling: build_portal_ceiling(),
            portal_hazard: build_portal_hazard(),
            reality_door: build_reality_door(),
            glow: build_glow(),
            vignette: build_vignette(),
        }
    }
}
