mod utils;
mod bitmap;

use std::usize;
use minifb::{Key, Window, WindowOptions};
use utils::{point::*, rect::*, colour::*};
use bitmap::*;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const WIDTH: i32 = 160;
const HEIGHT: i32 = 90;

const PX_SIZE: usize = WINDOW_WIDTH / WIDTH as usize;

fn main() {
    let mut buffer = vec![0u32; WINDOW_WIDTH * WINDOW_HEIGHT];

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(60);

    let bmp = Bmp::from("assets/test.png");

    while window.is_open() && !window.is_key_down(Key::Escape) {
        buffer.fill(0x000000);
        window.update_with_buffer(&buffer, WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}
fn draw_img(buffer: &mut Vec<u32>, bmp: &Bmp, top_left: Point, src: Option<Rect>) {
    let src = if src.is_some() { src.unwrap()
    } else {
        Rect::from(bmp.get_size())
    };
    let size = src.get_size();
    for point in Rect::from(size) {
        let colour = bmp.get_px(src.get_position() + point);
        draw_px(buffer, top_left + point, &colour);
    }

}
fn draw_rect(buffer: &mut Vec<u32>, rect: Rect, colour: &Colour) {
    for point in rect {
        draw_px(buffer, point, &colour);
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
