use bevy::prelude::*;
use bevy_brain::prelude::*;
use bevy_brain::scripted_brain::ScriptedBrain;

const WEAPON_RANGE: f32 = 0.5;

type PlayerBrain = BrainPlugin<3, 1, FighterSensors, FighterActions>;

fn main() {
    App::new()
        .add_systems(Startup, init)
        .add_systems(Update, fill_input.before(PlayerBrain::brains_calculations))
        .add_plugins(PlayerBrain::default())
        .add_systems(Update, print_output.after(PlayerBrain::brains_calculations))
        .run();
}

fn init(mut commands: Commands) {
    let brain = ScriptedBrain::create(ai_logic);

    commands.spawn((
        FighterSensors::default(),
        FighterActions::default(),
        BrainComponent::<3, 1, FighterSensors, FighterActions>(Box::new(brain)),
    ));
}

fn ai_logic(input: &FighterSensors) -> FighterActions {
    if input.dist_to_enemy > WEAPON_RANGE {
        return FighterActions { attack: false };
    }
    return FighterActions {
        attack: input.hp >= 60.0,
    };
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

impl BrainInput<3> for FighterSensors {}
impl BrainOutput<1> for FighterActions {}
