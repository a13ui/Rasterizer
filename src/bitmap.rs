use image::{self, GenericImageView};
use crate::utils::{point::*, rect::*, colour::*};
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
        Colour { r: rgba[0], g: rgba[1], b: rgba[2] }
    }
    pub fn get_size(&self) -> Point {
        Point::from(self.img.dimensions())
    }
    pub fn get_width(&self) -> i32 {
        self.img.dimensions().0 as i32
    }
    pub fn get_height(&self) -> i32 {
        self.img.dimensions().1 as i32
    }
}