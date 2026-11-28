use std::marker::PhantomData;
use std::sync::{Arc, Mutex};

use bevy::ecs::component::Mutable;
use bevy::ecs::system::{IntoSystem, System};
use bevy::prelude::*;

use signals::{BrainInput, BrainOutput};

pub mod scripted_brain;
pub mod signals;

pub mod prelude {
    pub use crate::signals::*;
    pub use crate::{Brain, BrainAsset, BrainCommandsExt, BrainTypePlugin};
}

pub trait Brain<const IN: usize, const OUT: usize, I, O>: Send + Sync + 'static
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>,
{
    fn think(&self, input: &I) -> O;
}

#[derive(Component)]
struct BrainComponent<const IN: usize, const OUT: usize, I, O>(Arc<dyn Brain<IN, OUT, I, O>>)
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>;

/// Shared handle to a brain created by [`BrainTypePlugin`].
///
/// Cloned into every entity spawned with [`BrainCommandsExt::shared_brain`].
#[derive(Resource)]
pub struct BrainAsset<const IN: usize, const OUT: usize, I, O>(Arc<dyn Brain<IN, OUT, I, O>>)
where
    I: BrainInput<IN>,
    O: BrainOutput<OUT>;

type BoxedSystem = Box<dyn System<In = (), Out = ()>>;

/// Registers all the runtime wiring for one brain type: the shared [`BrainAsset`]
/// resource, input fillers, the brain calculation loop and output handlers.
///
/// Subscribe [`BrainAsset`] to the shared brain and spawn entities through
/// [`BrainCommandsExt::shared_brain`].
pub struct BrainTypePlugin<const IN: usize, const OUT: usize, I, O> {
    brain: Arc<dyn Brain<IN, OUT, I, O>>,
    // `Plugin::build` takes `&self`, so systems are stashed behind a Mutex
    // to be moved out when the app is built.
    input_fillers: Mutex<Vec<BoxedSystem>>,
    output_handlers: Mutex<Vec<BoxedSystem>>,
    _phantom: PhantomData<fn() -> (I, O)>,
}

impl<const IN: usize, const OUT: usize, I, O> BrainTypePlugin<IN, OUT, I, O>
where
    I: BrainInput<IN> + Component + Default,
    O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default,
{
    pub fn new(brain: impl Brain<IN, OUT, I, O>) -> Self {
        Self {
            brain: Arc::new(brain),
            input_fillers: Mutex::new(Vec::new()),
            output_handlers: Mutex::new(Vec::new()),
            _phantom: PhantomData,
        }
    }

    /// Systems that run every frame **before** the brains are calculated.
    pub fn inputs<M, const N: usize>(mut self, systems: [impl IntoSystem<(), (), M>; N]) -> Self {
        self.input_fillers
            .get_mut()
            .expect("plugin systems mutex poisoned")
            .extend(
                systems
                    .into_iter()
                    .map(|system| Box::new(IntoSystem::into_system(system)) as BoxedSystem),
            );
        self
    }

    /// Systems that run every frame **after** the brains are calculated.
    pub fn outputs<M, const N: usize>(mut self, systems: [impl IntoSystem<(), (), M>; N]) -> Self {
        self.output_handlers
            .get_mut()
            .expect("plugin systems mutex poisoned")
            .extend(
                systems
                    .into_iter()
                    .map(|system| Box::new(IntoSystem::into_system(system)) as BoxedSystem),
            );
        self
    }

    fn brains_calculations(query: Query<(&I, &mut O, &BrainComponent<IN, OUT, I, O>)>) {
        for (input, mut output, brain) in query {
            *output = brain.0.think(input);
        }
    }
}

impl<const IN: usize, const OUT: usize, I, O> Plugin for BrainTypePlugin<IN, OUT, I, O>
where
    I: BrainInput<IN> + Component + Default,
    O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default,
{
    fn build(&self, app: &mut App) {
        app.insert_resource(BrainAsset(self.brain.clone()));

        let inputs = std::mem::take(
            &mut *self
                .input_fillers
                .lock()
                .expect("plugin systems mutex poisoned"),
        );
        let outputs = std::mem::take(
            &mut *self
                .output_handlers
                .lock()
                .expect("plugin systems mutex poisoned"),
        );
    
        for filler in inputs {
            app.add_systems(FixedUpdate, filler.before(Self::brains_calculations));
        }
        app.add_systems(FixedUpdate, Self::brains_calculations);
        for handler in outputs {
            app.add_systems(FixedUpdate, handler.after(Self::brains_calculations));
        }
    }
}

pub trait BrainCommandsExt {
    /// Spawns an entity with its own brain instance (wrapped in an `Arc` internally).
    fn owned_brain<const IN: usize, const OUT: usize, I, O>(
        &mut self,
        brain: impl Brain<IN, OUT, I, O>,
    ) -> EntityCommands<'_>
    where
        I: BrainInput<IN> + Component + Default,
        O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default;

    /// Spawns an entity that shares the brain from a [`BrainAsset`] resource.
    fn shared_brain<const IN: usize, const OUT: usize, I, O>(
        &mut self,
        asset: &BrainAsset<IN, OUT, I, O>,
    ) -> EntityCommands<'_>
    where
        I: BrainInput<IN> + Component + Default,
        O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default;
}

impl BrainCommandsExt for Commands<'_, '_> {
    fn owned_brain<const IN: usize, const OUT: usize, I, O>(
        &mut self,
        brain: impl Brain<IN, OUT, I, O>,
    ) -> EntityCommands<'_>
    where
        I: BrainInput<IN> + Component + Default,
        O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default,
    {
        self.spawn((I::default(), O::default(), BrainComponent(Arc::new(brain))))
    }

    fn shared_brain<const IN: usize, const OUT: usize, I, O>(
        &mut self,
        asset: &BrainAsset<IN, OUT, I, O>,
    ) -> EntityCommands<'_>
    where
        I: BrainInput<IN> + Component + Default,
        O: BrainOutput<OUT> + Component<Mutability = Mutable> + Default,
    {
        self.spawn((I::default(), O::default(), BrainComponent(asset.0.clone())))
    }
}
