use bevy::ecs::component::{Component, Mutable};

pub trait BrainInput: Component + Default {}
pub trait BrainOutput: Component<Mutability = Mutable> + Default {}

pub trait BrainSpec: Send + Sync + 'static {
    type Input: BrainInput;
    type Output: BrainOutput;
}

pub trait Brain<S: BrainSpec>: Send + Sync + 'static {
    fn think(&self, input: &S::Input) -> S::Output;
}
