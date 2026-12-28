use crate::utils::{colour::*, point::*};
use image::{self, GenericImageView};
pub struct Bmp {
    img: image::DynamicImage,
}

impl Bmp {
    pub fn from(path: &str) -> Self {
        Bmp {
            img: image::open(path).unwrap(),
        }
    }
    pub fn get_px(&self, point: Point) -> Colour {
        let rgba = self.img.get_pixel(point.x as u32, point.y as u32);
        Colour {
            r: rgba[0],
            g: rgba[1],
            b: rgba[2],
        }
    }
    pub fn get_size(&self) -> Point {
        Point::from(self.img.dimensions())
    }
}
