mod utils;
mod bitmap;
mod frame;

use std::usize;
use minifb::{Key, Window, WindowOptions};
use rand::RngExt;
use utils::{point::*, rect::*, colour::*};
use bitmap::*;
use frame::*;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 160;
const VIRTUAL_HEIGHT: i32 = 90;

const PX_SIZE: usize = WINDOW_WIDTH / VIRTUAL_WIDTH as usize;

fn main() {
    let mut frame = Frame::new(WINDOW_WIDTH, WINDOW_HEIGHT, VIRTUAL_WIDTH, VIRTUAL_HEIGHT);

    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();

    let stars = generate_stars();

    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame.buffer.fill(0x000000);
        draw_sky(&mut frame);
        draw_stars(&mut frame, &stars);
        window.update_with_buffer(&frame.buffer, WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}

fn draw_sky(frame: &mut Frame) {
    let bg = Rect::from((VIRTUAL_WIDTH, VIRTUAL_HEIGHT));
    let top = Colour::from(0x03141e);
    let bottom = Colour::from(0x29515b);

    for px in bg {
        frame.draw_px(&px, &top.interpolate(&bottom, px.y as f32 / VIRTUAL_HEIGHT as f32));
    }
}
fn generate_stars() -> Stars {
    let mut rng = rand::rng();
    let mut stars = Vec::new();
    for _ in 0..200 {
        stars.push(Point::from((rng.random_range(0..VIRTUAL_WIDTH),rng.random_range(0..VIRTUAL_HEIGHT))));
    }
    Stars { stars }
}
fn draw_stars(frame: &mut Frame, stars: &Stars) {
    for star in &stars.stars {
        frame.draw_px(star, &Colour::from(0xa9bbf7));
    }
}
struct Stars {
    stars: Vec<Point>,
}