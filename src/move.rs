use bevy::{prelude::*};

mod variables;

pub struct MoveCubePlugin;


impl Plugin for MoveCubePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_cube);
    }
}

fn move_cube(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Transform, With<Mesh3d>>,
    time: Res<Time>
) {
    for mut transform in query.iter_mut() {
        if keyboard_input.pressed(KeyCode::KeyR) {
            transform.rotate(Quat::from_rotation_y(time.delta_secs() * variables::ROTATION_SPEED));
        }
    }
}