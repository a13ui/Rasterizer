mod utils;
mod objects;
mod light;

use minifb::{Key, Window, WindowOptions, MouseMode};
use utils::{Grid, Colour, Point, Rect, Line};

use objects::{Object, Tilemap};
use light::Light;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 80;
const VIRTUAL_HEIGHT: i32 = 45;

const PIXEL_SCALE: Point = Point { x: WINDOW_WIDTH as i32 / VIRTUAL_WIDTH, y: WINDOW_HEIGHT as i32 / VIRTUAL_HEIGHT };

const TILEMAP_WIDTH: i32 = 16;
const TILEMAP_HEIGHT: i32 = 9;

const TILE_SIZE: Point = Point { x: VIRTUAL_WIDTH / TILEMAP_WIDTH, y: VIRTUAL_HEIGHT / TILEMAP_HEIGHT };

const AMBIENT_LIGHT: f32 = 0.125;


fn main() {
    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();
    window.set_target_fps(24);

    let mut frame_buffer = Grid::<u32>::new(WINDOW_WIDTH as i32, WINDOW_HEIGHT as i32, 0x000000);
    let mut virtual_frame = Grid::<Colour>::new(VIRTUAL_WIDTH, VIRTUAL_HEIGHT, Colour::BLACK);

    let tilemap = Tilemap::from_file("assets/tilemap.png", TILEMAP_WIDTH, TILEMAP_HEIGHT, TILE_SIZE);

    let objects: Vec<&dyn Object> = vec![&tilemap];
    let mut lights=  vec![Light { position: Point {x: 15, y: 15} }];

    while window.is_open() && !window.is_key_down(Key::Escape) {
        virtual_frame.fill(Colour::BLACK);
        if let Some((x, y)) = window.get_mouse_pos(MouseMode::Pass) {
            lights[0].position = Point {
                x: x as i32 / PIXEL_SCALE.x,
                y: y as i32 / PIXEL_SCALE.y,
            };
        }
        rasterize(&mut virtual_frame, &objects);

        lighting(&mut virtual_frame, &objects, &lights);

        virtual_to_buffer(&mut frame_buffer, &virtual_frame);

        window.update_with_buffer(frame_buffer.elements(), WINDOW_WIDTH, WINDOW_HEIGHT).unwrap();
    }
}

fn rasterize(virtual_frame: &mut Grid<Colour>, objects: &Vec<&dyn Object>) {
    for object in objects {
        object.draw(virtual_frame);
    }
}

fn lighting(virtual_frame: &mut Grid<Colour>, objects: &Vec<&dyn Object>, lights: &Vec<Light>) {
    let mut light_grid = Grid::<f32>::new(virtual_frame.width(), virtual_frame.height(), AMBIENT_LIGHT);
    for point in virtual_frame.rect() {
        for light in lights {
            if is_line_clear(objects, Line { start: light.position, end: point }) {
                light_grid.set_tile(point, 1.0);
            }
        }
    }

    for point in virtual_frame.rect() {
        let colour = virtual_frame.tile(point);
        let colour = if colour.is_none() { Colour::BLACK }
        else { colour.unwrap() };

        let light_level = light_grid.tile(point);        
        let light_level = if light_level.is_none() { AMBIENT_LIGHT }
        else { light_level.unwrap() };

        virtual_frame.set_tile(point, colour.lerp(Colour::BLACK, light_level));
    }
    
}

fn is_line_clear(objects: &Vec<&dyn Object>, line : Line) -> bool {
    for point in line {
        for object in objects {
            if object.obstructs_pixel(point) {
                return false;
            }
        }
    }
    true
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