use bevy::prelude::*;
use bevy_brain::prelude::*;
use bevy_brain::scripted_brain::ScriptedBrain;

const WEAPON_RANGE: f32 = 0.5;

const PLAYER_INPUTS: usize = 2;
const PLAYER_OUTPUTS: usize = 1;
type PlayerBrain = BrainTypePlugin<PLAYER_INPUTS, PLAYER_OUTPUTS, FighterSensors, FighterActions>;
type PlayerBrainAsset = BrainAsset<PLAYER_INPUTS, PLAYER_OUTPUTS, FighterSensors, FighterActions>;

fn main() {
    let mut binding = App::new();
    let app = binding
        .add_plugins(
            PlayerBrain::new(ScriptedBrain::create(ai_logic))
                .inputs([fill_input])
                .outputs([print_output]),
        )
        .add_systems(Startup, init);
    app.world_mut().run_schedule(Startup);
    app.world_mut().run_schedule(FixedUpdate);
}

fn init(mut commands: Commands, brain: Res<PlayerBrainAsset>) {
    commands.shared_brain(&brain).insert(Health(100));

    for _ in 0..3 {
        commands.shared_brain(&brain).insert(Health(20));
    }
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

#[derive(Component)]
struct Health(#[allow(dead_code)] u32);

impl BrainInput<PLAYER_INPUTS> for FighterSensors {}
impl BrainOutput<PLAYER_OUTPUTS> for FighterActions {}
