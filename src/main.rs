use std::usize;

use minifb::{Key, Window, WindowOptions};

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const WIDTH: i32 = 320;
const HEIGHT: i32 = 180;

const PX_SIZE: usize = 1920 / 320;

fn main() {
    let mut buffer = vec![0u32; WINDOW_WIDTH * WINDOW_HEIGHT];

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(144);

    let orange = Colour { r: 255, g: 127, b: 0 };

    while window.is_open() && !window.is_key_down(Key::Escape) {
        buffer.fill(0x000000);
        
        draw_px(&mut buffer, 
            Point { x: 320, y: 180 }, 
            &orange );
        draw_px(&mut buffer, 
            Point { x: 319, y: 179 }, 
            &orange );
        draw_rect(&mut buffer, 
            Rect { x: 10, y: 10, w: 6, h: 3 }, 
            &orange );
        window.update_with_buffer(&buffer, WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}
fn draw_rect(buffer: &mut Vec<u32>, rect: Rect, colour: &Colour) {
    for x in rect.x..(rect.x + rect.w) {
        for y in rect.y..(rect.y + rect.h) {
            draw_px(buffer, Point { x, y }, &colour);
        }
    }
}
fn draw_px(buffer: &mut Vec<u32>, pixel: Point, colour: &Colour) {
    if pixel.y >= 0 && pixel.y < HEIGHT && pixel.x >= 0 && pixel.x < WIDTH {
        let top = pixel.y as usize * PX_SIZE;
        let left = pixel.x as usize * PX_SIZE;

        for x_offset in 0..PX_SIZE {
            for y_offset in 0..PX_SIZE {
                buffer[(top + y_offset) * WINDOW_WIDTH + (left + x_offset)] = colour.to_u32();
            }
        }
    }
}
struct Rect {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
struct Point {
    x: i32,
    y: i32,
}

struct Colour {
    r: u8,
    g: u8,
    b: u8,
}
impl Colour {
    fn to_u32(&self) -> u32 {
        let shift = 2u32.pow(8);
        (self.r as u32 * shift + self.g as u32) * shift + self.b as u32
    }
}