use crate::utils::Point;

#[derive(Copy, Clone)]
pub struct Line {
    pub start: Point,
    pub end: Point,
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

    error: i64,
    finished: bool,
}

impl Iterator for LineIter {
    type Item = Point;

    fn next(&mut self) -> Option<Point> {
        if self.finished {
            return None;
        }

        let point = self.current;

        if point.x == self.end.x && point.y == self.end.y {
            self.finished = true;
            return Some(point);
        }

        if self.error < 0 {
            // Cross a vertical boundary.
            self.current.x += self.step_x;
            self.error += 2 * self.dy;
        } else if self.error > 0 {
            // Cross a horizontal boundary.
            self.current.y += self.step_y;
            self.error -= 2 * self.dx;
        } else {
            // Cross a corner: move diagonally.
            self.current.x += self.step_x;
            self.current.y += self.step_y;
            self.error += 2 * (self.dy - self.dx);
        }

        Some(point)
    }
}