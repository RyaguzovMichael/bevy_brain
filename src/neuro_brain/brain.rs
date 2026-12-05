use crate::{
    common::{Brain, BrainInput, BrainOutput, BrainSpec},
    neuro_brain::{error::NeuroBrainError, scalars::Normalized},
};
use burn::module::Module;
use burn::{Tensor, store::ModuleRecord, tensor::Device};
use std::path::Path;

use burn::nn::{Linear, LinearConfig};
use burn::tensor::activation::relu;

// neuro_brain
#[cfg(feature = "neuro")]
pub trait NeuroInput<const IN: usize>: BrainInput {
    fn fill(&self, input: &mut [Normalized; IN]);
}

#[cfg(feature = "neuro")]
pub trait NeuroOutput<const OUT: usize>: BrainOutput + Default {
    fn apply(&mut self, output: &[f32; OUT]);
}

/// Where to get the brain's weights from.
///
/// A self-contained asset in memory: after creation it needs no files.
/// Saving to disk is an optional operation (`save`), not part of the lifecycle.
#[derive(Clone)]
pub struct NeuroBrainWeights {
    pub(super) record: ModuleRecord,
}

impl NeuroBrainWeights {
    /// Load weights from a burnpack file (`.mpk`).
    ///
    /// The file is read into memory entirely on the call (`ModuleRecord::load` does not
    /// work — it leaves tensors file-backed and reads them lazily on the first forward).
    /// After the call returns, the file is no longer needed.
    pub fn from_file(path: impl AsRef<Path>) -> Result<Self, NeuroBrainError> {
        let bytes = std::fs::read(path)?;
        Self::from_bytes(bytes)
    }

    /// Weights from a buffer of burnpack data.
    pub fn from_bytes(bytes: Vec<u8>) -> Result<Self, NeuroBrainError> {
        let record = ModuleRecord::from_bytes(burn::tensor::Bytes::from_bytes_vec(bytes))
            .map_err(|err| NeuroBrainError::Load(err.to_string()))?;
        Ok(Self { record })
    }

    /// Save weights to a burnpack file (`.mpk`). Clones the record before writing,
    /// so double memory usage during the save is unavoidable.
    pub fn save(&self, path: impl AsRef<Path>) -> Result<(), NeuroBrainError> {
        self.record
            .clone()
            .save(path)
            .map_err(|err| NeuroBrainError::Save(err.to_string()))
    }
}

/// Neural network brain on burn (Flex backend).
///
/// Fully immutable after building: one instance can be shared by any number of
/// entities. To update weights, a new brain is created and the component/resource
/// is swapped from the outside.
pub struct NeuroBrain<const IN: usize, const OUT: usize> {
    pub(super) model: Mlp,
    pub(super) device: Device,
}

impl<const IN: usize, const OUT: usize> NeuroBrain<IN, OUT> {
    /// Brain weights as a standalone asset (clone of the record).
    pub fn weights(&self) -> NeuroBrainWeights {
        NeuroBrainWeights {
            record: self.model.clone().into_record(),
        }
    }

    /// Brain weights as a standalone asset, consuming the brain.
    pub fn into_weights(self) -> NeuroBrainWeights {
        NeuroBrainWeights {
            record: self.model.into_record(),
        }
    }
}

impl<const IN: usize, const OUT: usize, S> Brain<S> for NeuroBrain<IN, OUT>
where
    S: BrainSpec,
    S::Input: NeuroInput<IN>,
    S::Output: NeuroOutput<OUT>,
{
    fn think(&self, input: &S::Input) -> S::Output {
        let mut raw = [Normalized::default(); IN];
        input.fill(&mut raw);

        let floats: [f32; IN] = std::array::from_fn(|i| raw[i].get());
        let tensor = Tensor::<2>::from_data([floats], &self.device);

        let output = self.model.forward(tensor);
        // A panic here is a library bug (output size and type are guaranteed by Mlp),
        // so these cases should be caught by tests.
        let data = output
            .try_into_data()
            .expect("neuro brain output readback failed");
        let values = data
            .as_slice::<f32>()
            .expect("neuro brain output must be f32");
        let out: [f32; OUT] = values.try_into().expect("neuro brain output size mismatch");

        let mut output = S::Output::default();
        output.apply(&out);
        output
    }
}

/// Simple MLP: hidden layers with ReLU, final layer linear.
#[derive(Module, Debug)]
pub(super) struct Mlp {
    layers: Vec<Linear>,
}

impl Mlp {
    /// `input` — input size, `hidden` — hidden layer sizes, `output` — output size.
    pub(super) fn new(input: usize, hidden: &[usize], output: usize, device: &Device) -> Self {
        let mut dims = Vec::with_capacity(hidden.len() + 2);
        dims.push(input);
        dims.extend_from_slice(hidden);
        dims.push(output);

        let layers = dims
            .windows(2)
            .map(|w| LinearConfig::new(w[0], w[1]).init(device))
            .collect();

        Self { layers }
    }

    pub(super) fn forward(&self, mut x: Tensor<2>) -> Tensor<2> {
        let last = self.layers.len() - 1;
        for (i, layer) in self.layers.iter().enumerate() {
            x = layer.forward(x);
            if i != last {
                x = relu(x);
            }
        }
        x
    }
}
