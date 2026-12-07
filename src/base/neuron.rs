// A neuron is placed in a 3D space, so we need a struct to represent its position
pub struct Position {
    pub x: f32,
    pub y: f32,
}

impl Position {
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

// There are three types of neurons: input (sensor), hidden (Interneuron) nad output (motor). We can represent them as an enum
pub enum NeuronType {
    Input,  // Does not hold inverse synapses, where it receives only input from the environment
    Hidden, // Holds both inverse and direct synapses, where it receives input from other neurons and sends output to other neurons
    Output, // Does not hold direct synapses, where it receives input from other neurons and sends output to the environment
}

// A public struct that represents a neuron
pub struct Neuron {
    pub threshold: f32,
    pub position: Position,
    pub inner_state: f32,
    pub neuron_type: NeuronType,
    pub number_connections: u32, // Number of connections to other neuronsß
}

impl Neuron {
    pub fn is_reachable(&self, neighbor: &Neuron, distance: f32) -> bool {
        self.position.distance_to_position(&neighbor.position) <= distance
    }
}

// Synapses are the connections between neurons, they have a weight and connect a source neuron to a target neuron
// they can be represented as edges of a graph
pub struct Synapse {
    pub weight: f32,
    pub source: u32,
    pub target: u32,
}
