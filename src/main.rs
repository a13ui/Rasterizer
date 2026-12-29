mod utils;

use minifb::{Key, Window, WindowOptions};
use utils::{Grid, Colour, Point};

use crate::utils::Rect;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 160;
const VIRTUAL_HEIGHT: i32 = 90;

const SCALE: Point = Point { x: WINDOW_WIDTH as i32 / VIRTUAL_WIDTH, y: WINDOW_HEIGHT as i32 / VIRTUAL_HEIGHT };

fn main() {
    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();
    window.set_target_fps(60);

    let mut frame_buffer = Grid::<u32>::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32, 0x000000);
    let mut virtual_frame = Grid::<Colour>::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT, Colour::BLACK);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame_buffer.fill(0x000000);
        virtual_to_buffer(&mut frame_buffer, &virtual_frame);
        window.update_with_buffer(frame_buffer.elements(), WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}

fn virtual_to_buffer(frame_buffer: &mut Grid<u32>, virtual_frame: &Grid<Colour>){
    for point in virtual_frame.rect() {
        let colour = match virtual_frame.tile(point) {
            Some(colour) => colour,
            None => Colour::BLACK,
        };
        frame_buffer.set_rect(Rect::from_position_size(point * SCALE, SCALE), colour.to_u32())
    }
}