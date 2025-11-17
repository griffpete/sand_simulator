use bevy::prelude::*;
use bevy_rapier2d::prelude::*;

const SAND_SIZE: f32 = 5.0;

#[derive(Component)]
pub struct Sand {
    pub velocity: Vec2,
}

#[derive(Component)]
struct Wall;

#[derive(Component)]
enum WallType {
    Bottom,
    Left,
    Right,
    Top,
}

pub struct StartGame;
impl Plugin for StartGame {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_camera);
        app.add_systems(Update, (spawn_sand, update_walls));
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(RapierPhysicsPlugin::<NoUserData>::pixels_per_meter(100.0))
        .add_plugins(StartGame)
        .run();
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d::default());

    // Spawn walls with markers
    commands.spawn((
        Wall,
        WallType::Bottom,
        Transform::default(),
        Collider::cuboid(1.0, 10.0),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Wall,
        WallType::Left,
        Transform::default(),
        Collider::cuboid(10.0, 1.0),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Wall,
        WallType::Right,
        Transform::default(),
        Collider::cuboid(10.0, 1.0),
        RigidBody::Fixed,
    ));

    commands.spawn((
        Wall,
        WallType::Top,
        Transform::default(),
        Collider::cuboid(1.0, 10.0),
        RigidBody::Fixed,
    ));
}

fn update_walls(
    window_query: Query<&Window>,
    mut wall_query: Query<(&mut Transform, &mut Collider, &WallType), With<Wall>>,
) {
    let Ok(window) = window_query.single() else {
        return;
    };

    let width = window.width();
    let height = window.height();
    let half_width = width / 2.0;
    let half_height = height / 2.0;

    for (mut transform, mut collider, wall_type) in wall_query.iter_mut() {
        match wall_type {
            WallType::Bottom => {
                transform.translation = Vec3::new(0.0, -half_height, 0.0);
                *collider = Collider::cuboid(half_width, 10.0);
            }
            WallType::Left => {
                transform.translation = Vec3::new(-half_width, 0.0, 0.0);
                *collider = Collider::cuboid(10.0, half_height);
            }
            WallType::Right => {
                transform.translation = Vec3::new(half_width, 0.0, 0.0);
                *collider = Collider::cuboid(10.0, half_height);
            }
            WallType::Top => {
                transform.translation = Vec3::new(0.0, half_height, 0.0);
                *collider = Collider::cuboid(half_width, 10.0);
            }
        }
    }
}

fn spawn_sand(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    if mouse.pressed(MouseButton::Left) {
        let Ok(window) = window_query.single() else {
            return;
        };

        if let Some(cursor_pos) = window.cursor_position() {
            let Ok((camera, camera_transform)) = camera_query.single() else {
                return;
            };

            if let Ok(click_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) {
                let x = click_pos[0];
                let y = click_pos[1];
                commands.spawn((
                    Sand {
                        velocity: Vec2::ZERO,
                    },
                    Mesh2d(meshes.add(Circle::new(SAND_SIZE))),
                    MeshMaterial2d(materials.add(Color::srgb(0.76, 0.70, 0.5))),
                    Transform::from_xyz(x, y, 0.0),
                    RigidBody::Dynamic,
                    Collider::ball(SAND_SIZE),
                    Restitution::coefficient(0.3),
                    Friction::coefficient(0.5),
                ));
            }
        }
    }
}
