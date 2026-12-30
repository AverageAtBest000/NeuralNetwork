mod model;
mod operations;

use crate::model::Layer;
use crate::model::Network;
use crate::operations::Matrix;
use crate::operations::Rand;
use crate::operations::activation::square;

fn main() {
    let input: Vec<f64> = vec![1.0, 0.0];
    let mut pairs: Vec<(Matrix, Matrix)> = Vec::new();
    let network = Network::new(populate());
    let epochs = 10000;
    let input_layer = Matrix::from_vector(2, 1, input);

    let answer_vector: Vec<f64> = vec![1.0];
    let answer = Matrix::from_vector(1, 1, answer_vector);

    for i in 0..epochs {
        let out = network.forward_propagate(input_layer.clone(), &mut pairs);
        let loss = get_loss(&answer, &out);
        println!("On pass {}", (i + 1));
        println!("Guessed : ");
        out.display();
        println!("Current Loss : {}", loss);
    }
}

fn get_loss(target: &Matrix, output: &Matrix) -> f64 {
    let error = output.subtract(target);
    error.map(square);

    error.sum()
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
