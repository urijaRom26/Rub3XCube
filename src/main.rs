use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut asset: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
//    world: &mut World,
)
{
    //Spawn the camera
   commands.spawn((
    Camera3d::default(),
    Transform::from_xyz(0.0, 0.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y)
   ));
   //Display text
 /*   world.spawn((
        Text::new("Cube"),
        TextLayout::justify(Justify::Center)
    )); */
    //Spawn a cube
    commands.spawn((
        Mesh3d(asset.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(255.0, 0.0, 0.0),
            ..Default::default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

}

