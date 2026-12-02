#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    x: f32,
    y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Option<Self> {
        (x.is_finite() && y.is_finite()).then_some(Self { x, y })
    }

    pub fn coordinates(self) -> (f32, f32) {
        (self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Region {
    pub id: u32,
    pub name: &'static str,
    pub width: f32,
    pub height: f32,
}

impl Region {
    pub fn contains(self, position: Position) -> bool {
        let (x, y) = position.coordinates();
        x >= 0.0 && y >= 0.0 && x < self.width && y < self.height
    }
}

// The logical region matches the playable map.
pub const INITIAL_REGION: Region = Region {
    id: 1,
    name: "Vale inicial",
    width: super::map::WIDTH,
    height: super::map::HEIGHT,
};
