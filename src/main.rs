mod model;
mod operations;

use crate::model::Layer;
use crate::model::Network;
use crate::operations::Matrix;
use crate::operations::Rand;
use crate::operations::sigmoid;

fn main() {
    let mut generator = Rand::new();
    let mut weights = Matrix::from_vector(3, 2, vec![1.0, 0.0, 0.0, 1.0, 1.0, 1.0]);
    weights.fill_random(&mut generator);

    weights.display();
}
