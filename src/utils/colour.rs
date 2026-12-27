#[derive(Clone, Copy)]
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
    pub fn black() -> Self {
        Colour {r: 0, g: 0, b: 0}
    }
    pub fn white() -> Self {
        Colour {r: 255, g: 255, b: 255}
    }
    pub fn red() -> Self {
        Colour {r: 255, g: 0, b: 0}
    }
    pub fn green() -> Self {
        Colour {r: 0, g: 255, b: 0}
    }
    pub fn blue() -> Self {
        Colour {r: 0, g: 0, b: 255}
    }
}
