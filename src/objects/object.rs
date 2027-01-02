use crate::utils::{Colour, Grid};
pub trait Object {
    fn draw(&self, frame: &mut Grid<Colour>);
    fn draw_occlusion(&self, occlusion: &mut Grid<bool>);
}