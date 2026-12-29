mod utils;
mod tilemap;

use minifb::{Key, Window, WindowOptions};
use utils::{Grid, Colour, Point};

use utils::Rect;
use tilemap::Tilemap;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 160;
const VIRTUAL_HEIGHT: i32 = 90;

const PIXEL_SCALE: Point = Point { x: WINDOW_WIDTH as i32 / VIRTUAL_WIDTH, y: WINDOW_HEIGHT as i32 / VIRTUAL_HEIGHT };

const TILEMAP_WIDTH: i32 = 16;
const TILEMAP_HEIGHT: i32 = 9;

const TILE_SIZE: Point = Point { x: VIRTUAL_WIDTH / TILEMAP_WIDTH, y: VIRTUAL_HEIGHT / TILEMAP_HEIGHT };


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
    let tilemap = Tilemap::from_file("assets/tilemap.png", TILEMAP_WIDTH, TILEMAP_HEIGHT);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        frame_buffer.fill(0x000000);
        tilemap_to_virtual(&mut virtual_frame, &tilemap);
        virtual_to_buffer(&mut frame_buffer, &virtual_frame);
        window.update_with_buffer(frame_buffer.elements(), WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}
fn tilemap_to_virtual(virtual_frame: &mut Grid<Colour>, tilemap: &Tilemap) {
    for point in tilemap.rect() {
        virtual_frame.set_rect(Rect::from_position_size(point * TILE_SIZE, TILE_SIZE), tilemap.tile(point).to_colour());
    }
}
fn virtual_to_buffer(frame_buffer: &mut Grid<u32>, virtual_frame: &Grid<Colour>){
    for point in virtual_frame.rect() {
        let colour = match virtual_frame.tile(point) {
            Some(colour) => colour,
            None => Colour::BLACK,
        };
        frame_buffer.set_rect(Rect::from_position_size(point * PIXEL_SCALE, PIXEL_SCALE), colour.to_u32())
    }
}