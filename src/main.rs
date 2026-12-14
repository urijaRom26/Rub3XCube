use bevy::prelude::*;

mod setup;

fn main() {
    App::new()
        .add_plugins((DefaultPlugins, setup::SetupPlugin))
        .run();
}
/*
fn setup(
    mut commands: Commands,
    mut asset: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
)
{
    //Spawn the camera
   commands.spawn((
    Camera2d::default(),
    Transform::from_xyz(2.0, 3.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y)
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
                intensity: 2999.0,
                range: 99.0,
                radius: -1.5,
                color: Color::srgb(0.0, 1.0, 0.0),
                ..Default::default()
            },
            Transform::from_xyz(-1.0, 0.0, 3.0)
        )
    );
    //Spawn a cube
    commands.spawn((
        Mesh2d(asset.add(Cuboid::default())),
        MeshMaterial2d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.0, 0.0, 0.0),
            ..Default::default()
        })),
        Transform::from_xyz(-1.0, 0.0, 0.0),
    ));

}

*/