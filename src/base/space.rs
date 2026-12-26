use rand::{RngExt, SeedableRng, distr::Map, rngs::StdRng};
use std::f32::consts::PI;

// A neuron is placed in a 3D space, so we need a struct to represent its position
#[derive(Copy, Clone)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
    pub fn new(x: f32, y: f32) -> Position {
        Position { x: x, y: y }
    }

    pub fn distance_to_position(&self, position: &Position) -> f32 {
        ((position.x - self.x).powi(2) + (position.y - self.y).powi(2)).sqrt()
    }
}

#[test]
fn test_distance_to_position() {
    let a = Position { x: 0.0, y: 0.0 };
    let b = &Position { x: 2.0, y: 2.0 };

    assert!(a.distance_to_position(b) == (8.0 as f32).sqrt())
}

// The space is a square area with a center and a lenght (radius)
pub struct Space {
    pub lenght: f32,
    center: Position,
}

impl Space {
    pub fn new(lenght: f32, center: Position) -> Self {
        Space { lenght, center }
    }

    // Maximum distance a neuron can reach
    // TODO: maybe make it configurable
    pub fn max_neuron_reach(&self) -> f32 {
        self.lenght * 0.3
    }

    pub fn center_top(&self) -> Position {
        Position::new(self.center.x, self.center.y + self.lenght / 2.0)
    }

    pub fn center_bottom(&self) -> Position {
        Position::new(self.center.x, self.center.y - self.lenght / 2.0)
    }

    pub fn generate_line_positions(
        &self,
        axys: char,
        from: f32,
        to: f32,
        qtd: u32,
        offset: f32,
    ) -> Vec<Position> {
        let dist = (to - from) / qtd as f32;
        let mut out = Vec::new();
        if axys == 'x' {
            for i in 0..qtd {
                let val = from + i as f32 * dist;
                out.push(Position::new(val, offset));
            }
        } else {
            for i in 0..qtd {
                let val = from + i as f32 * dist;
                out.push(Position::new(offset, val));
            }
        }
        out
    }

    // Calculate whether or not the position is within the space bounds
    // Check if position is inside the square
    pub fn is_within_bounds(&self, position: &Position) -> bool {
        (position.x - self.center.x).abs() <= self.lenght / 2.0
            && (position.y - self.center.y).abs() <= self.lenght / 2.0
    }

    pub fn random_position_within_bounds(
        &self,
        rng: &mut StdRng,
        center: Position,
        range: f32,
    ) -> Position {
        let x_min_bound = if center.x - range < self.center.x - self.lenght / 2.0 {
            self.center.x - self.lenght / 2.0
        } else {
            center.x - range
        };

        let x_max_bound = if center.x + range > self.center.x + self.lenght / 2.0 {
            self.center.x + self.lenght / 2.0
        } else {
            center.x + range
        };

        let y_min_bound = if center.y - range < self.center.y - self.lenght / 2.0 {
            self.center.y - self.lenght / 2.0
        } else {
            center.y - range
        };

        let y_max_bound = if center.y + range > self.center.y + self.lenght / 2.0 {
            self.center.y + self.lenght / 2.0
        } else {
            center.y + range
        };

        Position {
            x: rng.random_range(x_min_bound..x_max_bound),
            y: rng.random_range(y_min_bound..y_max_bound),
        }
    }
}

#[test]
fn test_space() {
    let mut space: Space = Space::new(50.00, Position::new(0.00, 0.00));

    // Check is bounds are respected clearly
    assert!(space.is_within_bounds(&Position::new(30.00, 20.00)));
    assert!(!space.is_within_bounds(&Position::new(50.00, 20.00)));

    // Check if suggested Position is within bounds
    let mut rng: StdRng = StdRng::seed_from_u64(1);
    assert!(space.is_within_bounds(&space.random_position_within_bounds(
        &mut rng,
        Position::new(20.0, 25.0),
        15.0,
    )));
}
