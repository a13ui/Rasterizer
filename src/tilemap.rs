use image::{GenericImageView, ImageReader};

use crate::utils::{Point, Rect, Colour, Grid};

pub struct Tilemap {
    tiles: Grid<Tile>,    
}

impl Tilemap {
    pub fn from_file(path: &str, width: i32, height: i32) -> Self {
        let mut tiles = Grid::<Tile>::new(width, height, Tile::Unknown);
        let img = ImageReader::open(path).unwrap().decode().unwrap();
        let size = img.dimensions();
        for x in 0..size.0 {
            for y in 0..size.1 {
                let rgba = img.get_pixel(x, y);
                let colour = Colour::from((rgba[0], rgba[1], rgba[2]));
                tiles.set_tile(Point::from((x, y)), match colour {
                    _ if colour == Colour::BLACK => Tile::Full,
                    _ if colour == Colour::WHITE => Tile::Empty,
                    _ => Tile::Unknown,
                });
            }
        }
        Tilemap { tiles }
    }

    pub fn tile(&self, point: Point) -> Tile {
        let tile = self.tiles.tile(point);
        if tile.is_some() {
            tile.unwrap()
        }
        else {
            Tile::Unknown
        }
    }

    pub fn rect(&self) -> Rect { self.tiles.rect() }
}
#[derive(Clone, Copy)]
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
}