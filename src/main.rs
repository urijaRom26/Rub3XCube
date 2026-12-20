use bevy::prelude::*;

mod setup;
mod variables;
mod r#move;
fn main() {
    App::new()
        .add_plugins((DefaultPlugins, setup::SetupPlugin, r#move::MoveCubePlugin))
        .add_systems(Startup, spawn_cube)
        .run();
}



fn spawn_cube(
    asset_server: Res<AssetServer>,
    commands: Commands,
) {
    let cube_handle: Handle<WorldAsset> = asset_server.load("cube.glb");
    commands.spawn(
        WorldAssetRoot {
            asset: cube_handle,
            transform: Transform::from_xyz(0.0, 0.0, 0.0),
        }
    )
}