use crate::utils::{point::*, rect::*, colour::*};
use crate::bitmap::*;
pub struct Frame {
    pub buffer: Vec<u32>,
    pub window_width: usize,
    pub window_height: usize,
    pub virtual_width: i32,
    pub virtual_height: i32,
    pub px_size: usize,
}
impl Frame {
    pub fn new(window_width: usize, window_height: usize, virtual_width: usize, virtual_height: usize) -> Self {
        Frame {
            buffer: vec![0u32; window_width * window_height],
            window_width,
            window_height,
            virtual_width: virtual_width as i32,
            virtual_height: virtual_height as i32,
            px_size: window_width / virtual_width,
        }
    }
    pub fn draw_bmp(&mut self, bmp: &Bmp, top_left: Point, src: Option<Rect>) {
        let src = if src.is_some() { src.unwrap()
        } else {
            Rect::from(bmp.get_size())
        };
        let size = src.get_size();
        for point in Rect::from(size) {
            let colour = bmp.get_px(src.get_position() + point);
            self.draw_px(top_left + point, &colour);
        }
    }
    pub fn draw_rect(&mut self, rect: Rect, colour: &Colour) {
        for point in rect {
            self.draw_px(point, &colour);
        }
    }
    pub fn draw_px(&mut self, pixel: Point, colour: &Colour) {
        if pixel.y >= 0 && pixel.y < self.virtual_height && pixel.x >= 0 && pixel.x < self.virtual_width {
            let top = pixel.y as usize * self.px_size;
            let left = pixel.x as usize * self.px_size;

            for x_offset in 0..self.px_size {
                for y_offset in 0..self.px_size {
                    self.buffer[(top + y_offset) * self.window_width + (left + x_offset)] = colour.to_u32();
                }
            }
        }
    }

}