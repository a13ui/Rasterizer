#[derive(Clone, Copy, PartialEq)]
pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Colour {
    pub fn to_u32(&self) -> u32 {
        u32::from_be_bytes([0, self.r, self.g, self.b])
    }
    pub fn min(&mut self, other: Self) {
        self.r = self.r.min(other.r);
        self.g = self.g.min(other.g);
        self.b = self.b.min(other.b);
    }
    pub fn lerp(&self, other: &Self, t: f32) -> Self {
        Colour {
            r: (f32::from(self.r) * t + f32::from(other.r) * (1.0 - t)).round() as u8,
            g: (f32::from(self.g) * t + f32::from(other.g) * (1.0 - t)).round() as u8,
            b: (f32::from(self.b) * t + f32::from(other.b) * (1.0 - t)).round() as u8,
        }
    }
    pub const BLACK: Self = Colour { r: 0, g: 0, b: 0 };
    pub const WHITE: Self = Colour { r: 255, g: 255, b: 255 };
    pub const RED: Self = Colour { r: 255, g: 0, b: 0 };
    pub const GREEN: Self = Colour { r: 0, g: 255, b: 0 };
    pub const BLUE: Self = Colour { r: 0, g: 0, b: 255 };
}

impl From<u32> for Colour {
    fn from(hex: u32) -> Self {
        let [_, r, g, b] = hex.to_be_bytes();
        Self { r, g, b }
    }
}

impl From<(u8, u8, u8)> for Colour {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Colour { r, g, b }
    }
}