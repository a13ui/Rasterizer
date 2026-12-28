#[derive(Clone, Copy, PartialEq)]
pub struct Colour {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Colour {
    pub fn to_u32(&self) -> u32 {
        let shift = 2u32.pow(8);
        (self.r as u32 * shift + self.g as u32) * shift + self.b as u32
    }
    pub fn mask(&mut self, other: Self) {
        self.r = self.r.min(other.r);
        self.g = self.g.min(other.g);
        self.b = self.b.min(other.b);
    }
    pub fn interpolate(&self, other: &Self, t: f32) -> Self {
        Colour {
            r: (self.r as f32 * t + other.r as f32 * (1.0 - t)) as u8,
            g: (self.g as f32 * t + other.g as f32 * (1.0 - t)) as u8,
            b: (self.b as f32 * t + other.b as f32 * (1.0 - t)) as u8,
        }
    }
    pub fn black() -> Self {
        Colour { r: 0, g: 0, b: 0 }
    }
    pub fn white() -> Self {
        Colour {
            r: 255,
            g: 255,
            b: 255,
        }
    }
    pub fn red() -> Self {
        Colour { r: 255, g: 0, b: 0 }
    }
    pub fn green() -> Self {
        Colour { r: 0, g: 255, b: 0 }
    }
    pub fn blue() -> Self {
        Colour { r: 0, g: 0, b: 255 }
    }
}

impl From<u32> for Colour {
    fn from(hex: u32) -> Self {
        let mut hex2 = hex;
        let r = (hex2 / 2u32.pow(16)) as u8;
        hex2 -= r as u32 * 2u32.pow(16);
        let g = (hex2 / 2u32.pow(8)) as u8;
        hex2 -= g as u32 * 2u32.pow(8);
        let b = hex2 as u8;
        Colour { r, g, b }
    }
}

impl From<(u8, u8, u8)> for Colour {
    fn from((r, g, b): (u8, u8, u8)) -> Self {
        Colour { r, g, b }
    }
}
