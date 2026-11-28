use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use std::marker::PhantomData;

use signals::{BrainInput, BrainOutput};

pub mod scripted_brain;
mod signals;

pub mod prelude {
    pub use crate::signals::*;
    pub use crate::{Brain, BrainComponent, BrainPlugin};
}

pub trait Brain<const IN: usize, const OUT: usize, I, O>: Send + Sync + 'static
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>,
{
    fn think(&self, input: &I) -> O;
}

#[derive(Component)]
pub struct BrainComponent<const IN: usize, const OUT: usize, I, O>(
    pub Box<dyn Brain<IN, OUT, I, O>>,
)
where
    I: BrainInput<IN> + Component,
    O: BrainOutput<OUT> + Component;

pub struct BrainPlugin<const IN: usize, const OUT: usize, I, O>(PhantomData<fn() -> (I, O)>);

impl<const IN: usize, const OUT: usize, I, O> Default for BrainPlugin<IN, OUT, I, O> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<const IN: usize, const OUT: usize, I, O> Plugin for BrainPlugin<IN, OUT, I, O>
where
    I: BrainInput<IN> + Component,
    O: BrainOutput<OUT> + Component<Mutability = Mutable>,
{
    fn build(&self, app: &mut App) {
        app.add_systems(Update, Self::brains_calculations);
    }
}

impl<const IN: usize, const OUT: usize, I, O> BrainPlugin<IN, OUT, I, O>
where
    I: BrainInput<IN> + Component,
    O: BrainOutput<OUT> + Component<Mutability = Mutable>,
{
    pub fn brains_calculations(mut query: Query<(&I, &mut O, &BrainComponent<IN, OUT, I, O>)>) {
        for (input, mut output, brain) in &mut query {
            *output = brain.0.think(input);
        }
    }
}
