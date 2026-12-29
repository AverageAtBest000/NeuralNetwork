mod model;
mod operations;

use crate::model::Layer;
use crate::model::Network;
use crate::operations::Matrix;
use crate::operations::Rand;

fn main() {
    let input: Vec<f64> = vec![1.0, 0.0];
    let mut pairs: Vec<(Matrix, Matrix)> = Vec::new();
    let network = Network::new(populate());
    let epochs = 10000;
    let input_layer = Matrix::from_vector(2, 1, input);

    for i in 0..epochs {
        network.forward_propagate(input_layer.clone(), &mut pairs);
    }
}

fn populate() -> Vec<Layer> {
    let mut layers: Vec<Layer> = Vec::new();
    let mut generator = Rand::new();

    for pair in [2, 4, 1].windows(2) {
        let mut weights = Matrix::new(pair[1], pair[0]);
        let mut biases = Matrix::new(pair[1], 1);
        weights.fill_random(&mut generator);
        biases.fill_random(&mut generator);
        layers.push(Layer::new(weights, biases));
    }

    layers
}
