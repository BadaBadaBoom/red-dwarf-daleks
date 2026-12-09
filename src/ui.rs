use macroquad::prelude::*;

use crate::font;
use crate::gfx::{pal, with_alpha};

/// All UI is authored on a fixed 1920x1080 canvas and scaled to the window.
/// This keeps the layout intact from 720p laptops to 4K desktops.
pub const VW: f32 = 1920.0;
pub const VH: f32 = 1080.0;

pub fn dimensions() -> (f32, f32) {
    (VW, VH)
}

pub fn begin_ui() {
    set_camera(&Camera2D {
        zoom: vec2(2.0 / VW, 2.0 / VH),
        target: vec2(VW * 0.5, VH * 0.5),
        ..Default::default()
    });
}

pub fn end_ui() {
    set_default_camera();
}

pub fn virtual_mouse() -> Vec2 {
    let sw = screen_width().max(1.0);
    let sh = screen_height().max(1.0);
    let (mx, my) = mouse_position();
    vec2(mx / sw * VW, my / sh * VH)
}

pub struct Menu {
    pub items: Vec<&'static str>,
    pub selected: usize,
    rects: Vec<Rect>,
}

impl Menu {
    pub fn new(items: &[&'static str]) -> Self {
        Self {
            items: items.to_vec(),
            selected: 0,
            rects: Vec::new(),
        }
    }

    pub fn update(&mut self) -> Option<usize> {
        let n = self.items.len();
        if n == 0 {
            return None;
        }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            self.selected = (self.selected + n - 1) % n;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            self.selected = (self.selected + 1) % n;
        }
        let m = virtual_mouse();
        let (mx, my) = (m.x, m.y);
        let mut hovered = None;
        for (i, r) in self.rects.iter().enumerate() {
            if mx >= r.x && mx <= r.x + r.w && my >= r.y && my <= r.y + r.h {
                hovered = Some(i);
            }
        }
        if let Some(h) = hovered {
            if h != self.selected {
                self.selected = h;
            }
        }
        if let Some(h) = hovered {
            if is_mouse_button_pressed(MouseButton::Left) {
                return Some(h);
            }
        }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::Space) {
            return Some(self.selected);
        }
        None
    }

    pub fn draw(&mut self, x: f32, y: f32, w: f32, item_h: f32, gap: f32) {
        self.rects.clear();
        for (i, label) in self.items.iter().enumerate() {
            let ry = y + i as f32 * (item_h + gap);
            let r = Rect::new(x, ry, w, item_h);
            self.rects.push(r);
            let selected = i == self.selected;
            if selected {
                draw_rectangle(r.x, r.y, r.w, r.h, Color::new(0.35, 0.025, 0.02, 0.62));
                draw_rectangle(r.x, r.y, 4.0, r.h, pal::RED);
                draw_triangle(
                    vec2(r.x + 14.0, r.y + r.h * 0.5),
                    vec2(r.x + 26.0, r.y + r.h * 0.5 - 7.0),
                    vec2(r.x + 26.0, r.y + r.h * 0.5 + 7.0),
                    pal::AMBER,
                );
            }
            let text_col = if selected {
                pal::WHITE
            } else {
                Color::new(0.54, 0.56, 0.52, 0.85)
            };
            font::stencil_text(
                &format!("{:02}", i + 1),
                r.x + 34.0,
                r.y + (r.h - 7.0 * 2.8) * 0.5,
                2.8,
                if selected {
                    pal::AMBER
                } else {
                    with_alpha(pal::AMBER, 0.3)
                },
            );
            font::stencil_text(
                label,
                r.x + 92.0,
                r.y + (r.h - 7.0 * 3.8) * 0.5,
                3.8,
                text_col,
            );
        }
    }
}

pub fn draw_scanlines(alpha: f32) {
    let (w, h) = dimensions();
    let mut y = 0.0;
    while y < h {
        draw_rectangle(0.0, y, w, 1.0, Color::new(0.0, 0.0, 0.0, alpha));
        y += 3.0;
    }
}

pub fn draw_vignette(tex: &Texture2D, tint: Color) {
    draw_texture_ex(
        tex,
        0.0,
        0.0,
        tint,
        DrawTextureParams {
            dest_size: Some(vec2(VW, VH)),
            ..Default::default()
        },
    );
}

pub fn draw_sidebar_shade() {
    let (w, h) = dimensions();
    for i in 0..24 {
        let t = i as f32 / 24.0;
        draw_rectangle(
            0.0,
            0.0,
            w * (0.30 + 0.34 * t),
            h,
            Color::new(0.0, 0.0, 0.0, 0.035 * (1.0 - t)),
        );
    }
    draw_rectangle(0.0, 0.0, w * 0.44, h, Color::new(0.0, 0.0, 0.0, 0.28));
    for i in 0..12 {
        let t = i as f32 / 12.0;
        draw_rectangle(
            0.0,
            0.0,
            w * (0.30 + 0.10 * t),
            h,
            Color::new(0.0, 0.0, 0.0, 0.035 * (1.0 - t)),
        );
    }
    draw_rectangle(0.0, 0.0, w * 0.38, h, Color::new(0.0, 0.0, 0.0, 0.24));
}

pub fn draw_panel(x: f32, y: f32, w: f32, h: f32, alpha: f32) {
    draw_rectangle(x, y, w, h, Color::new(0.015, 0.022, 0.028, alpha));
    draw_rectangle_lines(x, y, w, h, 1.0, Color::new(0.38, 0.32, 0.26, 0.55));
    draw_rectangle(x, y, w, 2.0, Color::new(0.72, 0.12, 0.08, 0.65));
    corner_brackets(x, y, w, h, pal::AMBER, 16.0);
}

pub fn corner_brackets(x: f32, y: f32, w: f32, h: f32, color: Color, len: f32) {
    let c = with_alpha(color, 0.65);
    draw_line(x, y, x + len, y, 2.0, c);
    draw_line(x, y, x, y + len, 2.0, c);
    draw_line(x + w, y, x + w - len, y, 2.0, c);
    draw_line(x + w, y, x + w, y + len, 2.0, c);
    draw_line(x, y + h, x + len, y + h, 2.0, c);
    draw_line(x, y + h, x, y + h - len, 2.0, c);
    draw_line(x + w, y + h, x + w - len, y + h, 2.0, c);
    draw_line(x + w, y + h, x + w, y + h - len, 2.0, c);
}

pub fn draw_keycap(x: f32, y: f32, label: &str, width: f32) {
    let h = 34.0;
    draw_rectangle(x, y, width, h, Color::new(0.10, 0.11, 0.11, 0.9));
    draw_rectangle_lines(x, y, width, h, 1.0, Color::new(0.58, 0.53, 0.42, 0.7));
    draw_rectangle(x, y, width, 2.0, Color::new(0.7, 0.62, 0.45, 0.5));
    let tw = font::stencil_width(label, 2.0);
    font::stencil_text(label, x + (width - tw) * 0.5, y + 9.0, 2.0, pal::WHITE);
}

pub fn draw_wrapped(
    text: &str,
    x: f32,
    y: f32,
    max_w: f32,
    size: f32,
    line_h: f32,
    color: Color,
) -> f32 {
    let mut cy = y;
    for paragraph in text.split('\n') {
        if paragraph.is_empty() {
            cy += line_h * 0.6;
            continue;
        }
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let candidate = if line.is_empty() {
                word.to_string()
            } else {
                format!("{line} {word}")
            };
            let width = measure_text(&candidate, None, size as u16, 1.0).width;
            if width > max_w && !line.is_empty() {
                draw_text(&line, x, cy, size, color);
                cy += line_h;
                line = word.to_string();
            } else {
                line = candidate;
            }
        }
        if !line.is_empty() {
            draw_text(&line, x, cy, size, color);
            cy += line_h;
        }
    }
    cy
}

/// 2D blueprint-style Dalek for mission screens.
pub fn draw_dalek_schematic(cx: f32, base_y: f32, h: f32, line: Color, accent: Color) {
    let c = with_alpha(line, 0.75);
    let w = h * 0.46;
    // skirt
    draw_line(
        cx - w * 0.5,
        base_y,
        cx - w * 0.30,
        base_y - h * 0.52,
        2.0,
        c,
    );
    draw_line(
        cx + w * 0.5,
        base_y,
        cx + w * 0.30,
        base_y - h * 0.52,
        2.0,
        c,
    );
    draw_line(cx - w * 0.5, base_y, cx + w * 0.5, base_y, 2.0, c);
    for i in 1..4 {
        let t = i as f32 / 4.0;
        let y = base_y - h * 0.52 * t;
        let ww = w * (0.5 - 0.2 * t);
        draw_line(cx - ww, y, cx + ww, y, 1.0, with_alpha(line, 0.45));
    }
    // skirt hemispheres
    for row in 0..3 {
        for col in 0..5 {
            let x = cx + (col as f32 - 2.0) * w * 0.14 + if row % 2 == 0 { 0.0 } else { w * 0.07 };
            let y = base_y - h * (0.12 + row as f32 * 0.15);
            draw_circle(x, y, h * 0.018, with_alpha(accent, 0.5));
        }
    }
    // shoulders
    draw_line(
        cx - w * 0.30,
        base_y - h * 0.52,
        cx - w * 0.42,
        base_y - h * 0.68,
        2.0,
        c,
    );
    draw_line(
        cx + w * 0.30,
        base_y - h * 0.52,
        cx + w * 0.42,
        base_y - h * 0.68,
        2.0,
        c,
    );
    draw_line(
        cx - w * 0.42,
        base_y - h * 0.68,
        cx + w * 0.42,
        base_y - h * 0.68,
        2.0,
        c,
    );
    // neck
    draw_line(
        cx - w * 0.13,
        base_y - h * 0.68,
        cx - w * 0.13,
        base_y - h * 0.76,
        2.0,
        c,
    );
    draw_line(
        cx + w * 0.13,
        base_y - h * 0.68,
        cx + w * 0.13,
        base_y - h * 0.76,
        2.0,
        c,
    );
    // dome
    draw_circle(cx, base_y - h * 0.84, h * 0.115, with_alpha(accent, 0.12));
    draw_circle_lines(cx, base_y - h * 0.84, h * 0.115, 2.0, c);
    // eye
    draw_line(
        cx,
        base_y - h * 0.84,
        cx + w * 0.34,
        base_y - h * 0.88,
        2.0,
        c,
    );
    draw_circle(cx + w * 0.34, base_y - h * 0.88, h * 0.024, accent);
    draw_circle_lines(cx + w * 0.34, base_y - h * 0.88, h * 0.04, 1.5, c);
    // arms
    draw_line(
        cx - w * 0.32,
        base_y - h * 0.62,
        cx - w * 0.48,
        base_y - h * 0.52,
        2.0,
        c,
    );
    draw_circle(
        cx - w * 0.49,
        base_y - h * 0.51,
        h * 0.03,
        with_alpha(accent, 0.6),
    );
    draw_line(
        cx + w * 0.32,
        base_y - h * 0.62,
        cx + w * 0.48,
        base_y - h * 0.58,
        2.0,
        c,
    );
    draw_line(
        cx + w * 0.48,
        base_y - h * 0.58,
        cx + w * 0.48,
        base_y - h * 0.54,
        3.0,
        c,
    );
    // scan ticks
    for i in 0..5 {
        let y = base_y - h * (0.1 + i as f32 * 0.18);
        draw_line(
            cx - w * 0.72,
            y,
            cx - w * 0.64,
            y,
            1.0,
            with_alpha(accent, 0.4),
        );
    }
}

pub fn draw_starfield(time: f32) {
    let (w, h) = dimensions();
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.006, 0.008, 0.014, 1.0));
    // dim red dwarf star
    let sx = w * 0.90;
    let sy = h * 0.14;
    for (r, a) in [
        (h * 0.40, 0.008),
        (h * 0.28, 0.014),
        (h * 0.19, 0.024),
        (h * 0.12, 0.05),
        (h * 0.07, 0.14),
    ] {
        draw_circle(sx, sy, r, Color::new(0.75, 0.11, 0.05, a));
    }
    draw_circle(sx, sy, h * 0.045, Color::new(0.95, 0.23, 0.10, 0.65));
    // stars
    for i in 0..170 {
        let seed = (i as u32).wrapping_mul(2_654_435_761);
        let nx = ((seed ^ (seed >> 13)) as f32 / u32::MAX as f32).fract();
        let ny = ((seed.rotate_left(7) ^ 0x9e37_79b9) as f32 / u32::MAX as f32).fract();
        let x = (nx * w + time * (4.0 + (i % 5) as f32)) % w;
        let y = ny * h;
        let tw = 0.35 + 0.65 * ((time * 1.7 + i as f32 * 0.37).sin() * 0.5 + 0.5);
        let size = 0.7 + (i % 3) as f32 * 0.55;
        draw_circle(x, y, size, Color::new(0.72, 0.78, 0.82, 0.25 + tw * 0.45));
    }
    // thin horizon line
    draw_line(
        0.0,
        h * 0.78,
        w,
        h * 0.78,
        1.0,
        Color::new(0.4, 0.12, 0.08, 0.25),
    );
}

pub fn blinking(time: f32) -> bool {
    (time * 1.8).fract() < 0.62
}
