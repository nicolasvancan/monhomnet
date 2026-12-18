use super::space::Position;

// There are three types of neurons: input (sensor), hidden (Interneuron) nad output (motor). We can represent them as an enum
pub enum NeuronType {
    Input,  // Does not hold inverse synapses, where it receives only input from the environment
    Hidden, // Holds both inverse and direct synapses, where it receives input from other neurons and sends output to other neurons
    Output, // Does not hold direct synapses, where it receives input from other neurons and sends output to the environment
}

// A public struct that repre/sents a neuron
pub struct Neuron {
    pub threshold: f32,
    pub position: Position,
    pub bias: f32,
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
