use std::marker::PhantomData;
use std::sync::Mutex;

use bevy::ecs::system::{IntoSystem, System};
use bevy::prelude::*;

use crate::common::{BrainId, BrainSpec, BrainStorage};

type BoxedSystem = Box<dyn System<In = (), Out = ()>>;

/// System set that contains the brain calculation loop for one brain type.
/// Use it to order your own systems relative to the brain calculations.
pub struct BrainCalculationSet<S: BrainSpec>(PhantomData<fn() -> S>);

// Manual impls: derived ones would add `S: Clone`/`Eq`/... bounds,
// but `BrainSpec` does not require those.
impl<S: BrainSpec> Clone for BrainCalculationSet<S> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<S: BrainSpec> Copy for BrainCalculationSet<S> {}
impl<S: BrainSpec> PartialEq for BrainCalculationSet<S> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl<S: BrainSpec> Eq for BrainCalculationSet<S> {}
impl<S: BrainSpec> std::hash::Hash for BrainCalculationSet<S> {
    fn hash<H: std::hash::Hasher>(&self, _: &mut H) {}
}
impl<S: BrainSpec> std::fmt::Debug for BrainCalculationSet<S> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("BrainCalculationSet")
    }
}
impl<S: BrainSpec> Default for BrainCalculationSet<S> {
    fn default() -> Self {
        Self(PhantomData)
    }
}
impl<S: BrainSpec> SystemSet for BrainCalculationSet<S> {
    fn dyn_clone(&self) -> Box<dyn SystemSet> {
        Box::new(*self)
    }
}

/// Registers all the runtime wiring for one brain type: the shared [`BrainAsset`]
/// resource, input fillers, the brain calculation loop and output handlers.
///
/// Subscribe [`BrainAsset`] to the shared brain and spawn entities through
/// [`BrainCommandsExt::shared_brain`].
pub struct BrainTypePlugin<S: BrainSpec> {
    // `Plugin::build` takes `&self`, so systems are stashed behind a Mutex
    // to be moved out when the app is built.
    input_fillers: Mutex<Vec<BoxedSystem>>,
    output_handlers: Mutex<Vec<BoxedSystem>>,
    _phantom: PhantomData<fn() -> S>,
}

impl<S: BrainSpec> Default for BrainTypePlugin<S> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S: BrainSpec> BrainTypePlugin<S> {
    pub fn new() -> Self {
        Self {
            input_fillers: Mutex::new(Vec::new()),
            output_handlers: Mutex::new(Vec::new()),
            _phantom: PhantomData,
        }
    }

    /// Systems that run every frame **before** the brains are calculated.
    pub fn add_input<M>(mut self, system: impl IntoSystem<(), (), M>) -> Self {
        self.input_fillers
            .get_mut()
            .expect("plugin systems mutex poisoned")
            .push(Box::new(IntoSystem::into_system(system)));
        self
    }

    /// Systems that run every frame **after** the brains are calculated.
    pub fn add_output<M>(mut self, system: impl IntoSystem<(), (), M>) -> Self {
        self.output_handlers
            .get_mut()
            .expect("plugin systems mutex poisoned")
            .push(Box::new(IntoSystem::into_system(system)));
        self
    }

    fn brains_calculations(
        query: Query<(Entity, &S::Input, &mut S::Output, &BrainId<S>)>,
        storage: Res<BrainStorage<S>>,
    ) {
        for (entity, input, mut output, brain_id) in query {
            if let Some(brain) = storage.find(*brain_id) {
                *output = brain.think(input);
            } else {
                debug_assert!(false, "Not found brain for entity: {:?}", entity);
            }
        }
    }
}

impl<S: BrainSpec> Plugin for BrainTypePlugin<S> {
    fn build(&self, app: &mut App) {
        app.insert_resource(BrainStorage::<S>::new());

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
            app.add_systems(
                FixedUpdate,
                filler.before(BrainCalculationSet::<S>::default()),
            );
        }
        app.add_systems(
            FixedUpdate,
            Self::brains_calculations.in_set(BrainCalculationSet::<S>::default()),
        );
        for handler in outputs {
            app.add_systems(
                FixedUpdate,
                handler.after(BrainCalculationSet::<S>::default()),
            );
        }
    }
}
