pub mod builder;
pub mod common;

#[cfg(feature = "scripted")]
pub mod scripted_brain;

#[cfg(feature = "neuro")]
pub mod neuro_brain;

pub mod prelude {
    pub use crate::builder::BrainTypePlugin;
    pub use crate::common::*;

    #[cfg(feature = "scripted")]
    pub use crate::scripted_brain::*;

    #[cfg(feature = "neuro")]
    pub use crate::neuro_brain::prelude::*;
}
