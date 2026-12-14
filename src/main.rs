use bevy::prelude::*;

mod hello;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, hello::HelloPlugin))
        .add_systems(Startup, setup)
        .run();
}

fn setup(
    mut commands: Commands,
    mut asset: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
)
{
    //Spawn the camera
   commands.spawn((
    Camera3d::default(),
    Transform::from_xyz(3.0, 3.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y)
   ));
   //Display text
    commands.spawn((
        Text::new("Cube"),
        TextLayout::justify(Justify::Center)
    )); 
    //Spawn a light
    commands.spawn(
        (
            PointLight {
                intensity: 3000.0,
                range: 100.0,
                radius: 0.5,
                color: Color::srgb(1.0, 1.0, 0.0),
                ..Default::default()
            },
            Transform::from_xyz(0.0, 0.0, 3.0)
        )
    );
    //Spawn a cube
    commands.spawn((
        Mesh3d(asset.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.0, 0.0),
            ..Default::default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));

}

