mod utils;
mod objects;
mod light;

use minifb::{Key, Window, WindowOptions, MouseMode};

use utils::{Grid, Colour, Point, Line};
use objects::{Object, Tilemap};
use light::Light;

const FPS: usize = 144;

const WINDOW_WIDTH: usize = 1920;
const WINDOW_HEIGHT: usize = 1080;

const VIRTUAL_WIDTH: i32 = 80;
const VIRTUAL_HEIGHT: i32 = 45;

const PIXEL_SCALE: Point = Point { x: WINDOW_WIDTH as i32 / VIRTUAL_WIDTH, y: WINDOW_HEIGHT as i32 / VIRTUAL_HEIGHT };

const TILEMAP_WIDTH: i32 = 16;
const TILEMAP_HEIGHT: i32 = 9;

const TILE_SIZE: Point = Point { x: VIRTUAL_WIDTH / TILEMAP_WIDTH, y: VIRTUAL_HEIGHT / TILEMAP_HEIGHT };

const AMBIENT_LIGHT: f32 = 0.125;
const MAX_LIGHT: f32 = 1.0;

fn main() {
    let mut window = Window::new(
        "Rasterizer",
        WINDOW_WIDTH,
        WINDOW_HEIGHT,
        WindowOptions::default(),
    ).unwrap();
    window.set_target_fps(FPS);

    let mut frame_buffer = vec![0u32; (VIRTUAL_WIDTH * VIRTUAL_HEIGHT) as usize];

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

        window.update_with_buffer(&frame_buffer, VIRTUAL_WIDTH as usize, VIRTUAL_HEIGHT as usize).unwrap();
    }
}

fn rasterize(virtual_frame: &mut Grid<Colour>, objects: &Vec<&dyn Object>) {
    for object in objects {
        object.draw(virtual_frame);
    }
}

fn lighting(virtual_frame: &mut Grid<Colour>, objects: &Vec<&dyn Object>, lights: &Vec<Light>) {
    let mut occlusion = Grid::<bool>::new(virtual_frame.width(), virtual_frame.height(), false);
    for object in objects {
        object.draw_occlusion(&mut occlusion);
    }

    let mut light_grid = Grid::<f32>::new(virtual_frame.width(), virtual_frame.height(), 0.0);

    for point in virtual_frame.rect() {
        for light in lights {
            let line = Line { start: light.position, end: point };

            let len = line.len();
            let intensity = if len == 0.0 { 1.0} else { 1.0 / len };

            if is_line_clear(&occlusion, line) {
                light_grid.set_tile(point, intensity);
            }
        }
    }

    for point in virtual_frame.rect() {
        let colour = virtual_frame.tile(point);
        let colour = if colour.is_none() { Colour::BLACK }
        else { colour.unwrap() };

        let light_level = light_grid.tile(point);        
        let mut light_level = if light_level.is_none() { 0.0 }
        else { light_level.unwrap() };

        light_level = AMBIENT_LIGHT * (1.0 - light_level) + MAX_LIGHT * light_level;

        virtual_frame.set_tile(point, colour.lerp(Colour::BLACK, light_level));
    }
    
}

fn is_line_clear(occlusion: &Grid<bool>, line: Line) -> bool {
    for point in line {
        if occlusion.tile(point).unwrap_or(false) {
            return false;
        }
    }
    true
}

fn virtual_to_buffer(frame_buffer: &mut Vec<u32>, virtual_frame: &Grid<Colour>){
    for point in virtual_frame.rect() {
        let colour = match virtual_frame.tile(point) {
            Some(colour) => colour,
            None => Colour::BLACK,
        };
        frame_buffer[(point.y * VIRTUAL_WIDTH + point.x) as usize] = colour.to_u32();
    }
}