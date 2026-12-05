use std::marker::PhantomData;

use bevy::ecs::{resource::Resource, component::Component };
use crate::prelude::*;

#[derive(Resource)]
pub struct BrainStorage<S: BrainSpec> {
    items: Vec<Box<dyn Brain<S>>>,
}

impl<S: BrainSpec> BrainStorage<S> {
    #[must_use]
    pub fn get(&self, id: BrainId<S>) -> Option<&dyn Brain<S>> {
        self.items.get(id.get()).map(AsRef::as_ref)
    }

    #[must_use]
    pub fn push(&mut self, brain: impl Brain<S>) -> BrainId<S> {
        let id = BrainId::<S>::new(self.items.len());
        self.items.push(Box::new(brain));
        id
    }

    pub fn replace(
        &mut self,
        id: BrainId<S>,
        new_brain: impl Brain<S>,
    ) -> Result<Box<dyn Brain<S>>, BrainError> {
        let Some(slot) = self.items.get_mut(id.get()) else {
            return Err(BrainError::StorageNotFound(id.get(), std::any::type_name::<S>()));
        };
        let old = std::mem::replace(slot, Box::new(new_brain));
        Ok(old)
    }
}

impl<S: BrainSpec> BrainStorage<S> {
    pub fn new() -> Self {
        Self { items: Vec::new() }
    }
}

impl<S: BrainSpec> Default for BrainStorage<S> {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Component)]
pub struct BrainId<S: BrainSpec>(usize, PhantomData<fn() -> S>);

impl<S: BrainSpec> BrainId<S> {
    pub(crate) fn new(value: usize) -> Self {
        Self(value, PhantomData)
    }

    pub fn get(&self) -> usize {
        self.0
    }
}

impl<S: BrainSpec> Clone for BrainId<S> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<S: BrainSpec> Copy for BrainId<S> {}
