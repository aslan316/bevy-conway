use std::time::Duration;

use bevy::{
    color::palettes::css::WHITE,
    prelude::*,
    window::{PrimaryWindow, WindowLevel},
};

// When first initializing the window it is set to a different width/height
// than set in the main() function, so these are provided to circumvent that
const WINDOW_HEIGHT: f32 = 600.0;
const WINDOW_WIDTH: f32 = 800.0;
const NUMBER_OF_CELLS_X: i32 = 40;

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
        .init_state::<GameState>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                ((parse_click, refresh_cells, change_state).chain())
                    .run_if(in_state(GameState::Placing)),
                ((calculate_next_frame, display_frame).chain())
                    .run_if(in_state(GameState::Running)),
            ),
        )
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);
    commands.insert_resource(GameBoard::default());

    const LENGTH_TO_LEFT_EDGE: f32 = WINDOW_WIDTH / 2.0;
    let width_of_cells = (WINDOW_WIDTH / NUMBER_OF_CELLS_X as f32).floor();
    eprintln!("Width: {WINDOW_WIDTH}, Height: {WINDOW_HEIGHT}, Width of cells: {width_of_cells}");

    for i in 1..50 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.5, 0.5, 0.5, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(i as f32 * width_of_cells - LENGTH_TO_LEFT_EDGE, 0.0, 0.0),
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

#[derive(States, Debug, Clone, PartialEq, Eq, Hash, Default)]
enum GameState {
    #[default]
    Placing,
    Running,
}

#[derive(Resource, Default)]
struct CursorCoords(Vec2);

#[derive(Component)]
struct Cell(usize, usize);

#[derive(Resource)]
struct GameBoard(Vec<Vec<u8>>, Vec<Vec<u8>>);

impl Default for GameBoard {
    fn default() -> Self {
        let initial_state = vec![vec![0; 40]; 30];
        GameBoard(initial_state.clone(), initial_state)
    }
}

// PLACEMENT FUNCTIONS
fn parse_click(
    mut coords: ResMut<CursorCoords>,
    mut game_board: ResMut<GameBoard>,
    mut commands: Commands,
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

    if buttons.just_pressed(MouseButton::Left) {
        let press_coordinate = calculate_coordinate(&coords);
        game_board.0[press_coordinate.0][press_coordinate.1] =
            if game_board.0[press_coordinate.0][press_coordinate.1] == 1 {
                0
            } else {
                1
            };

        let square_coordinates = reverse_coordinate_calculation(&press_coordinate);
        commands.spawn((
            Sprite::from_color(WHITE, Vec2::ONE),
            Transform {
                translation: Vec3::new(square_coordinates.0, square_coordinates.1, 1.0),
                scale: Vec3::new(19.0, 19.0, 1.0),
                ..Default::default()
            },
            Cell(press_coordinate.0, press_coordinate.1),
        ));
    }
}

fn refresh_cells(
    mut commands: Commands,
    game_board: Res<GameBoard>,
    on_cells: Query<(Entity, &Cell)>,
) {
    for (entity, cell) in on_cells.iter() {
        if game_board.0[cell.0][cell.1] == 0 {
            commands.entity(entity).despawn();
        }
    }
}

fn calculate_coordinate(coords: &CursorCoords) -> (usize, usize) {
    let width_of_cells = (WINDOW_WIDTH / NUMBER_OF_CELLS_X as f32).floor();
    let normalized_coords = Vec2 {
        x: coords.0.x + WINDOW_WIDTH / 2.0,
        y: coords.0.y + WINDOW_HEIGHT / 2.0,
    };
    (
        (normalized_coords.y / width_of_cells).floor() as usize,
        (normalized_coords.x / width_of_cells).floor() as usize,
    )
}

fn reverse_coordinate_calculation(coords: &(usize, usize)) -> (f32, f32) {
    let width_of_cells = (WINDOW_WIDTH / NUMBER_OF_CELLS_X as f32).floor();
    let intermediary = (
        coords.0 as f32 * width_of_cells + width_of_cells / 2.0,
        coords.1 as f32 * width_of_cells + width_of_cells / 2.0,
    );

    (
        intermediary.1 - WINDOW_WIDTH / 2.0,
        intermediary.0 - WINDOW_HEIGHT / 2.0,
    )
}

fn change_state(mut commands: Commands, keys: Res<ButtonInput<KeyCode>>) {
    if keys.just_pressed(KeyCode::Space) {
        commands.set_state(GameState::Running);
    }
}

// RUNNING FUNCTIONS
fn calculate_next_frame(mut game_board: ResMut<GameBoard>) {
    for row in 0..game_board.0.len() {
        for col in 0..game_board.0[row].len() {
            let live_neighbors = game_board.0[row - 1][col - 1]
                + game_board.0[row - 1][col]
                + game_board.0[row - 1][col + 1]
                + game_board.0[row][col - 1]
                + game_board.0[row][col + 1]
                + game_board.0[row + 1][col - 1]
                + game_board.0[row + 1][col]
                + game_board.0[row + 1][col + 1];
            if (game_board.0[row][col] == 0 && live_neighbors == 3)
                || (game_board.0[row][col] == 1 && (live_neighbors == 2 || live_neighbors == 3))
            {
                game_board.1[row][col] = 1;
            } else {
                game_board.1[row][col] = 0;
            }
        }
    }
}

fn display_frame(
    mut commands: Commands,
    mut game_board: ResMut<GameBoard>,
    on_cells: Query<(Entity, &Cell)>,
) {
    let mut swap = vec![vec![0; 40]; 30];
    std::mem::swap(&mut game_board.1, &mut swap);
    std::mem::swap(&mut game_board.0, &mut swap);

    for (cell, _) in on_cells {
        commands.entity(cell).despawn();
    }

    for row in 0..game_board.0.len() {
        for col in 0..game_board.0[row].len() {
            if game_board.1[row][col] == 1 {
                let square_coordinates = reverse_coordinate_calculation(&(row, col));
                commands.spawn((
                    Sprite::from_color(WHITE, Vec2::ONE),
                    Transform {
                        translation: Vec3::new(square_coordinates.0, square_coordinates.1, 1.0),
                        scale: Vec3::new(19.0, 19.0, 1.0),
                        ..Default::default()
                    },
                    Cell(row, col),
                ));
            }
        }
    }
}
