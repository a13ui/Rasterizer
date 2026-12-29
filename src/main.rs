mod utils;

use minifb::{Key, Window, WindowOptions};
use utils::Grid;

use crate::utils::Rect;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 160;
const VIRTUAL_HEIGHT: i32 = 90;

const SCALE: usize = WINDOW_WIDTH / VIRTUAL_WIDTH as usize;

fn main() {
    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();
    window.set_target_fps(60);

    let mut frame_buffer = Grid::<u32>::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32, 0x000000);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame_buffer.fill(0x000000);
        frame_buffer.set_rect(Rect::from((100, 100, 100, 100)), 0xFF0000);
        window.update_with_buffer(frame_buffer.elements(), WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}
