use bevy::prelude::*;

mod setup;
mod variables;
mod r#move;
fn main() {
    App::new()
        .add_plugins((DefaultPlugins, setup::SetupPlugin, r#move::MoveCubePlugin))
        .run();
}
