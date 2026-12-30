use crate::model::layer::{self, Layer};
use crate::operations::matrix::Matrix;
use crate::operations::sigmoid_derrivative;

pub struct Network {
    pub layers: Vec<Layer>,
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
        &mut self,
        pairs: &mut Vec<(Matrix, Matrix)>,
        answers: &Matrix,
        out: &Matrix,
        epsilon: f64,
    ) {
        let mut last_dc_da = out.subtract(answers).mult_scalar(2.0);
        for i in (0..(pairs.len())).rev() {
            let pair = pairs[i].clone();
            let da_dz = pair.1.map(sigmoid_derrivative);

            let dc_dz = da_dz.hadamard(&last_dc_da);
            let dc_dw = dc_dz.multiply(&Matrix::transpose_2(&pair.0));

            last_dc_da = Matrix::transpose_2(&self.layers[i].weights).multiply(&dc_dz);

            self.layers[i].weights = self.layers[i].weights.subtract(&dc_dw.mult_scalar(epsilon));
            self.layers[i].biases = self.layers[i].biases.subtract(&dc_dz.mult_scalar(epsilon));
        }
    }
}
