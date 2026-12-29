use crate::model::layer::{self, Layer};
use crate::operations::matrix::Matrix;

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
}
