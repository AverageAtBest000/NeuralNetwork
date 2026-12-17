# NeuralNetwork

![Language](https://img.shields.io/badge/language-Rust-orange?logo=rust)
![Edition](https://img.shields.io/badge/edition-2024-informational)
![Build](https://img.shields.io/badge/build-Cargo-brown?logo=rust)
![Dependencies](https://img.shields.io/badge/dependencies-none-brightgreen)
![License](https://img.shields.io/badge/license-GPL--3.0-green)

A no dependencies neural network written in rust. This project will ultimately be deployed to implement basic obstacle avoidance on a small robot with differential drive.
# Getting started 

First run: 

```bash
git clone https://github.com/AverageAtBest000/NeuralNetwork
cd NeuralNetwork
```

Then, in order to run the current network, run:
```bash
cargo run
```

# File tree
```
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
└── src
    ├── main.rs
    ├── model
    │   ├── layer.rs
    │   └── network.rs
    ├── model.rs
    ├── operations
    │   ├── activation.rs
    │   └── matrix.rs
    └── operations.rs
```
