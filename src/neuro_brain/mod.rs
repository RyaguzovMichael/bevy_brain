mod activations;
mod brain;
mod builder;
mod error;
mod scalars;

pub mod prelude {
    pub use super::activations::*;
    pub use super::brain::{NeuroBrain, NeuroBrainWeights, NeuroInput, NeuroOutput};
    pub use super::builder::NeuroBrainBuilder;
    pub use super::error::NeuroBrainError;
    pub use super::scalars::{F32NormExt, Normalized, SNorm, UNorm};
}

#[cfg(test)]
mod tests {
    use super::prelude::*;
    use crate::common::{Brain, BrainInput, BrainOutput, BrainSpec};
    use bevy::prelude::*;

    struct PlayerBrain;
    impl BrainSpec for PlayerBrain {
        type Input = TestInput;
        type Output = TestOutput;
    }

    #[derive(Default, Component)]
    struct TestInput;

    impl BrainInput for TestInput {}
    impl NeuroInput<1> for TestInput {
        fn fill(&self, input: &mut [Normalized; 1]) {
            input[0] = 0.5.to_unorm(1.0).into();
        }
    }

    #[derive(Default, Debug, PartialEq, Component)]
    struct TestOutput {
        value: f32,
    }

    impl BrainOutput for TestOutput {}
    impl NeuroOutput<1> for TestOutput {
        fn apply(&mut self, output: &[f32; 1]) {
            self.value = output[0];
        }
    }

    fn think(brain: &NeuroBrain<1, 1>, input: &TestInput) -> TestOutput {
        Brain::<PlayerBrain>::think(brain, input)
    }

    fn temp_path(name: &str) -> std::path::PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static COUNTER: AtomicUsize = AtomicUsize::new(0);
        let unique = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!(
            "bevy_brain_neuro_{name}_{}_{unique}.mpk",
            std::process::id()
        ))
    }

    #[test]
    fn seeded_brain_is_reproducible() {
        let build = || {
            NeuroBrainBuilder::<1, 1>::new()
                .layer(8)
                .seed(42)
                .build()
                .unwrap()
        };
        let a = think(&build(), &TestInput);
        let b = think(&build(), &TestInput);
        assert_eq!(a, b);
    }

    #[test]
    fn weights_roundtrip_through_file() {
        let path = temp_path("weights");

        let reference = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(42)
            .build()
            .unwrap();
        reference.weights().save(&path).unwrap();

        let loaded = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .weights(NeuroBrainWeights::from_file(&path).unwrap())
            .build()
            .unwrap();

        std::fs::remove_file(&path).ok();

        assert_eq!(think(&reference, &TestInput), think(&loaded, &TestInput));
    }

    #[test]
    fn weights_roundtrip_through_memory_and_save() {
        let reference = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(42)
            .build()
            .unwrap();

        let weights = reference.weights();
        let from_memory = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .weights(weights.clone())
            .build()
            .unwrap();
        assert_eq!(
            think(&reference, &TestInput),
            think(&from_memory, &TestInput)
        );

        let path = temp_path("save");
        weights.save(&path).unwrap();

        let from_file = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .weights(NeuroBrainWeights::from_file(&path).unwrap())
            .build()
            .unwrap();
        std::fs::remove_file(&path).ok();
        assert_eq!(think(&reference, &TestInput), think(&from_file, &TestInput));
    }

    #[test]
    fn into_weights_roundtrip() {
        let reference = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(42)
            .build()
            .unwrap();

        let expected = think(&reference, &TestInput);
        let weights = reference.into_weights();
        let rebuilt = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .weights(weights)
            .build()
            .unwrap();
        assert_eq!(think(&rebuilt, &TestInput), expected);
    }

    #[test]
    fn seeds_apply_at_build_time_not_first_think() {
        // Build both brains first, then call think: the seed must be
        // fixed at build time, not at the first forward pass.
        let a = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(1)
            .build()
            .unwrap();
        let b = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(2)
            .build()
            .unwrap();
        let a_again = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .seed(1)
            .build()
            .unwrap();

        assert_eq!(think(&a, &TestInput), think(&a_again, &TestInput));
        assert_ne!(think(&a, &TestInput), think(&b, &TestInput));
    }

    #[test]
    fn from_file_on_missing_file_fails() {
        let missing = std::env::temp_dir().join("bevy_brain_neuro_definitely_missing.mpk");
        assert!(NeuroBrainWeights::from_file(&missing).is_err());
    }

    #[test]
    fn from_bytes_on_garbage_fails() {
        assert!(NeuroBrainWeights::from_bytes(vec![0, 1, 2, 3, 4, 5]).is_err());
    }

    #[test]
    fn loading_record_with_mismatched_architecture_fails() {
        let wide = NeuroBrainBuilder::<1, 1>::new()
            .layer(16)
            .seed(42)
            .build()
            .unwrap();
        let weights = wide.weights();

        let mismatched = NeuroBrainBuilder::<1, 1>::new()
            .layer(8)
            .weights(weights)
            .build();
        assert!(mismatched.is_err());
    }

    #[test]
    fn zero_hidden_layer_is_rejected() {
        let result = NeuroBrainBuilder::<1, 1>::new().layer(0).build();
        assert!(result.is_err());
    }
}
