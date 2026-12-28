
use crate::utils::{Point, Rect};

struct Grid<T> where T: Copy {
    rect: Rect,
    elements: Vec<T>,
}

impl<T> Grid<T> where T: Copy {
    pub fn new(width: i32, height: i32, starting_value: T) -> Self {
        Grid {
            rect: Rect::from((0, 0, width, height)),
            elements: vec![starting_value; (width * height) as usize]
        }   
    } 

    pub fn width(&self) -> i32 { self.rect.w } 

    pub fn height(&self) -> i32 { self.rect.h } 

    pub fn tile(&self, point: Point) -> Option<T> {
        if self.rect.contains(point) {
            Some(self.elements[self.index(point)])
        }
        else { None }
    }

    pub fn set_tile(&mut self, point: Point, value: T) {
        if self.rect.contains(point) {
            let index = self.index(point);
            self.elements[index] = value;
        }
    }

    pub fn set_rect(&mut self, rect: Rect, value: T) {
        for point in rect {
            self.set_tile(point, value);
        }
    }


    fn index(&self, point: Point) -> usize {
        (point.y * self.rect.h + point.x) as usize
    }
}