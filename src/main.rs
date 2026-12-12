use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, (setup, spawn_text).chain())
        .run();
}

fn setup(
    mut commands: Commands
)
{
   commands.spawn((
    Camera3d::default(),
    Transform::from_xyz(0.0, 0.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y)
   ));
}



fn spawn_text(world: &mut World) {
    world.spawn((
       Text::new("Cube"),
        TextLayout::justify(Justify::Center)
    ));
}