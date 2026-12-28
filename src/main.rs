mod bitmap;
mod frames;
mod tilemap;
mod utils;

use bitmap::*;
use frames::{frame_buffer::*, virtual_frame::*};
use minifb::{Key, Window, WindowOptions};
use rand::RngExt;
use std::usize;
use utils::{colour::*, point::*, rect::*};

use tilemap::*;

use crate::{frames::virtual_frame, utils::point};

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 160;
const VIRTUAL_HEIGHT: i32 = 90;

const PX_SIZE: usize = WINDOW_WIDTH / VIRTUAL_WIDTH as usize;

fn main() {
    let mut frame = FrameBuffer::new(WINDOW_WIDTH, WINDOW_HEIGHT, VIRTUAL_WIDTH, VIRTUAL_HEIGHT);

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    )
    .unwrap();

    let tilemap = Tilemap::from("assets/tilemap.png");
    window.set_target_fps(60);
    let mut virtual_frame = VirtualFrame::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT);
    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame.buffer.fill(0x000000);
        draw_tilemap(&mut virtual_frame, &tilemap);
        virtual_frame.push_to_buffer(&mut frame);
        window
            .update_with_buffer(&frame.buffer, WINDOW_WIDTH, WINDOW_HEIGHT)
            .unwrap();
    }
}

fn draw_tilemap(frame: &mut VirtualFrame, tilemap: &Tilemap) {
    for x in 0..tilemap.tiles.len() {
        for y in 0..tilemap.tiles[0].len() {
            let point = Point::from(((x * 10) as i32, (y * 10) as i32));
            let colour = match tilemap.tiles[x][y] {
                1 => Colour::black(),
                0 => Colour::white().interpolate(&Colour::black(), 0.5),
                _ => Colour::black(),
            };
            for offset in Rect::from((10, 10)) {
                frame.draw_px(point + offset, colour);
            }
        }
    }
}
