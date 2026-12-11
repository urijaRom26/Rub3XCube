use bevy::prelude::*;


fn main() {
    App::new()
        .add_systems(Startup, add_people)
        .add_systems(Update, (hello_world, greet_people))
        .run();
}


fn hello_world() {
    println!("hello world");
}


#[derive(Component)]
struct Name(String);


#[derive(Component)]
struct Person;


fn add_people(
    mut commands: Commands
)
{
    commands.spawn((Person, Name("Elaina Proctor".to_string())));
    commands.spawn((Person, Name("Renzo Hume".to_string())));
    commands.spawn((Person, Name("Urija Rom".to_string())));
}

fn greet_people(
    query: Query<&Name, With<Person>>
)
{
    for name in &query {
        println!("hello {}!", name.0);
    }
}
