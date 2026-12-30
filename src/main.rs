mod model;
mod operations;

use crate::model::Layer;
use crate::model::Network;
use crate::operations::Matrix;
use crate::operations::Rand;
use crate::operations::activation::square;

fn main() {
    let mut pairs: Vec<(Matrix, Matrix)> = Vec::new();
    let mut network = Network::new(populate());
    let data = nand_data();
    let epochs = 10000;
    let learning_rate = 0.5;

    for i in 0..epochs {
        let mut total_loss = 0.0;

        for (input, answer) in &data {
            let out = network.forward_propagate(input.clone(), &mut pairs);
            total_loss += get_loss(answer, &out);
            network.backward_propate(&mut pairs, answer, &out, learning_rate);
        }

        if (i + 1) % 100 == 0 {
            println!(
                "On pass {}, Average Loss : {:.6}",
                i + 1,
                total_loss / data.len() as f64
            );
        }
    }

    println!("\nResults :");
    for (input, answer) in &data {
        let out = network.forward_propagate(input.clone(), &mut pairs);
        println!(
            "{} NAND {} -> guessed {:.4}, expected {}",
            input.get(0, 0),
            input.get(1, 0),
            out.get(0, 0),
            answer.get(0, 0)
        );
    }
}

/// The four XOR cases as (input, answer) pairs
#[allow(dead_code)]
fn xor_data() -> Vec<(Matrix, Matrix)> {
    let cases = [
        ([0.0, 0.0], 0.0),
        ([0.0, 1.0], 1.0),
        ([1.0, 0.0], 1.0),
        ([1.0, 1.0], 0.0),
    ];

    let mut data: Vec<(Matrix, Matrix)> = Vec::new();
    for (input, answer) in cases {
        data.push((
            Matrix::from_vector(2, 1, input.to_vec()),
            Matrix::from_vector(1, 1, vec![answer]),
        ));
    }

    data
}

/// The four NAND cases as (input, answer) pairs
fn nand_data() -> Vec<(Matrix, Matrix)> {
    let cases = [
        ([0.0, 0.0], 1.0),
        ([0.0, 1.0], 1.0),
        ([1.0, 0.0], 1.0),
        ([1.0, 1.0], 0.0),
    ];

    let mut data: Vec<(Matrix, Matrix)> = Vec::new();
    for (input, answer) in cases {
        data.push((
            Matrix::from_vector(2, 1, input.to_vec()),
            Matrix::from_vector(1, 1, vec![answer]),
        ));
    }

    data
}

fn get_loss(target: &Matrix, output: &Matrix) -> f64 {
    let error = output.subtract(target);
    error.map(square).sum()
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
