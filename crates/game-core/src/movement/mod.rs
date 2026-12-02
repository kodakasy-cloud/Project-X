//! Fixed-step movement and collision rules for the initial map.
use crate::{
    entities::{Facing, Transform},
    simulation::{Position, TICKS_PER_SECOND},
};

use crate::world::map::SOLIDS;
pub use crate::world::map::{HEIGHT, RADIUS, WIDTH};
pub const SPEED: f32 = 160.0;

pub fn walkable(x: f32, y: f32) -> bool {
    x.is_finite()
        && y.is_finite()
        && (RADIUS..=WIDTH - RADIUS).contains(&x)
        && (RADIUS..=HEIGHT - RADIUS).contains(&y)
        && !SOLIDS.iter().any(|&(l, t, r, b)| {
            x + RADIUS > l && x - RADIUS < r && y + RADIUS > t && y - RADIUS < b
        })
}

pub fn advance(mut transform: Transform, dx: f32, dy: f32) -> Transform {
    if !dx.is_finite() || !dy.is_finite() {
        return transform;
    }
    let (dx, dy) = (dx.clamp(-1., 1.), dy.clamp(-1., 1.));
    let length = dx.hypot(dy);
    if length == 0. {
        return transform;
    }
    let step = SPEED / TICKS_PER_SECOND as f32 / length.max(1.);
    let (mut x, mut y) = transform.position.coordinates();
    if walkable(x + dx * step, y) {
        x += dx * step;
    }
    if walkable(x, y + dy * step) {
        y += dy * step;
    }
    transform.position = Position::new(x, y).expect("finite validated position");
    transform.facing = if dx.abs() > dy.abs() {
        if dx > 0. { Facing::East } else { Facing::West }
    } else if dy > 0. {
        Facing::South
    } else {
        Facing::North
    };
    transform
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(x: f32, y: f32) -> Transform {
        Transform {
            region_id: 1,
            position: Position::new(x, y).unwrap(),
            facing: Facing::South,
        }
    }
    #[test]
    fn diagonal_is_normalized() {
        let (x, y) = advance(at(200., 400.), 1., 1.).position.coordinates();
        assert!(((x - 200.).hypot(y - 400.) - 8.).abs() < 0.001);
    }
    #[test]
    fn river_and_bridge() {
        assert!(!walkable(1050., 300.));
        assert!(walkable(1050., 450.));
    }
    #[test]
    fn blocks_wall_and_boundary() {
        assert_eq!(
            advance(at(990., 300.), 1., 0.).position.coordinates(),
            (990., 300.)
        );
        assert_eq!(
            advance(at(10., 400.), -1., 0.).position.coordinates(),
            (10., 400.)
        );
    }
    #[test]
    fn invalid_input_is_ignored() {
        let p = at(200., 400.);
        assert_eq!(advance(p, f32::NAN, 1.), p);
    }
}
