use bevy::prelude::*;

pub struct SetupPlugin;

impl Plugin for SetupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup);
    }
}


#[derive(Component)]
pub struct CubeF;

fn setup(
    mut commands: Commands,
    mut asset: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
)
{
    //Spawn the camera
   commands.spawn((
    Camera3d::default(),
    Transform::from_xyz(0.0, 0.0, 3.0).looking_at(Vec3::ZERO, Vec3::Y)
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
                radius: 2.0,
                color: Color::srgb(1.0, 1.0, 0.0),
                ..Default::default()
            },
            Transform::from_xyz(0.0, 0.0, 3.0)
        )
    );
    //Spawn a cube
    let cube_entity = commands.spawn((
        CubeF,
        Mesh3d(asset.add(Cuboid::default())),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.0, 0.0),
            ..Default::default()
        })),
        Transform::from_xyz(0.0, 0.0, 0.0),
    ));


    println!("Cube spawned with entity ID: {:?}", cube_entity.id());

}

