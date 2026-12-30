pub fn sigmoid(x: f64) -> f64 {
    1.0 / (1.0 + (-1.0 * x).exp())
}

pub fn sigmoid_derrivative(z: f64) -> f64 {
    z * (1.0 - z)
}

pub fn square(x: f64) -> f64 {
    x * x
}
