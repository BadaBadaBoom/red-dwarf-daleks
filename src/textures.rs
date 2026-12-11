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
            glow: build_glow(),
            vignette: build_vignette(),
        }
    }
}
