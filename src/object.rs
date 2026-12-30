use crate::utils::{Colour, Grid};
pub trait Object {
    fn draw(&self, frame: &mut Grid<Colour>);
}

pub struct Square {

}

pub struct Two {

}

impl Object for Square {
    fn draw(&self, frame: &mut Grid<Colour>) {
        frame.fill(Colour::WHITE);
    }
}
impl Object for Two {
    fn draw(&self, frame: &mut Grid<Colour>) {
        frame.fill(Colour::RED);
    }
}