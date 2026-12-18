use rand::{RngExt, SeedableRng, rngs::StdRng};
use std::f32::consts::PI;
// A neuron is placed in a 3D space, so we need a struct to represent its position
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

pub struct Space {
    radius: f32,
    center: Position,
    cells: Vec<Position>,
}

impl Space {
    pub fn new(radius: f32, center: Position) -> Self {
        Space {
            radius,
            center,
            cells: Vec::new(),
        }
    }

    pub fn add_cell(&mut self, position: Position) -> usize {
        self.cells.push(position);
        self.cells.len() - 1
    }

    pub fn is_within_bounds(&self, position: &Position) -> bool {
        self.center.distance_to_position(position) <= self.radius
    }

    pub fn increase_radius(&mut self, increment: f32) {
        self.radius += increment;
    }

    // Add cells on space edge, meaning that they are placed based on given angle
    // Anglê 0 starts at the top of the centered space, where y = self.center.y + self.radius / 2
    // and x = self.center.x, 180 will be at the bottom y = self.center.
    pub fn generate_position_on_edge_space(&mut self, grad: f32) -> Position {
        let angle: f32 = PI / 4.0;
        let x = self.center.x + self.radius * angle.cos();
        let y = self.center.y + self.radius * angle.sin();
        Position::new(x, y)
    }

    pub fn random_position_within_bounds(
        &self,
        rng: &mut StdRng,
        center: Position,
        range: f32,
    ) -> Position {
        let x_min_bound = if center.x - range < self.center.x - self.radius {
            self.center.x - self.radius
        } else {
            center.x - range
        };

        let x_max_bound = if center.x + range > self.center.x + self.radius {
            self.center.x + self.radius
        } else {
            center.x + range
        };

        let y_min_bound = if center.y - range < self.center.y - self.radius {
            self.center.y - self.radius
        } else {
            center.y - range
        };

        let y_max_bound = if center.y + range > self.center.y + self.radius {
            self.center.y + self.radius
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

    println!("{}", space.generate_position_on_edge_space(0.0).x);

    assert!(
        space.add_cell(space.random_position_within_bounds(
            &mut rng,
            Position::new(20.0, 25.0),
            15.0,
        )) == 0 as usize
    );

    assert!(space.generate_position_on_edge_space(0.0).x >= 0.0)
}
