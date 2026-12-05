use std::marker::PhantomData;

use crate::common::{Brain, BrainSpec};

#[cfg(feature = "scripted")]
pub struct ScriptedBrain<S, F>
where
    S: BrainSpec,
    F: Fn(&S::Input) -> S::Output + Send + Sync + 'static,
{
    calculation: F,
    _marker: PhantomData<fn(&S::Input) -> S::Output>,
}

#[cfg(feature = "scripted")]
impl<S, F> ScriptedBrain<S, F>
where
    S: BrainSpec,
    F: Fn(&S::Input) -> S::Output + Send + Sync + 'static,
{
    pub fn create(calculation: F) -> Self {
        ScriptedBrain {
            calculation,
            _marker: PhantomData,
        }
    }
}

#[cfg(feature = "scripted")]
impl<S, F> Brain<S> for ScriptedBrain<S, F>
where
    S: BrainSpec,
    F: Fn(&S::Input) -> S::Output + Send + Sync + 'static,
{
    fn think(&self, input: &S::Input) -> S::Output {
        (self.calculation)(input)
    }
}

#[cfg(test)]
#[cfg(feature = "scripted")]
mod tests {
    use super::*;
    use crate::common::{BrainInput, BrainOutput};

    struct PlayerBrain;
    impl BrainSpec for PlayerBrain {
        type Input = TestInput;
        type Output = TestOutput;
    }

    #[derive(bevy::prelude::Component)]
    struct TestInput {
        value: f32,
    }

    impl BrainInput for TestInput {}

    #[derive(Debug, PartialEq, bevy::prelude::Component)]
    struct TestOutput {
        doubled: f32,
    }

    impl BrainOutput for TestOutput {}

    #[test]
    fn think_returns_closure_result() {
        let brain = ScriptedBrain::<PlayerBrain, _>::create(|input: &TestInput| TestOutput {
            doubled: input.value * 2.0,
        });

        let output = brain.think(&TestInput { value: 21.0 });

        assert_eq!(TestOutput { doubled: 42.0 }, output);
    }

    #[test]
    fn think_can_be_called_multiple_times() {
        let brain: ScriptedBrain<PlayerBrain, _> = ScriptedBrain::create(|input: &TestInput| TestOutput {
            doubled: input.value + 1.0,
        });

        assert_eq!(1.0, brain.think(&TestInput { value: 0.0 }).doubled);
        assert_eq!(2.0, brain.think(&TestInput { value: 1.0 }).doubled);
    }

    #[test]
    fn think_uses_latest_input() {
        let brain: ScriptedBrain<PlayerBrain, _> = ScriptedBrain::create(|input: &TestInput| TestOutput {
            doubled: input.value,
        });

        let first = brain.think(&TestInput { value: 1.0 });
        let second = brain.think(&TestInput { value: 9.0 });

        assert_eq!(1.0, first.doubled);
        assert_eq!(9.0, second.doubled);
    }
}
