//! Neural network brain (random weights) instead of scripted AI.
//!
//! Run: cargo run --features neuro --example neuro_ai

use bevy::prelude::*;
use bevy_brain::prelude::*;

const WEAPON_RANGE: f32 = 0.5;

const PLAYER_INPUTS: usize = 2;
const PLAYER_OUTPUTS: usize = 1;

struct PlayerSpec;

impl BrainSpec for PlayerSpec {
    type Input = FighterSensors;
    type Output = FighterActions;
}

fn main() {
    let mut app_builder = App::new();
    let app = app_builder
        .add_plugins(
            BrainTypePlugin::<PlayerSpec>::new()
                .add_input(fill_input)
                .add_output(print_output),
        )
        .add_systems(Startup, init);
    app.world_mut().run_schedule(Startup);
    app.world_mut().run_schedule(FixedUpdate);
}

fn init(mut commands: Commands, mut brain_storage: ResMut<BrainStorage<PlayerSpec>>) {
    let brain =
        NeuroBrainBuilder::<PLAYER_INPUTS, PLAYER_OUTPUTS>::new()
            .layer(16)
            .layer(16)
            .build()
            .expect("Neuro brain not build");
    let brain_id = brain_storage.add(brain);

    commands.spawn((
        FighterActions::default(),
        FighterSensors::default(),
        brain_id,
        Health(100),
    ));

    for _ in 0..3 {
        commands.spawn((
            FighterActions::default(),
            FighterSensors::default(),
            brain_id,
            Health(20),
        ));
    }
}

fn fill_input(query: Query<&mut FighterSensors>) {
    for mut inputs in query {
        *inputs = FighterSensors {
            hp: 70.0,
            dist_to_enemy: 0.2,
        };
    }
}

fn print_output(query: Query<&FighterActions>) {
    for actions in query {
        println!("Attack: {}", actions.attack)
    }
}

#[derive(Component, Default)]
struct FighterSensors {
    hp: f32,
    dist_to_enemy: f32,
}

#[derive(Debug, Component, Default)]
struct FighterActions {
    attack: bool,
}

#[derive(Component)]
struct Health(#[allow(dead_code)] u32);

impl BrainInput for FighterSensors {}
impl NeuroInput<PLAYER_INPUTS> for FighterSensors {
    fn fill(&self, input: &mut [Normalized; PLAYER_INPUTS]) {
        input[0] = (self.hp).to_unorm(100.0).into();
        input[1] = (self.dist_to_enemy).to_unorm(WEAPON_RANGE).into();
    }
}

impl BrainOutput for FighterActions {}
impl NeuroOutput<PLAYER_OUTPUTS> for FighterActions {
    fn apply(&mut self, output: &[f32; PLAYER_OUTPUTS]) {
        self.attack = sigmoid(output[0]) > 0.5;
    }
}
