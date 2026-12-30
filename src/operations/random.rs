use std::time::{SystemTime, UNIX_EPOCH};

pub struct Rand {
    seed: u64,
}

impl Rand {
    pub fn new() -> Self {
        let time = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("System time is before UNIX EPOCH")
            .as_nanos() as u64;
        Self::from_seed(time)
    }

    pub fn from_seed(seed: u64) -> Self {
        Self {
            seed: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
        }
    }

    pub fn next_f64(&mut self) -> f64 {
        (self.rand_u64() >> 11) as f64 / (1u64 << 53) as f64
    }

    #[allow(dead_code)]
    pub fn next_f64_signed(&mut self) -> f64 {
        2.0 * self.next_f64() - 1.0
    }

    pub fn rand_u64(&mut self) -> u64 {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        self.seed
    }
}
