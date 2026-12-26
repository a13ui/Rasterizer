mod utils;

use std::usize;
use minifb::{Key, Window, WindowOptions};
use utils::{point::*, rect::*, colour::*};
use image::{self, GenericImageView};
const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const WIDTH: i32 = 320;
const HEIGHT: i32 = 180;

const PX_SIZE: usize = WINDOW_WIDTH / WIDTH as usize;

fn main() {
    let mut buffer = vec![0u32; WINDOW_WIDTH * WINDOW_HEIGHT];

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(144);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        buffer.fill(0x000000);
        draw_img(&mut buffer, "assets/test.png");
        window.update_with_buffer(&buffer, WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}
fn draw_img(buffer: &mut Vec<u32>, path: &str) {
    let img = image::open(path).unwrap();
    let dimensions = img.dimensions();
    for x in 0..dimensions.0 {
        for y in 0.. dimensions.1 {
            let rgba = img.get_pixel(x, y);
            draw_px(buffer, Point { x: x as i32, y: y as i32 }, &Colour { r: rgba[0], g: rgba[1], b: rgba[2] })
        }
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
