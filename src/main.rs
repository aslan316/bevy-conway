use bevy::{
    color::palettes::css::WHITE,
    prelude::*,
    text::cosmic_text::ttf_parser::RgbaColor,
    window::{PrimaryWindow, WindowLevel},
};

// When first initializing the window it is set to a different width/height
// than set in the main() function, so these are provided to circumvent that
const WINDOW_HEIGHT: f32 = 600.0;
const WINDOW_WIDTH: f32 = 800.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                window_level: WindowLevel::AlwaysOnTop,
                resizable: false,
                resize_constraints: WindowResizeConstraints {
                    min_width: WINDOW_WIDTH,
                    min_height: WINDOW_HEIGHT,
                    max_width: WINDOW_WIDTH,
                    max_height: WINDOW_HEIGHT,
                },
                ..Default::default()
            }),
            ..Default::default()
        }))
        .insert_resource(CursorCoords(Vec2 { x: 0.0, y: 0.0 }))
        .add_systems(Startup, setup)
        .add_systems(Update, (track_cursor).in_set(GameState::Placing))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    let left_edge = WINDOW_WIDTH / 2.0;
    const NUMBER_OF_CELLS: i32 = 40;
    let width_of_cells = (WINDOW_WIDTH / NUMBER_OF_CELLS as f32).floor();
    eprintln!("Width: {WINDOW_WIDTH}, Height: {WINDOW_HEIGHT}, Width of cells: {width_of_cells}");

    for i in 1..50 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.5, 0.5, 0.5, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(i as f32 * width_of_cells - left_edge, 0.0, 0.0),
                scale: Vec3::new(1.0, WINDOW_HEIGHT, 1.0),
                ..Default::default()
            },
        ));
    }

    let mut row_height = WINDOW_HEIGHT / 2.0;
    while row_height > WINDOW_HEIGHT / -2.0 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.5, 0.5, 0.5, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(0.0, row_height, 0.0),
                scale: Vec3::new(WINDOW_WIDTH, 1.0, 1.0),
                ..Default::default()
            },
        ));
        row_height -= width_of_cells;
    }
}

#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    Placing,
    Running,
}

#[derive(Resource, Default)]
struct CursorCoords(Vec2);

struct Cell {
    on: bool,
}

#[derive(Resource)]
struct GameBoard(Vec<Cell>);

fn track_cursor(
    mut coords: ResMut<CursorCoords>,
    q_window: Query<&Window, With<PrimaryWindow>>,
    q_camera: Query<(&Camera, &GlobalTransform)>,
    buttons: Res<ButtonInput<MouseButton>>,
) {
    let (camera, camera_transform) = q_camera.single().unwrap();

    let window = q_window.single().unwrap();

    if let Some(world_position) = window
        .cursor_position()
        .and_then(|cursor| camera.viewport_to_world(camera_transform, cursor).into())
        .map(|ray| ray.unwrap().origin.truncate())
    {
        coords.0 = world_position;
    }
}
