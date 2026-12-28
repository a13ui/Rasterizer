use crate::frames::frame_buffer::*;
use crate::utils::{colour::*, point::*, rect::*};

pub struct VirtualFrame {
    pub width: i32,
    pub height: i32,
    pub pixels: Vec<Colour>,
}

impl VirtualFrame {
    pub fn new(width: i32, height: i32) -> Self {
        VirtualFrame {
            width,
            height,
            pixels: vec![Colour::black(); (width * height) as usize],
        }
    }
    pub fn clear(&mut self) {
        self.pixels = vec![Colour::black(); (self.width * self.height) as usize];
    }
    pub fn get_pixel(&self, point: &Point) -> Colour {
        if Rect::from((self.width, self.height)).contains(point) {
            self.pixels[(point.y * self.width + point.x) as usize]
        } else {
            Colour::black()
        }
    }
    pub fn push_to_buffer(&self, buffer: &mut FrameBuffer) {
        for point in Rect::from((self.width, self.height)) {
            buffer.draw_px(&point, &self.get_pixel(&point));
        }
    }
    pub fn draw_px(&mut self, point: Point, colour: Colour) {
        if Rect::from((self.width, self.height)).contains(&point) {
            self.pixels[(point.y * self.width + point.x) as usize] = colour;
        }
    }
}
