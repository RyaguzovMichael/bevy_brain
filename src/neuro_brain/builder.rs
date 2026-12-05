use burn::Tensor;
use burn::module::Module;
use burn::tensor::Device;

use crate::neuro_brain::brain::{Mlp, NeuroBrain, NeuroBrainWeights};
use crate::neuro_brain::error::NeuroBrainError;

// Flex keeps the RNG in global state (`SEED: Mutex<Option<StdRng>>`), so setting
// the seed and materializing lazy parameters must happen in one critical section;
// otherwise another thread can interleave and steal the seed. This lock is process-wide
// and covers the whole random-initialization branch, in production and tests alike.
static SEED_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[derive(Default)]
pub struct NeuroBrainBuilder<const IN: usize, const OUT: usize> {
    hidden: Vec<usize>,
    seed: Option<u64>,
    weights: Option<NeuroBrainWeights>,
}

impl<const IN: usize, const OUT: usize> NeuroBrainBuilder<IN, OUT> {
    /// Create a builder
    pub fn new() -> Self {
        Self {
            hidden: Vec::new(),
            seed: None,
            weights: None,
        }
    }

    /// Add a hidden layer of the given size. Can be called multiple times.
    pub fn layer(mut self, size: usize) -> Self {
        self.hidden.push(size);
        self
    }

    /// Deterministic weight initialization. Optional.
    pub fn seed(mut self, seed: u64) -> Self {
        self.seed = Some(seed);
        self
    }

    /// Weights from `NeuroBrainWeights` (e.g. `NeuroBrainWeights::from_file("weights.mpk")`).
    pub fn weights(mut self, weights: NeuroBrainWeights) -> Self {
        self.weights = Some(weights);
        self
    }

    pub fn build(self) -> Result<NeuroBrain<IN, OUT>, NeuroBrainError> {
        if IN == 0 {
            return Err(NeuroBrainError::InvalidConfiguration(
                "input size must be at least 1",
            ));
        }
        if OUT == 0 {
            return Err(NeuroBrainError::InvalidConfiguration(
                "output size must be at least 1",
            ));
        }
        if self.hidden.contains(&0) {
            return Err(NeuroBrainError::InvalidConfiguration(
                "hidden layer size must be at least 1",
            ));
        }

        let device = Device::flex();
        let mut model = Mlp::new(IN, &self.hidden, OUT, &device);

        match self.weights {
            // When loading a record, don't touch the seed or the global RNG at all:
            // random parameters never materialize (the record overwrites them).
            Some(weights) => {
                model = model
                    .try_load_record(weights.record)
                    .map_err(|err| NeuroBrainError::Load(err.to_string()))?;
            }
            None => {
                // Hold the lock across seeding AND materialization: without it,
                // another thread could seed the global RNG between our `seed` and
                // the dummy forward below (or steal entropy before it).
                let _guard = SEED_LOCK.lock().unwrap_or_else(|err| err.into_inner());
                if let Some(seed) = self.seed {
                    device.seed(seed);
                }
                // Force the lazy parameters to materialize while the seed is active:
                // otherwise random weights are generated on the first forward, with a foreign RNG.
                let _ = model.forward(Tensor::<2>::zeros([1, IN], &device));
            }
        }

        Ok(NeuroBrain { model, device })
    }
}
