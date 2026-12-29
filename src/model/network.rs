use crate::model::layer::Layer;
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
        let mut layer_out = self.layers[0].forward(&input_layer);

        for layer in 1..self.layers.len() {
            let input = layer_out.clone();
            layer_out = self.layers[layer].forward(&layer_out);
            pairs.push((input, layer_out.clone()));
        }

        layer_out
    }
}
