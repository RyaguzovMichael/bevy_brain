pub mod builder;
pub mod common;
pub mod scripted_brain;

#[cfg(feature = "neuro")]
pub mod neuro_brain;

pub mod prelude {
    pub use crate::builder::{BrainCommandsExt, BrainTypePlugin};
    pub use crate::common::*;
    #[cfg(feature = "neuro")]
    pub use crate::neuro_brain::prelude::*;
}
