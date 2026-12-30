//! Host-owned rules for the custom-drawn Tetris canvas.

pub const WIDTH: usize = 10;
pub const HEIGHT: usize = 20;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

impl Piece {
    pub const ALL: [Piece; 7] = [
        Piece::I,
        Piece::O,
        Piece::T,
        Piece::S,
        Piece::Z,
        Piece::J,
        Piece::L,
    ];

    fn index(self) -> usize {
        match self {
            Piece::I => 0,
            Piece::O => 1,
            Piece::T => 2,
            Piece::S => 3,
            Piece::Z => 4,
            Piece::J => 5,
            Piece::L => 6,
        }
    }

    pub fn value(self) -> u8 {
        self.index() as u8 + 1
    }

    fn base_cells(self) -> [(i8, i8); 4] {
        const SHAPES: [[(i8, i8); 4]; 7] = [
            [(0, 1), (1, 1), (2, 1), (3, 1)], // I
            [(0, 0), (1, 0), (0, 1), (1, 1)], // O
            [(1, 0), (0, 1), (1, 1), (2, 1)], // T
            [(1, 0), (2, 0), (0, 1), (1, 1)], // S
            [(0, 0), (1, 0), (1, 1), (2, 1)], // Z
            [(0, 0), (0, 1), (1, 1), (2, 1)], // J
            [(2, 0), (0, 1), (1, 1), (2, 1)], // L
        ];
        SHAPES[self.index()]
    }

    pub fn cells(self, rotation: u8) -> [(i8, i8); 4] {
        let mut cells = self.base_cells();
        if self == Piece::O {
            return cells;
        }
        let side = if self == Piece::I { 3 } else { 2 };
        for _ in 0..(rotation % 4) {
            for (x, y) in cells.iter_mut() {
                let (old_x, old_y) = (*x, *y);
                *x = side - old_y;
                *y = old_x;
            }
        }
        cells
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Ready,
    Playing,
    Paused,
    GameOver,
}

/// Map a touch on the playing board to a move. The lower two rows are the
/// drop zone and take precedence over the side columns.
pub fn tap_action(column: i32, row: i32) -> Action {
    if row >= HEIGHT as i32 - 2 {
        Action::HardDrop
    } else if column < 2 {
        Action::Left
    } else if column >= WIDTH as i32 - 2 {
        Action::Right
    } else {
        Action::Rotate
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Left,
    Right,
    Rotate,
    SoftDrop,
    HardDrop,
    Pause,
    Primary,
    Restart,
}

#[derive(Clone)]
pub struct Game {
    pub board: [[u8; WIDTH]; HEIGHT],
    pub piece: Option<Piece>,
    pub rotation: u8,
    pub px: i32,
    pub py: i32,
    pub score: u64,
    pub lines: u32,
    pub level: u32,
    pub state: State,
    pub help_open: bool,
    rng: u64,
    drop_elapsed_ms: f32,
}

impl Game {
    pub fn new(seed: u64) -> Self {
        Self {
            board: [[0; WIDTH]; HEIGHT],
            piece: None,
            rotation: 0,
            px: 3,
            py: 0,
            score: 0,
            lines: 0,
            level: 1,
            state: State::Ready,
            help_open: false,
            rng: if seed == 0 {
                0x9E37_79B9_7F4A_7C15
            } else {
                seed
            },
            drop_elapsed_ms: 0.0,
        }
    }

    fn next_piece(&mut self) -> Piece {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        Piece::ALL[(self.rng % 7) as usize]
    }

    pub fn start(&mut self) {
        self.board = [[0; WIDTH]; HEIGHT];
        self.piece = None;
        self.rotation = 0;
        self.px = 3;
        self.py = 0;
        self.score = 0;
        self.lines = 0;
        self.level = 1;
        self.state = State::Playing;
        self.help_open = false;
        self.drop_elapsed_ms = 0.0;
        self.spawn();
    }

    fn spawn(&mut self) {
        let piece = self.next_piece();
        self.piece = Some(piece);
        self.rotation = 0;
        self.px = 3;
        self.py = 0;
        self.drop_elapsed_ms = 0.0;
        if self.collides(self.rotation, self.px, self.py) {
            self.piece = None;
            self.state = State::GameOver;
        }
    }

    pub fn collides(&self, rotation: u8, px: i32, py: i32) -> bool {
        let Some(piece) = self.piece else {
            return false;
        };
        for (dx, dy) in piece.cells(rotation) {
            let x = px + i32::from(dx);
            let y = py + i32::from(dy);
            if x < 0 || x >= WIDTH as i32 || y >= HEIGHT as i32 {
                return true;
            }
            if y >= 0 && self.board[y as usize][x as usize] != 0 {
                return true;
            }
        }
        false
    }

    pub fn active_cells(&self) -> Vec<(i32, i32, u8)> {
        let Some(piece) = self.piece else {
            return Vec::new();
        };
        piece
            .cells(self.rotation)
            .into_iter()
            .map(|(dx, dy)| {
                (
                    self.px + i32::from(dx),
                    self.py + i32::from(dy),
                    piece.value(),
                )
            })
            .collect()
    }

    pub fn ghost_y(&self) -> Option<i32> {
        let piece = self.piece?;
        let mut y = self.py;
        while !self.collides(self.rotation, self.px, y + 1) {
            y += 1;
        }
        let _ = piece;
        Some(y)
    }

    fn lock_piece(&mut self) {
        let Some(piece) = self.piece.take() else {
            return;
        };
        for (dx, dy) in piece.cells(self.rotation) {
            let x = self.px + i32::from(dx);
            let y = self.py + i32::from(dy);
            if y >= 0 && x >= 0 && x < WIDTH as i32 && y < HEIGHT as i32 {
                self.board[y as usize][x as usize] = piece.value();
            }
        }
        let mut cleared = 0u32;
        for row in &self.board {
            if row.iter().all(|cell| *cell != 0) {
                cleared += 1;
            }
        }
        if cleared > 0 {
            let mut next = [[0u8; WIDTH]; HEIGHT];
            let mut write = HEIGHT;
            for y in (0..HEIGHT).rev() {
                if self.board[y].iter().all(|cell| *cell != 0) {
                    continue;
                }
                write -= 1;
                next[write] = self.board[y];
            }
            self.board = next;
            self.lines += cleared;
            self.level = 1 + self.lines / 10;
            self.score += match cleared {
                1 => 100,
                2 => 300,
                3 => 500,
                _ => 800,
            } * u64::from(self.level);
        }
        self.drop_elapsed_ms = 0.0;
        self.spawn();
    }

    fn down(&mut self, award_soft_drop: bool) -> bool {
        if self.collides(self.rotation, self.px, self.py + 1) {
            self.lock_piece();
            return false;
        }
        self.py += 1;
        if award_soft_drop {
            self.score += 1;
        }
        true
    }

    fn drop_interval_ms(&self) -> f32 {
        (700 - self.level.saturating_sub(1).min(20) * 45).max(100) as f32
    }

    /// Advance automatic gravity. Returns true when anything changed.
    pub fn tick(&mut self, dt_ms: f32) -> bool {
        if self.state != State::Playing || self.help_open {
            return false;
        }
        let mut changed = false;
        self.drop_elapsed_ms += dt_ms.max(0.0);
        while self.state == State::Playing && self.drop_elapsed_ms >= self.drop_interval_ms() {
            self.drop_elapsed_ms -= self.drop_interval_ms();
            self.down(false);
            changed = true;
        }
        changed
    }

    pub fn input(&mut self, action: Action) {
        match action {
            Action::Restart => self.start(),
            Action::Primary => match self.state {
                State::Ready => self.start(),
                State::Paused => self.state = State::Playing,
                State::GameOver => self.start(),
                State::Playing => {}
            },
            Action::Pause => match self.state {
                State::Playing => self.state = State::Paused,
                State::Paused => self.state = State::Playing,
                _ => {}
            },
            _ if self.state != State::Playing => {}
            Action::Left => {
                if !self.collides(self.rotation, self.px - 1, self.py) {
                    self.px -= 1;
                }
            }
            Action::Right => {
                if !self.collides(self.rotation, self.px + 1, self.py) {
                    self.px += 1;
                }
            }
            Action::Rotate => self.rotate(),
            Action::SoftDrop => {
                self.down(true);
                self.drop_elapsed_ms = 0.0;
            }
            Action::HardDrop => {
                let mut distance = 0u64;
                while !self.collides(self.rotation, self.px, self.py + 1) {
                    self.py += 1;
                    distance += 1;
                }
                self.score += distance * 2;
                self.lock_piece();
            }
        }
    }

    fn rotate(&mut self) {
        let next = (self.rotation + 1) % 4;
        for (dx, dy) in [
            (0, 0),
            (-1, 0),
            (1, 0),
            (0, -1),
            (-2, 0),
            (2, 0),
            (-1, -1),
            (1, -1),
        ] {
            if !self.collides(next, self.px + dx, self.py + dy) {
                self.rotation = next;
                self.px += dx;
                self.py += dy;
                return;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_ready_and_a_new_game_spawns_four_cells() {
        let mut game = Game::new(1);
        assert_eq!(game.state, State::Ready);
        assert!(game.active_cells().is_empty());
        game.input(Action::Primary);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.active_cells().len(), 4);
    }

    #[test]
    fn rotation_keeps_all_piece_cells_in_their_box() {
        for piece in Piece::ALL {
            for rotation in 0..4 {
                for (x, y) in piece.cells(rotation) {
                    let side = if piece == Piece::I {
                        4
                    } else if piece == Piece::O {
                        2
                    } else {
                        3
                    };
                    assert!(
                        x >= 0 && x < side && y >= 0 && y < side,
                        "{piece:?} r{rotation} -> {x},{y}"
                    );
                }
            }
        }
    }

    #[test]
    fn hard_drop_locks_the_piece_and_scores_distance() {
        let mut game = Game::new(7);
        game.start();
        let old_value = game.piece.unwrap().value();
        game.input(Action::HardDrop);
        assert!(game.score > 0);
        assert!(game.board.iter().flatten().any(|cell| *cell == old_value));
        assert_eq!(
            game.board
                .iter()
                .flatten()
                .filter(|cell| **cell != 0)
                .count(),
            4
        );
        assert_eq!(game.state, State::Playing);
    }

    #[test]
    fn a_completed_row_clears_and_scores() {
        let mut game = Game::new(11);
        game.start();
        for x in 0..8 {
            game.board[HEIGHT - 1][x] = 1;
        }
        game.piece = Some(Piece::O);
        game.rotation = 0;
        game.px = 8;
        game.py = HEIGHT as i32 - 2;
        game.lock_piece();
        assert_eq!(game.lines, 1);
        assert_eq!(game.score, 100);
        assert_eq!(game.board[HEIGHT - 1][8], Piece::O.value());
    }

    #[test]
    fn tap_zones_map_to_move_rotate_and_drop() {
        assert_eq!(tap_action(0, 10), Action::Left);
        assert_eq!(tap_action(1, 10), Action::Left);
        assert_eq!(tap_action(8, 10), Action::Right);
        assert_eq!(tap_action(9, 10), Action::Right);
        assert_eq!(tap_action(5, 10), Action::Rotate);
        assert_eq!(tap_action(5, 18), Action::HardDrop);
        assert_eq!(tap_action(0, 19), Action::HardDrop);
    }

    #[test]
    fn pause_blocks_movement_until_resumed() {
        let mut game = Game::new(2);
        game.start();
        let px = game.px;
        game.input(Action::Pause);
        assert_eq!(game.state, State::Paused);
        game.tick(5000.0);
        game.input(Action::Left);
        assert_eq!(game.px, px);
        game.input(Action::Pause);
        game.input(Action::Left);
        assert_eq!(game.state, State::Playing);
        assert_eq!(game.px, px - 1);
    }
}
