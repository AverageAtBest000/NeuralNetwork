use crate::operations::activation::sigmoid;
use crate::operations::matrix::Matrix;

pub struct Layer {
    pub weights: Matrix,
    pub biases: Matrix,
}

impl Layer {
    pub fn new(weights: Matrix, biases: Matrix) -> Self {
        Self { weights, biases }
    }

    pub fn forward(&self, input: &Matrix) -> Matrix {
        let weighted_input = self.weights.multiply(input);
        let z = weighted_input.add(&self.biases);

        z.map(sigmoid)
    }
}
