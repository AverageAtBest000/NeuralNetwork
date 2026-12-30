# NeuralNetwork

![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![Edition](https://img.shields.io/badge/edition-2024-informational)
![Build](https://img.shields.io/badge/build-Cargo-brown?logo=rust)
![Dependencies](https://img.shields.io/badge/dependencies-none-brightgreen)
![License](https://img.shields.io/badge/license-GPL--3.0-green)

A feedforward neural network written from scratch in Rust, with no dependencies. The matrix math, random number generator, forward pass, backpropagation and training loop are all implemented in this repo.

The network currently learns two-input logic gates (NAND and XOR). The end goal is to run it on a small differential drive robot for basic obstacle avoidance.

## Getting started

You need Rust 1.85 or newer, since the project uses the 2024 edition.

```bash
git clone https://github.com/AverageAtBest000/NeuralNetwork
cd NeuralNetwork
cargo run --release
```

This trains a network on the NAND truth table for 10,000 epochs, prints the average loss every 100 epochs, then prints the network's guess for each input:

```
On pass 100, Average Loss : 0.197203
On pass 200, Average Loss : 0.067118
On pass 300, Average Loss : 0.010072
...
On pass 10000, Average Loss : 0.000039

Results :
0 NAND 0 -> guessed 0.9998, expected 1
0 NAND 1 -> guessed 0.9933, expected 1
1 NAND 0 -> guessed 0.9936, expected 1
1 NAND 1 -> guessed 0.0084, expected 0
```

Exact numbers change from run to run because the starting weights are seeded from the system clock.

## Changing the experiment

All of the settings are in `src/main.rs`:

| Setting | Where | Default |
| --- | --- | --- |
| Training data | `data` in `main()` | `nand_data()` |
| Epochs | `epochs` in `main()` | `10000` |
| Learning rate | `learning_rate` in `main()` | `0.5` |
| Layer sizes | array in `populate()` | `[2, 4, 1]` |

To train on XOR instead, swap `nand_data()` for `xor_data()` and change the `NAND` label in the results `println!`.

The first and last layer sizes have to match the number of inputs and outputs in the training data. You can add hidden layers by adding numbers in between, e.g. `[2, 4, 4, 1]`.

## How it works

**Setup.** Each layer holds a weight matrix and a bias vector, filled with random values in [0, 1) from a small xorshift generator.

**Forward pass.** Each layer computes the following, where σ is the sigmoid function:

$$a = \sigma(W a_{prev} + b)$$

The input and output of every layer are saved for use in the backward pass.

**Backward pass.** Loss is the squared error, $C = \sum (a - y)^2$. Starting from $\frac{\partial C}{\partial a} = 2(a - y)$ at the output, each layer applies the chain rule, working from last to first:

$$\frac{\partial C}{\partial z} = a \odot (1 - a) \odot \frac{\partial C}{\partial a}$$

$$\frac{\partial C}{\partial W} = \frac{\partial C}{\partial z} a_{prev}^T \qquad \frac{\partial C}{\partial b} = \frac{\partial C}{\partial z} \qquad \frac{\partial C}{\partial a_{prev}} = W^T \frac{\partial C}{\partial z}$$

**Update.** Each gradient is multiplied by the learning rate and subtracted from the weights and biases. This happens after every training example, not once per epoch.

## File tree

```
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
└── src
    ├── main.rs              # Training data, settings and training loop
    ├── model
    │   ├── layer.rs         # Weights, biases and a single layer's forward pass
    │   └── network.rs       # Forward and backward propagation
    ├── model.rs
    ├── operations
    │   ├── activation.rs    # Sigmoid and its derivative
    │   ├── matrix.rs        # Matrix struct and operations
    │   └── random.rs        # Xorshift random number generator
    └── operations.rs
```

## Roadmap

- [x] Matrix operations
- [x] Forward propagation
- [x] Backpropagation
- [x] Training loop
- [ ] Obstacle avoidance on a differential drive robot

## License

[GPL-3.0](LICENSE)
