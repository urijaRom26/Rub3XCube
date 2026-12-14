use bevy::prelude::*;

mod setup;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, setup::SetupPlugin))
        .run();
}
