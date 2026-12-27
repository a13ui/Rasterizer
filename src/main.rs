mod utils;
mod bitmap;
mod frame;

use std::usize;
use minifb::{Key, Window, WindowOptions};
use utils::{point::*, rect::*, colour::*};
use bitmap::*;
use frame::*;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: usize = 160;
const VIRTUAL_HEIGHT: usize = 90;

const PX_SIZE: usize = WINDOW_WIDTH / VIRTUAL_WIDTH as usize;

fn main() {
    let mut frame = Frame::new(WINDOW_WIDTH, WINDOW_HEIGHT, VIRTUAL_WIDTH, VIRTUAL_HEIGHT);

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    window.set_target_fps(60);

    let bmp = Bmp::from("assets/test.png");

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame.buffer.fill(0x000000);
        frame.draw_bmp(&bmp, Point::from((6, 7)), None);
        window.update_with_buffer(&frame.buffer, WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}