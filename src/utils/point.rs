use std::ops::{Add, Sub};

#[derive(Clone, Copy)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn min(&self, other: Self) -> Self {
        Point {
            x: self.x.min(other.x),
            y: self.y.min(other.y),
        }
    } 
}

impl Add<Self> for Point {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub<Self> for Point {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl From<(u32, u32)> for  Point {
    fn from((x, y): (u32, u32)) -> Self {
        Point { 
            x: x as i32, 
            y: y as i32,
        }
    }
}

impl From<(i32, i32)> for  Point {
    fn from((x, y): (i32, i32)) -> Self {
        Point { 
            x: x, 
            y: y,
        }
    }
}