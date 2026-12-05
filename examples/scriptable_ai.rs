//! Neural network brain (random weights) instead of scripted AI.
//!
//! Run: cargo run --features scripted --example scriptable_ai

use bevy::prelude::*;
use bevy_brain::prelude::*;

const WEAPON_RANGE: f32 = 0.5;

struct PlayerSpec;

impl BrainSpec for PlayerSpec {
    type Input = FighterSensors;
    type Output = FighterActions;
}

fn main() {
    let mut binding = App::new();
    let app = binding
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
    let brain_id = brain_storage.add(ScriptedBrain::create(ai_logic));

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

fn ai_logic(input: &FighterSensors) -> FighterActions {
    if input.dist_to_enemy > WEAPON_RANGE {
        return FighterActions { attack: false };
    }
    FighterActions {
        attack: input.hp >= 60.0,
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
        println!("Is Attack: {}", actions.attack)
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
impl BrainOutput for FighterActions {}
