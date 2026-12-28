use crate::utils::{colour::*, point::*};
use image::GenericImageView;
pub struct Tilemap {
    pub tiles: Vec<Vec<i8>>,
}
impl Tilemap {
    pub fn from(path: &str) -> Self {
        let img = image::open(path).unwrap();
        let size = Point::from(img.dimensions());
        let mut tiles = Vec::new();
        for x in 0..size.x as usize {
            tiles.push(Vec::new());
            for y in 0..size.y as usize {
                let rgba = img.get_pixel(x as u32, y as u32);
                let colour = Colour::from((rgba[0], rgba[1], rgba[2]));
                tiles[x].push(match colour {
                    c if c == Colour::black() => 1,
                    c if c == Colour::white() => 0,
                    _ => -1,
                });
            }
        }
        Tilemap { tiles }
    }
}
