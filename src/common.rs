use bevy::ecs::component::Mutable;
use bevy::prelude::*;
use std::marker::PhantomData;

pub trait BrainInput: Component + Default {}
pub trait BrainOutput: Component<Mutability = Mutable> + Default {}

pub trait BrainSpec: Send + Sync + 'static {
    type Input: BrainInput;
    type Output: BrainOutput;
}

pub trait Brain<S: BrainSpec>: Send + Sync + 'static {
    fn think(&self, input: &S::Input) -> S::Output;
}

#[derive(Component)]
pub struct BrainId<S: BrainSpec> {
    pub(crate) value: usize,
    _phantom: PhantomData<fn() -> S>,
}

impl<S: BrainSpec> Clone for BrainId<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: BrainSpec> Copy for BrainId<S> {}

#[derive(Resource)]
pub struct BrainStorage<S: BrainSpec> {
    items: Vec<Box<dyn Brain<S>>>,
}

impl<S: BrainSpec> BrainStorage<S> {
    pub fn new() -> Self {
        Self { items: default() }
    }

    pub fn find(&self, id: BrainId<S>) -> Option<&dyn Brain<S>> {
        self.items.get(id.value).map(AsRef::as_ref)
    }

    pub fn add(&mut self, brain: impl Brain<S>) -> BrainId<S> {
        let id = BrainId::<S> {
            value: self.items.len(),
            _phantom: PhantomData,
        };
        self.items.push(Box::new(brain));
        id
    }

    pub fn change(&mut self, id: BrainId<S>, new_brain: impl Brain<S>) -> Result<(), &'static str> {
        let Some(slot) = self.items.get_mut(id.value) else {
            return Err("Cannot change a brain that does not exist");
        };
        *slot = Box::new(new_brain);
        Ok(())
    }
}

impl<S: BrainSpec> Default for BrainStorage<S> {
    fn default() -> Self {
        Self::new()
    }
}
