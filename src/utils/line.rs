use crate::utils::Point;

#[derive(Copy, Clone)]
pub struct Line {
    pub start: Point,
    pub end: Point,
}

impl Line {
    pub fn len(&self) -> f32 {
        self.len_sq().sqrt()
    }
    pub fn len_sq(&self) -> f32 {
        let dx = self.start.x - self.end.x;
        let dy = self.start.y - self.end.y;
        (dx * dx + dy * dy) as f32
    }
}

impl IntoIterator for Line {
    type Item = Point;
    type IntoIter = LineIter;

    fn into_iter(self) -> Self::IntoIter {
        let dx = self.end.x as i64 - self.start.x as i64;
        let dy = self.end.y as i64 - self.start.y as i64;

        LineIter {
            current: self.start,
            end: self.end,

            step_x: dx.signum() as i32,
            step_y: dy.signum() as i32,

            dx: dx.abs(),
            dy: dy.abs(),

            pending: [None, None],

            error: dy.abs() - dx.abs(),
            finished: false,
        }
    }
}

pub struct LineIter {
    current: Point,
    end: Point,

    step_x: i32,
    step_y: i32,

    dx: i64,
    dy: i64,

    pending: [Option<Point>; 2],

    error: i64,
    finished: bool,
}

impl Iterator for LineIter {
    type Item = Point;

    fn next(&mut self) -> Option<Point> {
        // Return any pending corner tiles first.
        for pending in &mut self.pending {
            if let Some(point) = pending.take() {
                return Some(point);
            }
        }

        if self.finished {
            return None;
        }

        let point = self.current;

        if point.x == self.end.x && point.y == self.end.y {
            self.finished = true;
            return Some(point);
        }

        if self.error < 0 {
            self.current.x += self.step_x;
            self.error += 2 * self.dy;
        } else if self.error > 0 {
            self.current.y += self.step_y;
            self.error -= 2 * self.dx;
        } else {
            // Include both tiles touching the corner.
            self.pending = [
                Some(Point {
                    x: point.x + self.step_x,
                    y: point.y,
                }),
                Some(Point {
                    x: point.x,
                    y: point.y + self.step_y,
                }),
            ];

            self.current.x += self.step_x;
            self.current.y += self.step_y;
            self.error += 2 * (self.dy - self.dx);
        }

        Some(point)
    }
}