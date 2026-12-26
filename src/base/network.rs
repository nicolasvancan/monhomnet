use std::{
    collections::{HashMap, HashSet},
    hash::Hash,
    ops::Index,
};

// Constants for the neural network
// Regarding connections
use super::neuron::{Neuron, NeuronType, Synapse};
use super::space::{Position, Space};
use rand::{RngExt, SeedableRng, rngs::StdRng};

const MAX_DISTANCE: f32 = 100.0; // Maximum distance for synapse connection
const MAX_CONNECTIONS: usize = 100; // Maximum number of connections per neuron
const MIN_CONNECTION_WEIGHT: f32 = 0.1; // Minimum weight for synapse creation
const MAX_CONNECTION_WEIGHT: f32 = 1.0; // Maximum weight for synapse creation

pub enum NetworkMode {
    Training,
    Inference,
}

pub struct NeuralNetwork {
    neurons: Vec<Neuron>,
    synapses: Vec<Synapse>,
    input_neurons: HashSet<u32>,
    output_neurons: HashSet<u32>,
    connections: HashMap<u32, Vec<u32>>, // A map that holds the connections between neurons, where the key is the source neuron and the value is a vector of target neurons
    mode: NetworkMode,
    space: Space,
}

impl NeuralNetwork {
    pub fn new() -> Self {
        NeuralNetwork {
            neurons: Vec::new(),
            synapses: Vec::new(),
            input_neurons: HashSet::new(),
            output_neurons: HashSet::new(),
            connections: HashMap::new(),
            mode: NetworkMode::Training,
            space: Space::new(MAX_DISTANCE, Position::new(0.0, 0.0)),
        }
    }

    pub fn set_mode(&mut self, mode: NetworkMode) {
        self.mode = mode;
    }

    pub fn add_neuron(&mut self, neuron: Neuron) -> u32 {
        let id = self.neurons.len() as u32;
        self.neurons.push(neuron);
        id
    }

    pub fn add_synapse(&mut self, synapse: Synapse) {
        self.synapses.push(synapse);
    }

    fn connect_neurons(&mut self, source_id: u32, target_id: u32) {
        if let Some(targets) = self.connections.get_mut(&source_id) {
            targets.push(target_id);
        } else {
            self.connections.insert(source_id, vec![target_id]);
        }
    }

    fn find_reachable_neurons(&self, source_id: u32) -> Vec<u32> {
        let mut reachable = Vec::new();

        if source_id as usize >= self.neurons.len() {
            panic!("Index out of range for neuron")
        }

        let neuron = &self.neurons[source_id as usize];

        for i in 0..self.neurons.len() {
            // Output neurons just do not try to find edges, they are just connectable
            if matches!(neuron.neuron_type, NeuronType::Output) {
                continue;
            }

            let nex_type = &self.neurons[i].neuron_type;

            // Input neurons don't connect to other inputs neuron
            if matches!(neuron.neuron_type, NeuronType::Input)
                && matches!(nex_type, NeuronType::Input)
            {
                continue;
            }

            if neuron.is_reachable(&self.neurons[i], self.space.max_neuron_reach()) {
                if reachable.len() >= MAX_CONNECTIONS {
                    break;
                }
                reachable.push(i as u32);
            }
        }

        reachable
    }

    fn create_synapses(&mut self, synapse_percentage: f32, seed: u64) {
        if synapse_percentage <= 0.0 || synapse_percentage > 1.0 {
            panic!("Synapse percentage must be between 0 and 1");
        }

        let mut rng: StdRng = SeedableRng::seed_from_u64(seed);
        for i in 0..self.neurons.len() {
            let reachable_neurons = self.find_reachable_neurons(i as u32);
            for target_id in reachable_neurons {
                let i_number_connections = self.neurons[i].number_connections;
                let target_number_connections = self.neurons[target_id as usize].number_connections;

                if i_number_connections >= (MAX_CONNECTIONS as f32 * synapse_percentage) as u32
                    || target_number_connections
                        >= (MAX_CONNECTIONS as f32 * synapse_percentage) as u32
                {
                    continue;
                }

                let weight = rng.random_range(MIN_CONNECTION_WEIGHT..MAX_CONNECTION_WEIGHT);
                let synapse = Synapse {
                    weight,
                    source: i as u32,
                    target: target_id,
                };
                self.add_synapse(synapse);
                self.connect_neurons(i as u32, target_id);
                self.neurons[i].number_connections += 1;
                self.neurons[target_id as usize].number_connections += 1;
            }
        }
    }

    // Forward:
    // Computes output from input neurons
    pub fn forward(&self, input: Vec<f32>) -> Vec<f32> {
        if self.neurons.is_empty() {
            return vec![];
        }

        return input.clone();
    }

    // Builds a self-contained HTML page that draws the network in 3D
    pub fn to_html(&self) -> String {
        // [x, y, type] per neuron, type: 0 input, 1 hidden, 2 output
        let mut neurons = String::new();
        for n in &self.neurons {
            let t = match n.neuron_type {
                NeuronType::Input => 0,
                NeuronType::Hidden => 1,
                NeuronType::Output => 2,
            };
            let p = &n.position;
            neurons.push_str(&format!("[{},{},{}],", p.x, p.y, t));
        }

        // [source, target, weight] per synapse
        let mut edges = String::new();
        for s in &self.synapses {
            edges.push_str(&format!("[{},{},{}],", s.source, s.target, s.weight));
        }

        HTML_TEMPLATE
            .replace("__NEURONS__", &neurons)
            .replace("__EDGES__", &edges)
    }
}

// Page used by to_html: drag to rotate, scroll to zoom
const HTML_TEMPLATE: &str = r##"<!DOCTYPE html>
<html>
<head>
<meta charset="utf-8">
<title>monhumnet network</title>
<style>
  body { margin: 0; background: #111; color: #ddd; font: 13px sans-serif; overflow: hidden; }
  canvas { display: block; }
  #info { position: absolute; top: 10px; left: 10px; line-height: 1.6; }
</style>
</head>
<body>
<div id="info"></div>
<canvas id="c"></canvas>
<script>
const neurons = [__NEURONS__];
const edges = [__EDGES__];
const colors = ["#4caf50", "#9e9e9e", "#2196f3"]; // input green, hidden gray, output blue
const names = ["input", "hidden", "output"];

const c = document.getElementById("c");
const ctx = c.getContext("2d");


// Weight range, used to map each synapse to a 0..1 intensity
let wMin = Infinity, wMax = -Infinity;
for (const e of edges) { wMin = Math.min(wMin, e[2]); wMax = Math.max(wMax, e[2]); }
const intensity = w => (wMax > wMin ? (w - wMin) / (wMax - wMin) : 1);

// Weak = blue, strong = red
const weakColor = [60, 110, 255], strongColor = [255, 60, 40];
function edgeColor(f) {
  const r = weakColor[0] + (strongColor[0] - weakColor[0]) * f;
  const g = weakColor[1] + (strongColor[1] - weakColor[1]) * f;
  const b = weakColor[2] + (strongColor[2] - weakColor[2]) * f;
  return `rgba(${r}, ${g}, ${b}, ${0.15 + 0.75 * f})`;
}

// Draw weak synapses first so strong ones end up on top
edges.sort((a, b) => a[2] - b[2]);

// Legend
const counts = [0, 0, 0];
for (const n of neurons) counts[n[2]]++;
const range = edges.length ? `${wMin.toFixed(2)} &ndash; ${wMax.toFixed(2)}` : "none";
document.getElementById("info").innerHTML =
  names.map((name, t) => `<span style="color:${colors[t]}">&#9679;</span> ${name}: ${counts[t]}`).join("<br>") +
  `<br>synapses: ${edges.length}` +
  `<br>weak <span style="display:inline-block;width:100px;height:8px;vertical-align:middle;` +
  `background:linear-gradient(to right, ${edgeColor(0)}, ${edgeColor(1)})"></span> strong` +
  `<br>weights: ${range}` +
  `<br><br><label><input type="checkbox" id="equal"> equal scale</label>` +
  `<br>drag to pan, scroll to zoom`;

let zoom = 1, panX = 0, panY = 0;

// Maps a neuron [x, y, type] to screen coordinates.
// Each axis is stretched to fit the screen unless "equal scale" is checked.
function makeProjection() {
  const h = 0, v = 1;
  let hMin = Infinity, hMax = -Infinity, vMin = Infinity, vMax = -Infinity;
  for (const n of neurons) {
    hMin = Math.min(hMin, n[h]); hMax = Math.max(hMax, n[h]);
    vMin = Math.min(vMin, n[v]); vMax = Math.max(vMax, n[v]);
  }
  const margin = 60;
  let sh = (c.width - 2 * margin) / Math.max(hMax - hMin, 1);
  let sv = (c.height - 2 * margin) / Math.max(vMax - vMin, 1);
  if (document.getElementById("equal").checked) sh = sv = Math.min(sh, sv);
  const hMid = (hMin + hMax) / 2, vMid = (vMin + vMax) / 2;
  return n => [
    c.width / 2 + panX + (n[h] - hMid) * sh * zoom,
    c.height / 2 + panY - (n[v] - vMid) * sv * zoom,
  ];
}

function draw() {
  c.width = innerWidth;
  c.height = innerHeight;
  ctx.fillStyle = "#111";
  ctx.fillRect(0, 0, c.width, c.height);
  const p = neurons.map(makeProjection());

  // Synapses: stronger weight = redder, thicker and more opaque line
  for (const [s, t, w] of edges) {
    const f = intensity(w);
    ctx.strokeStyle = edgeColor(f);
    ctx.lineWidth = 0.3 + 2.5 * f;
    ctx.beginPath();
    ctx.moveTo(p[s][0], p[s][1]);
    ctx.lineTo(p[t][0], p[t][1]);
    ctx.stroke();
  }

  // Neurons: hidden first, then inputs and outputs on top
  for (const type of [1, 0, 2]) {
    ctx.fillStyle = colors[type];
    for (let i = 0; i < neurons.length; i++) {
      if (neurons[i][2] !== type) continue;
      ctx.beginPath();
      ctx.arc(p[i][0], p[i][1], 4, 0, 2 * Math.PI);
      ctx.fill();
    }
  }

  // Axis labels in the bottom-left corner
  ctx.fillStyle = "#ddd";
  ctx.font = "13px sans-serif";
  ctx.fillText("x \u2192", 40, c.height - 15);
  ctx.fillText("\u2191 y", 10, c.height - 35);
}

function resetView() {
  zoom = 1; panX = 0; panY = 0;
  draw();
}

document.getElementById("equal").onchange = resetView;

let drag = null;
c.onmousedown = e => { drag = [e.clientX, e.clientY]; };
onmouseup = () => { drag = null; };
onmousemove = e => {
  if (!drag) return;
  panX += e.clientX - drag[0];
  panY += e.clientY - drag[1];
  drag = [e.clientX, e.clientY];
  draw();
};

// Zoom around the mouse cursor
c.onwheel = e => {
  e.preventDefault();
  const factor = e.deltaY < 0 ? 1.1 : 0.9;
  const mx = e.clientX - c.width / 2 - panX;
  const my = e.clientY - c.height / 2 - panY;
  panX -= mx * (factor - 1);
  panY -= my * (factor - 1);
  zoom *= factor;
  draw();
};
onresize = draw;
draw();
</script>
</body>
</html>
"##;

// First version of the neural network creation function
// this is the most simple way of representing one: Fixed number of input neurons
// fixed number of hidden neurons and fixed number of output neurons
//
// A simple function positions the neurons ins a 3D space, the inputs neurons are placed in a plane
// Hidden neurons are placed in a cube and output neurons are placed in a plane
// The distribution of neurons is uniform at first, but we can add some randomness to the position of the neurons later on
// The synapses are created based on the distance between neurons, where the closer the neurons are, the more likely they are to be connected
//
// Synapses:
// The synapses are the ones that connect the neurons. The train process will be based on the synapses and their weights.
// At first, the synapses are created with a random default weight, and are not fully connected to all available neurons.
// The point of training is to adjust the weights and the connections between neurons, so that the network can learn to produce the desired output for a given input.

fn create_input_neurons(net: &mut NeuralNetwork, input_neurons: u32) -> f32 {
    let from = net.space.center_bottom().x - net.space.lenght * 0.05;
    let to = net.space.center_bottom().x + net.space.lenght * 0.05;
    let positions = net.space.generate_line_positions(
        'x',
        from,
        to,
        input_neurons,
        net.space.center_bottom().y,
    );
    for i in 0..positions.len() {
        let position = positions[i];
        let neuron = Neuron {
            threshold: 0.0,
            position: position,
            bias: 0.0,
            neuron_type: NeuronType::Input,
            number_connections: 0,
        };
        let index = net.add_neuron(neuron);
        net.input_neurons.insert(index);
    }

    // y position of plane
    net.space.center_bottom().y
}

fn create_output_neurons(net: &mut NeuralNetwork, output_neurons: u32) -> f32 {
    let from = net.space.center_top().x - net.space.lenght * 0.05;
    let to = net.space.center_top().x + net.space.lenght * 0.05;
    let positions =
        net.space
            .generate_line_positions('x', from, to, output_neurons, net.space.center_top().y);
    for i in 0..positions.len() {
        let position = positions[i];
        let neuron = Neuron {
            threshold: 0.0,
            position: position,
            bias: 0.0,
            neuron_type: NeuronType::Output,
            number_connections: 0,
        };
        let index = net.add_neuron(neuron);
        net.output_neurons.insert(index);
    }

    // y position of plane
    net.space.center_top().y
}

fn generate_position(
    max_distance: f32,
    batch_n: u32,
    min_limit: i32,
    max_limit: i32,
    rng: &mut StdRng,
    offset: f32,
) -> Position {
    let x: f32 = rng.random_range(min_limit..max_limit) as f32;
    let y: f32 = rng.random_range(
        (batch_n as f32 * max_distance + offset)..(batch_n + 1) as f32 * max_distance + offset,
    ) as f32;

    Position { x: x, y: y }
}

fn create_hidden_neurons(net: &mut NeuralNetwork, hidden_neurons: u32, seed: u64) {
    let y_min = net.space.center_bottom().y;
    let y_max = net.space.center_top().y;
    let batches = ((y_max - y_min) / net.space.max_neuron_reach()) as u32;
    let limit = net.space.lenght / 2.0;
    let neuron_per_batch = hidden_neurons / batches as u32;
    let mut rng: StdRng = StdRng::seed_from_u64(seed);
    for i in 0..batches {
        for _j in 0..neuron_per_batch {
            // Create hidden neurons
            let neuron = Neuron {
                threshold: 0.0,
                position: generate_position(
                    net.space.max_neuron_reach(),
                    i,
                    -limit as i32,
                    limit as i32,
                    &mut rng,
                    y_min,
                ),
                bias: 0.0,
                neuron_type: NeuronType::Hidden,
                number_connections: 0,
            };
            net.add_neuron(neuron);
        }
    }
}

pub fn create_network(
    input_neurons: u32,
    hidden_neurons: u32,
    output_neurons: u32,
    synapses_percentage: f32,
    seed: u64,
) -> NeuralNetwork {
    let mut net = NeuralNetwork::new();

    // placeholder for placing inputs synapses
    create_input_neurons(&mut net, input_neurons);
    create_output_neurons(&mut net, output_neurons);
    create_hidden_neurons(&mut net, hidden_neurons, seed);
    net.create_synapses(synapses_percentage, seed);
    net
}

#[test]
fn test_create_network() {
    let net = create_network(10, 100, 10, 0.2, 42);
    assert_eq!(net.neurons.len(), 120);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_embeds_neurons_and_synapses() {
        let net = create_network(4, 20, 4, 0.2, 42);
        let html = net.to_html();
        assert!(!html.contains("__NEURONS__"));
        assert!(!html.contains("__EDGES__"));

        let p = &net.neurons[0].position;
        assert!(html.contains(&format!("[{},{},0]", p.x, p.y)));
    }
}
