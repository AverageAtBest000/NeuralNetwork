use crate::model::layer::{self, Layer};
use crate::operations::matrix::Matrix;
use crate::operations::sigmoid_derrivative;

pub struct Network {
    layers: Vec<Layer>,
}

impl Network {
    pub fn new(layers: Vec<Layer>) -> Network {
        Network { layers }
    }

    pub fn forward_propagate(
        &self,
        input_layer: Matrix,
        pairs: &mut Vec<(Matrix, Matrix)>,
    ) -> Matrix {
        pairs.clear();
        let mut inl = input_layer;
        for layer in &self.layers {
            let out = layer.forward(&inl);
            pairs.push((inl, out.clone()));
            inl = out;
        }

        inl
    }

    pub fn backward_propate(
        pairs: &mut Vec<(Matrix, Matrix)>,
        weights: &mut Vec<Layer>,
        answers: &Matrix,
        out: &Matrix,
        epsilon: f64,
    ) {
        let mut last_dc_da = out.subtract(answers).mult_scalar(2.0);
        for i in (0..(pairs.len())).rev() {
            let pair = pairs[i].clone();
            let da_dz = pair.1.map(sigmoid_derrivative);

            let weights_transposed = &weights[i].weights;
            let dc_da = last_dc_da.hadamard(&da_dz).multiply(weights_transposed);
            let dc_dz = dc_da.hadamard(&da_dz);

            let transposed = Matrix::transpose_2(&pair.0);
            let dc_dw = dc_dz.multiply(&transposed);

            last_dc_da = dc_da;
        }
    }
}
