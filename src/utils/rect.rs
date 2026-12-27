use crate::utils::point::Point;

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub fn contains(&self, point: &Point) -> bool {
        point.x >= self.x && point.x < self.x + self.w &&
        point.y >= self.y && point.y < self.y + self.h
    }
    pub fn set_position(&mut self, point: Point) {
        self.x = point.x;
        self.y = point.y;
    }
    pub fn set_size(&mut self, size: Point) {
        self.w = size.x;
        self.h = size.y;
    }
    pub fn get_position(&self) -> Point {        
        Point {
            x: self.x,
            y: self.y,
        }
    }
    pub fn get_size(&self) -> Point {
        Point {
            x: self.w,
            y: self.h,
        }
    }
}

impl From<(u32, u32, u32, u32)> for Rect {
    fn from((x, y, w, h): (u32, u32, u32, u32)) -> Self {
        Rect { 
            x: x as i32, 
            y: y as i32,
            w: w as i32,
            h: h as i32,
        }
    }
}

impl From<(i32, i32, i32, i32)> for Rect {
    fn from((x, y, w, h): (i32, i32, i32, i32)) -> Self {
        Rect { 
            x, 
            y,
            w,
            h,
        }
    }
}

impl From<(Point, i32, i32)> for Rect {
    fn from((p, w, h): (Point, i32, i32)) -> Self {
        Rect { 
            x: p.x, 
            y: p.y,
            w: w,
            h: h,
        }
    }
}
impl From<(i32, i32)> for Rect {
    fn from ((w, h): (i32, i32)) -> Self {
        Rect {
            x: 0,
            y: 0,
            w,
            h,
        }
    }
}

impl From<Point> for Rect {
    fn from(s: Point) -> Self {
        Rect { 
            x: 0, 
            y: 0,
            w: s.x,
            h: s.y,
        }
    }
}

impl From<(Point, Point)> for Rect {
    fn from((p, s): (Point, Point)) -> Self {
        Rect { 
            x: p.x, 
            y: p.y,
            w: s.x,
            h: s.y,
        }
    }
}

impl IntoIterator for Rect {
    type Item = Point;
    type IntoIter = RectIterator;

    fn into_iter(self) -> Self::IntoIter {
        RectIterator {
            x: self.x,
            y: self.y,
            rect: self,
        }
    }
}

pub struct RectIterator {
    rect: Rect,
    x: i32,
    y: i32,
}

impl Iterator for RectIterator {
    type Item = Point;

    fn next(&mut self) -> Option<Point> {
        let point = Point::from((self.x, self.y));

        self.x += 1;
        if self.x >= self.rect.x + self.rect.w {
            self.x = self.rect.x;
            self.y += 1; 
        }
        if self.rect.contains(&point) {
            Some(point)
        }
        else { None }
    }
}