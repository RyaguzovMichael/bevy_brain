use bevy::prelude::*;
use std::sync::Arc;

#[cfg(feature = "neuro")]
use crate::neuro_brain::prelude::*;

pub trait BrainInput<const N: usize>: Send + Sync + 'static {
    #[cfg(feature = "neuro")]
    fn fill(&self, _input: &mut [Normalized; N]) {
        debug_assert!(
            false,
            "BrainInput::fill is not implemented. It is required to feed data into neural network brains."
        );
    }
}

pub trait BrainOutput<const N: usize>: Send + Sync + 'static {
    #[cfg(feature = "neuro")]
    fn apply(&mut self, _output: &[f32; N]) {
        debug_assert!(
            false,
            "BrainOutput::apply is not implemented. It is required to read output from neural network brains."
        );
    }
}

pub trait Brain<const IN: usize, const OUT: usize, I, O>: Send + Sync + 'static
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>,
{
    fn think(&self, input: &I) -> O;
}

#[derive(Resource)]
pub struct BrainAsset<const IN: usize, const OUT: usize, I, O>(
    pub(crate) Arc<dyn Brain<IN, OUT, I, O>>,
)
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>;

#[derive(Component)]
pub struct BrainComponent<const IN: usize, const OUT: usize, I, O>(
    pub(crate) Arc<dyn Brain<IN, OUT, I, O>>,
)
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>;
