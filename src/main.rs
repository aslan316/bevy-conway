use bevy::{
    color::palettes::css::WHITE,
    prelude::*,
    window::{PrimaryWindow, WindowLevel},
};

// When first initializing the window it is set to a different width/height
// than set in the main() function, so these are provided to circumvent that
const WINDOW_HEIGHT: f32 = 600.0;
const WINDOW_WIDTH: f32 = 800.0;
const LENGTH_TO_LEFT_EDGE: f32 = WINDOW_WIDTH / 2.0;
const LENGTH_TO_BOTTOM_EDGE: f32 = WINDOW_HEIGHT / 2.0;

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
        .init_resource::<CellSize>()
        .init_resource::<GameBoard>()
        .init_state::<GameState>()
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                ((parse_click, refresh_cells).chain()).run_if(in_state(GameState::Placing)),
                ((calculate_next_frame, display_frame).chain())
                    .run_if(in_state(GameState::Running)),
                (parse_keyboard_input, redraw_borders).chain(),
            ),
        )
        .run();
}

fn setup(mut commands: Commands, cell_size: Res<CellSize>) {
    commands.spawn(Camera2d);

    for i in 1..50 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.2, 0.2, 0.2, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(i as f32 * cell_size.0 - LENGTH_TO_LEFT_EDGE, 0.0, 0.0),
                scale: Vec3::new(1.0, WINDOW_HEIGHT, 1.0),
                ..Default::default()
            },
            Border,
        ));
    }

    let mut row_height = WINDOW_HEIGHT / 2.0;
    while row_height > WINDOW_HEIGHT / -2.0 {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.2, 0.2, 0.2, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(0.0, row_height, 0.0),
                scale: Vec3::new(WINDOW_WIDTH, 1.0, 1.0),
                ..Default::default()
            },
            Border,
        ));
        row_height -= cell_size.0;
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

#[derive(Component)]
struct Border;

#[derive(Resource)]
struct GameBoard(Vec<Vec<u8>>, Vec<Vec<u8>>);

#[derive(Resource)]
struct CellSize(f32);

impl Default for GameBoard {
    fn default() -> Self {
        let initial_state = vec![vec![0; 42]; 32];
        GameBoard(initial_state.clone(), initial_state)
    }
}

impl Default for CellSize {
    fn default() -> Self {
        CellSize(20.0)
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
    cell_size: Res<CellSize>,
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
        let press_coordinate = calculate_coordinate(&coords, &cell_size);
        game_board.0[press_coordinate.0][press_coordinate.1] =
            if game_board.0[press_coordinate.0][press_coordinate.1] == 1 {
                0
            } else {
                1
            };

        let square_coordinates = reverse_coordinate_calculation(&press_coordinate, &cell_size);
        commands.spawn((
            Sprite::from_color(WHITE, Vec2::ONE),
            Transform {
                translation: Vec3::new(square_coordinates.0, square_coordinates.1, 1.0),
                scale: Vec3::new(cell_size.0 - 1.0, cell_size.0 - 1.0, 1.0),
                ..Default::default()
            },
            Cell(press_coordinate.0, press_coordinate.1),
        ));
    }
}

fn redraw_borders(
    mut commands: Commands,
    cell_size: Res<CellSize>,
    borders: Query<Entity, With<Border>>,
    game_board: ResMut<GameBoard>,
) {
    if !cell_size.is_changed() {
        return;
    }

    for entity in borders.iter() {
        commands.entity(entity).despawn();
    }

    let number_of_cells_x = (WINDOW_WIDTH / cell_size.0).floor() as i32;
    let number_of_cells_y = (WINDOW_HEIGHT / cell_size.0).floor() as i32;
    for i in 0..=number_of_cells_x {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.2, 0.2, 0.2, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(i as f32 * cell_size.0 - LENGTH_TO_LEFT_EDGE, 0.0, 0.0),
                scale: Vec3::new(1.0, WINDOW_HEIGHT, 1.0),
                ..Default::default()
            },
            Border,
        ));
    }

    for j in 0..=number_of_cells_y {
        commands.spawn((
            Sprite::from_color(Color::srgba(0.2, 0.2, 0.2, 1.0), Vec2::ONE),
            Transform {
                translation: Vec3::new(0.0, j as f32 * cell_size.0 - LENGTH_TO_BOTTOM_EDGE, 0.0),
                scale: Vec3::new(WINDOW_WIDTH, 1.0, 1.0),
                ..Default::default()
            },
            Border,
        ));
    }

    refresh_game_board(game_board, &cell_size);
}

fn refresh_game_board(mut game_board: ResMut<GameBoard>, cell_size: &CellSize) {
    let number_of_cells_x = (WINDOW_WIDTH / cell_size.0).floor() as i32;
    let number_of_cells_y = (WINDOW_HEIGHT / cell_size.0).floor() as i32;

    game_board.0 = vec![vec![0; number_of_cells_x as usize + 2]; number_of_cells_y as usize + 2]; //allows for padding
    game_board.1 = game_board.0.clone();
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

fn calculate_coordinate(coords: &CursorCoords, cell_size: &Res<CellSize>) -> (usize, usize) {
    let normalized_coords = Vec2 {
        x: coords.0.x + WINDOW_WIDTH / 2.0,
        y: coords.0.y + WINDOW_HEIGHT / 2.0,
    };
    (
        (normalized_coords.y / cell_size.0).floor() as usize,
        (normalized_coords.x / cell_size.0).floor() as usize,
    )
}

fn reverse_coordinate_calculation(
    coords: &(usize, usize),
    cell_size: &Res<CellSize>,
) -> (f32, f32) {
    let intermediary = (
        coords.0 as f32 * cell_size.0 + cell_size.0 / 2.0,
        coords.1 as f32 * cell_size.0 + cell_size.0 / 2.0,
    );

    (
        intermediary.1 - WINDOW_WIDTH / 2.0,
        intermediary.0 - WINDOW_HEIGHT / 2.0,
    )
}

fn parse_keyboard_input(
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut cell_size: ResMut<CellSize>,
    cells: Query<Entity, With<Cell>>,
    game_board: ResMut<GameBoard>,
    mut commands: Commands,
) {
    if keys.just_pressed(KeyCode::Space) {
        match state.get() {
            GameState::Placing => next_state.set(GameState::Running),
            GameState::Running => next_state.set(GameState::Placing),
        }
    }

    if keys.pressed(KeyCode::KeyA) {
        cell_size.0 -= 0.1;
    }

    if keys.pressed(KeyCode::KeyD) {
        cell_size.0 += 0.1;
    }

    if keys.just_pressed(KeyCode::KeyR) {
        for cell in cells.iter() {
            commands.entity(cell).despawn();
        }

        refresh_game_board(game_board, cell_size.as_ref());
    }
}

// RUNNING FUNCTIONS
fn calculate_next_frame(mut game_board: ResMut<GameBoard>) {
    for row in 1..(game_board.0.len() - 1) {
        for col in 1..(game_board.0[row].len() - 1) {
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
    cell_size: Res<CellSize>,
) {
    let number_of_cells_x = (WINDOW_WIDTH / cell_size.0).floor();
    let number_of_cells_y = (WINDOW_HEIGHT / cell_size.0).floor();
    let mut swap = vec![vec![0; number_of_cells_x as usize + 2]; number_of_cells_y as usize + 2];
    std::mem::swap(&mut game_board.1, &mut swap);
    std::mem::swap(&mut game_board.0, &mut swap);

    for (cell, _) in on_cells {
        commands.entity(cell).despawn();
    }

    for row in 1..(game_board.0.len() - 1) {
        for col in 1..(game_board.0[row].len() - 1) {
            if game_board.0[row][col] == 1 {
                let square_coordinates = reverse_coordinate_calculation(&(row, col), &cell_size);
                commands.spawn((
                    Sprite::from_color(WHITE, Vec2::ONE),
                    Transform {
                        translation: Vec3::new(square_coordinates.0, square_coordinates.1, 1.0),
                        scale: Vec3::new(cell_size.0 - 1.0, cell_size.0 - 1.0, 1.0),
                        ..Default::default()
                    },
                    Cell(row, col),
                ));
            }
        }
    }
}
