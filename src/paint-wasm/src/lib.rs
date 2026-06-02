use wasm_bindgen::prelude::*;
use std::collections::VecDeque;

fn unpack(color: u32) -> (u8, u8, u8, u8) {
    (
        ((color >> 24) & 0xFF) as u8,
        ((color >> 16) & 0xFF) as u8,
        ((color >> 8)  & 0xFF) as u8,
        ( color        & 0xFF) as u8,
    )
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

/// Draws a line from (x0,y0) to (x1,y1) using Bresenham's algorithm.
/// color is packed as 0xRRGGBBAA. stroke_width is diameter in pixels.
#[wasm_bindgen]
pub fn draw_line(pixels: &mut [u8], x0: i32, y0: i32, x1: i32, y1: i32, canvas_width: u32, color: u32, stroke_width: u32) {
    let h = pixels.len() as u32 / (canvas_width * 4);
    let (r, g, b, a) = unpack(color);
    let radius = (stroke_width / 2) as i32;

    let (mut x, mut y) = (x0, y0);
    let dx =  (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        fill_circle(pixels, x, y, radius, canvas_width, h, r, g, b, a);
        if x == x1 && y == y1 { break; }
        let e2 = 2 * err;
        if e2 >= dy { err += dy; x += sx; }
        if e2 <= dx { err += dx; y += sy; }
    }
}

fn color_distance(a: (u8, u8, u8, u8), b: (u8, u8, u8, u8)) -> u32 {
    let dr = (a.0 as i32 - b.0 as i32).pow(2);
    let dg = (a.1 as i32 - b.1 as i32).pow(2);
    let db = (a.2 as i32 - b.2 as i32).pow(2);
    let da = (a.3 as i32 - b.3 as i32).pow(2);
    (dr + dg + db + da) as u32
}

/// Flood fills connected pixels from (x,y) with color.
/// color is packed as 0xRRGGBBAA. tolerance controls how different a pixel
/// can be from the target color and still be filled (0 = exact match).
#[wasm_bindgen]
pub fn flood_fill(pixels: &mut [u8], x: u32, y: u32, width: u32, color: u32, tolerance: u32) {
    let height = pixels.len() as u32 / (width * 4);
    if x >= width || y >= height { return; }

    let start = ((y * width + x) * 4) as usize;
    let target = (pixels[start], pixels[start+1], pixels[start+2], pixels[start+3]);
    let fill = unpack(color);
    let threshold = tolerance * tolerance;

    if color_distance(target, fill) <= threshold { return; }

    let mut queue = VecDeque::new();
    queue.push_back((x, y));

    while let Some((cx, cy)) = queue.pop_front() {
        let idx = ((cy * width + cx) * 4) as usize;
        let current = (pixels[idx], pixels[idx+1], pixels[idx+2], pixels[idx+3]);
        if color_distance(current, target) > threshold { continue; }
        pixels[idx]     = fill.0;
        pixels[idx + 1] = fill.1;
        pixels[idx + 2] = fill.2;
        pixels[idx + 3] = fill.3;
        if cx > 0          { queue.push_back((cx - 1, cy)); }
        if cx + 1 < width  { queue.push_back((cx + 1, cy)); }
        if cy > 0          { queue.push_back((cx, cy - 1)); }
        if cy + 1 < height { queue.push_back((cx, cy + 1)); }
    }
}
