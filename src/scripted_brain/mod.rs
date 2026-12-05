use crate::common::{Brain, BrainSpec};

pub struct ScriptedBrain<F> {
    calculation: F,
}

impl<F> ScriptedBrain<F> {
    pub fn new(calculation: F) -> Self {
        ScriptedBrain { calculation }
    }
}

impl<S, F> Brain<S> for ScriptedBrain<F>
where
    S: BrainSpec,
    F: Fn(&S::Input) -> S::Output + Send + Sync + 'static,
{
    fn think(&self, input: &S::Input) -> S::Output {
        (self.calculation)(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::prelude::*;
    use crate::common::{BrainInput, BrainOutput};

    struct PlayerBrain;
    impl BrainSpec for PlayerBrain {
        type Input = TestInput;
        type Output = TestOutput;
    }

    #[derive(Component, Default)]
    struct TestInput {
        value: f32,
    }

    impl BrainInput for TestInput {}

    #[derive(Debug, PartialEq, Component, Default)]
    struct TestOutput {
        doubled: f32,
    }

    impl BrainOutput for TestOutput {}

    #[test]
    fn think_returns_closure_result() {
        let brain = ScriptedBrain::new(|input: &TestInput| TestOutput {
            doubled: input.value * 2.0,
        });

        let output = Brain::<PlayerBrain>::think(&brain, &TestInput { value: 21.0 });

        assert_eq!(TestOutput { doubled: 42.0 }, output);
    }

    #[test]
    fn think_can_be_called_multiple_times() {
        let brain = ScriptedBrain::new(|input: &TestInput| TestOutput {
            doubled: input.value + 1.0,
        });

        assert_eq!(
            1.0,
            Brain::<PlayerBrain>::think(&brain, &TestInput { value: 0.0 }).doubled
        );
        assert_eq!(
            2.0,
            Brain::<PlayerBrain>::think(&brain, &TestInput { value: 1.0 }).doubled
        );
    }

    #[test]
    fn think_uses_latest_input() {
        let brain = ScriptedBrain::new(|input: &TestInput| TestOutput {
            doubled: input.value,
        });

        let first = Brain::<PlayerBrain>::think(&brain, &TestInput { value: 1.0 });
        let second = Brain::<PlayerBrain>::think(&brain, &TestInput { value: 9.0 });

        assert_eq!(1.0, first.doubled);
        assert_eq!(9.0, second.doubled);
    }
}
