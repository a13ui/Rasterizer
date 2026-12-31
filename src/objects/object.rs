use crate::utils::{Colour, Grid, Point};
pub trait Object {
    fn draw(&self, frame: &mut Grid<Colour>);
    fn obstructs_pixel(&self, a: Point) -> bool;
}