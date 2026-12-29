mod model;
mod operations;

use crate::model::Layer;
use crate::model::Network;
use crate::operations::Matrix;
use crate::operations::Rand;
use crate::operations::sigmoid;

fn main() {
    let input: Vec<f64> = vec![1.0, 0.0];
    let mut generator = Rand::new();
    let mut pairs: Vec<(Matrix, Matrix)> = Vec::new();
    let mut layers: Vec<Layer> = Vec::new();
    let mut Network = Network::new(layers);

    let epochs = 10000;

    let input_layer = Matrix::from_vector(2, 1, input);

    for i in 0..epochs {
        Network.forward_propagate(input_layer.clone(), &mut pairs);
    }
}
