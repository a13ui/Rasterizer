use image::{GenericImageView, ImageReader};

use crate::utils::{Point, Rect, Colour, Grid};
use crate::Object;
pub struct Tilemap {
    tiles: Grid<Tile>,    
    tile_size: Point
}

impl Tilemap {
    pub fn from_file(path: &str, width: i32, height: i32, tile_size: Point) -> Self {
        let mut tiles = Grid::<Tile>::new(width, height, Tile::Unknown);
        let img = ImageReader::open(path).unwrap().decode().unwrap();
        let size = img.dimensions();
        for x in 0..size.0 {
            for y in 0..size.1 {
                let rgba = img.get_pixel(x, y);
                let colour = Colour::from((rgba[0], rgba[1], rgba[2]));
                tiles.set_tile(Point::from((x, y)), Tile::from_colour(colour));
            }
        }
        Tilemap { tiles, tile_size }
    }

    fn tile(&self, point: Point) -> Tile {
        let tile = self.tiles.tile(point);
        if tile.is_some() {
            tile.unwrap()
        }
        else {
            Tile::Unknown
        }
    }
    fn tile_rect(&self, point: Point) -> Rect {
        Rect::from_position_size(point * self.tile_size, self.tile_size)
    }
}

impl Object for Tilemap {
    fn draw(&self, frame: &mut Grid<Colour>) {
        for point in self.tiles.rect() {
            frame.set_rect(Rect::from_position_size(point * self.tile_size, self.tile_size), self.tile(point).to_colour())
        }
    }

    fn draw_occlusion(&self, occlusion: &mut Grid<bool>) {
        for point in self.tiles.rect() {
            if self.tile(point) == Tile::Full {
                occlusion.set_rect(Rect::from_position_size(point * self.tile_size, self.tile_size), true)
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tile {
    Full,
    Empty,
    Unknown,
}

impl Tile {
    pub fn to_colour(&self) -> Colour {
        match self {
            Tile::Full => Colour::BLACK,
            Tile::Empty => Colour::WHITE.lerp(Colour::BLACK, 0.5),
            Tile::Unknown => Colour::RED,
        }
    }
    pub fn from_colour(colour: Colour) -> Self {
        match colour {
            _ if colour == Colour::BLACK => Tile::Full,
            _ if colour == Colour::WHITE => Tile::Empty,
            _ => Tile::Unknown,
        }
    }
}