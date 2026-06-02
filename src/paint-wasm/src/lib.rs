use wasm_bindgen::prelude::*;
use std::collections::VecDeque;

// ── helpers (not exported) ────────────────────────────────────────────────────

fn unpack(color: u32) -> (u8, u8, u8, u8) {
    (
        ((color >> 24) & 0xFF) as u8,
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8)  & 0xFF) as u8,
        ( color        & 0xFF) as u8,
    )
}

fn parse_hex(hex: &str) -> u32 {
    let h = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
    ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xFF
}

fn fill_circle(pixels: &mut [u8], cx: i32, cy: i32, radius: i32, w: u32, h: u32, r: u8, g: u8, b: u8, a: u8) {
    for dy in -radius..=radius {
        for dx in -radius..=radius {
            if dx * dx + dy * dy > radius * radius { continue; }
            let px = cx + dx;
            let py = cy + dy;
            if px < 0 || py < 0 || px >= w as i32 || py >= h as i32 { continue; }
            let idx = ((py as u32 * w + px as u32) * 4) as usize;
            pixels[idx]     = r;
            pixels[idx + 1] = g;
            pixels[idx + 2] = b;
            pixels[idx + 3] = a;
        }
    }
}

fn draw_line_pixels(pixels: &mut [u8], x0: i32, y0: i32, x1: i32, y1: i32, w: u32, color: u32, stroke_width: u32) {
    let h = pixels.len() as u32 / (w * 4);
    let (r, g, b, a) = unpack(color);
    let radius = (stroke_width / 2) as i32;
    let (mut x, mut y) = (x0, y0);
    let dx =  (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;
    loop {
        fill_circle(pixels, x, y, radius, w, h, r, g, b, a);
        if x == x1 && y == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}

fn color_dist(a: (u8, u8, u8, u8), b: (u8, u8, u8, u8)) -> u32 {
    let dr = (a.0 as i32 - b.0 as i32).pow(2);
    let dg = (a.1 as i32 - b.1 as i32).pow(2);
    let db = (a.2 as i32 - b.2 as i32).pow(2);
    let da = (a.3 as i32 - b.3 as i32).pow(2);
    (dr + dg + db + da) as u32
}

fn flood_fill_pixels(pixels: &mut [u8], x: u32, y: u32, w: u32, color: u32, tolerance: u32) {
    let h = pixels.len() as u32 / (w * 4);
    if x >= w || y >= h { return; }
    let s = ((y * w + x) * 4) as usize;
    let target = (pixels[s], pixels[s+1], pixels[s+2], pixels[s+3]);
    let fill = unpack(color);
    let threshold = tolerance * tolerance;
    if color_dist(target, fill) <= threshold { return; }
    let mut queue = VecDeque::new();
    queue.push_back((x, y));
    while let Some((cx, cy)) = queue.pop_front() {
        let idx = ((cy * w + cx) * 4) as usize;
        let cur = (pixels[idx], pixels[idx+1], pixels[idx+2], pixels[idx+3]);
        if color_dist(cur, target) > threshold { continue; }
        pixels[idx]     = fill.0;
        pixels[idx + 1] = fill.1;
        pixels[idx + 2] = fill.2;
        pixels[idx + 3] = fill.3;
        if cx > 0      { queue.push_back((cx - 1, cy)); }
        if cx + 1 < w  { queue.push_back((cx + 1, cy)); }
        if cy > 0      { queue.push_back((cx, cy - 1)); }
        if cy + 1 < h  { queue.push_back((cx, cy + 1)); }
    }
}

// ── PaintEngine (the only public API) ────────────────────────────────────────

#[wasm_bindgen]
pub struct PaintEngine {
    tool: u8,        // 0 = draw, 1 = fill
    color: u32,
    stroke_width: u32,
    tolerance: u32,
    is_drawing: bool,
    last_x: i32,
    last_y: i32,
}

#[wasm_bindgen]
impl PaintEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> PaintEngine {
        PaintEngine {
            tool: 0,
            color: 0x000000FF,
            stroke_width: 4,
            tolerance: 30,
            is_drawing: false,
            last_x: 0,
            last_y: 0,
        }
    }

    pub fn set_tool(&mut self, tool: &str) {
        self.tool = if tool == "fill" { 1 } else { 0 };
    }

    pub fn set_color(&mut self, hex: &str) {
        self.color = parse_hex(hex);
    }

    pub fn mouse_down(&mut self, pixels: &mut [u8], width: u32, x: i32, y: i32) {
        if self.tool == 1 {
            flood_fill_pixels(pixels, x as u32, y as u32, width, self.color, self.tolerance);
        } else {
            self.is_drawing = true;
            self.last_x = x;
            self.last_y = y;
            draw_line_pixels(pixels, x, y, x, y, width, self.color, self.stroke_width);
        }
    }

    /// Returns true if pixels were modified (caller should putImageData).
    pub fn mouse_move(&mut self, pixels: &mut [u8], width: u32, x: i32, y: i32) -> bool {
        if !self.is_drawing { return false; }
        draw_line_pixels(pixels, self.last_x, self.last_y, x, y, width, self.color, self.stroke_width);
        self.last_x = x;
        self.last_y = y;
        true
    }

    pub fn mouse_up(&mut self) {
        self.is_drawing = false;
    }
}
