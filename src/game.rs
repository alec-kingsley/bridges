use std::time::Duration;

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect, Spacing},
    style::{Color, Style, Stylize},
    symbols::merge::MergeStrategy,
    widgets::{Block, Clear, Padding, Paragraph},
};
use terminal_games_sdk::terminput::{Event, KeyCode};

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
struct Point {
    x: usize,
    y: usize,
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
enum BoardEntry {
    Empty,
    Red,
    Blue,
}

const BOARD_SIZE: usize = 14;

#[derive(Debug)]
pub struct Game {
    board: [[BoardEntry; BOARD_SIZE]; BOARD_SIZE],
    cursor: Point,
    selected: Option<Point>,
    player: BoardEntry,
}

#[derive(Debug, PartialEq, Eq)]
enum Direction {
    Up,
    Down,
    Right,
    Left,
}

impl Game {
    pub fn new() -> Self {
        let mut board = [[BoardEntry::Empty; BOARD_SIZE]; BOARD_SIZE];
        board[BOARD_SIZE / 2][BOARD_SIZE / 2] = BoardEntry::Red;
        board[BOARD_SIZE / 2 - 1][BOARD_SIZE / 2] = BoardEntry::Red;
        board[BOARD_SIZE / 2][BOARD_SIZE / 2 - 1] = BoardEntry::Blue;
        board[BOARD_SIZE / 2 - 1][BOARD_SIZE / 2 - 1] = BoardEntry::Blue;
        Self {
            board: board,
            cursor: Point { x: 0, y: 0 },
            selected: None,
            player: BoardEntry::Red,
        }
    }

    fn move_cursor(&mut self, direction: Direction) {
        if let Some(selected) = self.selected {
            if selected == self.cursor {
                match direction {
                    Direction::Up => {
                        if self.cursor.y > 1 {
                            if self.board[self.cursor.y - 2][self.cursor.x] == BoardEntry::Empty {
                                self.cursor.y -= 2;
                            }
                        }
                    }
                    Direction::Down => {
                        if self.cursor.y < BOARD_SIZE - 1 {
                            if self.board[self.cursor.y + 2][self.cursor.x] == BoardEntry::Empty {
                                self.cursor.y += 2;
                            }
                        }
                    }
                    Direction::Right => {
                        if self.cursor.x < BOARD_SIZE - 1 {
                            if self.board[self.cursor.y][self.cursor.x + 2] == BoardEntry::Empty {
                                self.cursor.x += 2;
                            }
                        }
                    }
                    Direction::Left => {
                        if self.cursor.x > 1 {
                            if self.board[self.cursor.y][self.cursor.x - 2] == BoardEntry::Empty {
                                self.cursor.x -= 2;
                            }
                        }
                    }
                }
            } else {
                match direction {
                    Direction::Up => {
                        if self.cursor.y > selected.y {
                            self.cursor = selected
                        }
                    }
                    Direction::Down => {
                        if self.cursor.y < selected.y {
                            self.cursor = selected
                        }
                    }
                    Direction::Right => {
                        if self.cursor.x < selected.x {
                            self.cursor = selected
                        }
                    }
                    Direction::Left => {
                        if self.cursor.x > selected.x {
                            self.cursor = selected
                        }
                    }
                }
            }
        } else {
            match direction {
                Direction::Up => {
                    if self.cursor.y == 0 {
                        self.cursor.y = BOARD_SIZE - 1;
                    } else {
                        self.cursor.y -= 1;
                    }
                }
                Direction::Down => {
                    self.cursor.y += 1;
                    self.cursor.y %= BOARD_SIZE;
                }
                Direction::Right => {
                    self.cursor.x += 1;
                    self.cursor.x %= BOARD_SIZE;
                }
                Direction::Left => {
                    if self.cursor.x == 0 {
                        self.cursor.x = BOARD_SIZE - 1;
                    } else {
                        self.cursor.x -= 1;
                    }
                }
            }
        }
    }

    fn add_neighbors_to_explore_stack(point: Point, explore_stack: &mut Vec<Point>) {
        // explore up
        if point.y > 0 {
            explore_stack.push(Point {
                x: point.x,
                y: point.y - 1,
            });
        }
        // explore left
        if point.x > 0 {
            explore_stack.push(Point {
                x: point.x - 1,
                y: point.y,
            });
        }
        // explore down
        if point.y < BOARD_SIZE - 1 {
            explore_stack.push(Point {
                x: point.x,
                y: point.y + 1,
            });
        }
        // explore right
        if point.x < BOARD_SIZE - 1 {
            explore_stack.push(Point {
                x: point.x + 1,
                y: point.y,
            });
        }
    }

    fn fill_enclosed_region(&mut self) {
        // most recently touched blob
        let mut blob = [[false; BOARD_SIZE]; BOARD_SIZE];
        let mut explored = [[false; BOARD_SIZE]; BOARD_SIZE];
        let mut explore_stack: Vec<Point> = Vec::with_capacity(BOARD_SIZE * BOARD_SIZE);
        explore_stack.push(self.cursor);
        let color = self.board[self.cursor.y][self.cursor.x];
        while explore_stack.len() != 0 {
            let point = explore_stack.pop().unwrap();
            if !explored[point.y][point.x] {
                explored[point.y][point.x] = true;
                if self.board[point.y][point.x] == color {
                    blob[point.y][point.x] = true;
                    Self::add_neighbors_to_explore_stack(point, &mut explore_stack);
                }
            }
        }
        // now we explore blob out to the edges
        // anything left over at the end is the region to fill
        for i in 0..BOARD_SIZE {
            explore_stack.push(Point { x: 0, y: i });
            if i != 0 {
                explore_stack.push(Point { x: i, y: 0 });
            }
            explore_stack.push(Point {
                x: BOARD_SIZE - 1,
                y: i,
            });
            if i != BOARD_SIZE - 1 {
                explore_stack.push(Point {
                    x: i,
                    y: BOARD_SIZE - 1,
                });
            }
        }
        // enclose the blob
        while explore_stack.len() != 0 {
            let point = explore_stack.pop().unwrap();
            if !blob[point.y][point.x] {
                blob[point.y][point.x] = true;
                Self::add_neighbors_to_explore_stack(point, &mut explore_stack);
            }
        }
        for y in 0..BOARD_SIZE {
            for x in 0..BOARD_SIZE {
                if !blob[y][x] {
                    self.board[y][x] = color;
                }
            }
        }
    }

    pub fn update(&mut self, event: Event) {
        let mut turn_taken = false;
        let mut direction: Option<Direction> = None;
        match event {
            Event::FocusGained => (),
            Event::FocusLost => (),
            Event::Key(key) => match key.code {
                KeyCode::Left => direction = Some(Direction::Left),
                KeyCode::Right => direction = Some(Direction::Right),
                KeyCode::Up => direction = Some(Direction::Up),
                KeyCode::Down => direction = Some(Direction::Down),
                KeyCode::Char(c) => match c.to_ascii_lowercase() {
                    'h' => direction = Some(Direction::Left),
                    'l' => direction = Some(Direction::Right),
                    'j' => direction = Some(Direction::Down),
                    'k' => direction = Some(Direction::Up),
                    ' ' => {
                        let territory = self.board[self.cursor.y][self.cursor.x];
                        let is_in_selected_spot =
                            self.selected.is_some_and(|point| point == self.cursor);
                        if territory == self.player && !is_in_selected_spot {
                            self.selected = Some(self.cursor);
                        } else if self.selected.is_some() {
                            let selected = self.selected.unwrap();
                            if self.cursor != self.selected.unwrap() {
                                self.board[self.cursor.y][self.cursor.x] = self.player;
                                self.board[(self.cursor.y + selected.y) / 2]
                                    [(self.cursor.x + selected.x) / 2] = self.player;
                                self.fill_enclosed_region();
                                self.player = if self.player == BoardEntry::Red {
                                    BoardEntry::Blue
                                } else {
                                    BoardEntry::Red
                                };
                            }
                            self.selected = None;
                        }
                    }
                    _ => (),
                },
                _ => (),
            },
            Event::Mouse(_) => (),
            Event::Paste(_) => (),
            Event::Resize { rows: _, cols: _ } => (),
        }

        if let Some(direction) = direction {
            self.move_cursor(direction);
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        const CELL_WIDTH: u16 = 9;
        const CELL_HEIGHT: u16 = 4;
        const HORIZONTAL_PADDING: u16 = CELL_WIDTH / 4;
        const VERTICAL_PADDING: u16 = CELL_HEIGHT / 4;
        let area = frame.area();
        let col_constraints = (0..BOARD_SIZE).map(|_| Constraint::Length(CELL_WIDTH + 2));
        let row_constraints = (0..BOARD_SIZE).map(|_| Constraint::Length(CELL_HEIGHT + 2));
        let horizontal = Layout::horizontal(col_constraints).spacing(Spacing::Overlap(1));
        let vertical = Layout::vertical(row_constraints).spacing(Spacing::Overlap(1));
        let rows = vertical.split(area);
        let cells = rows.iter().flat_map(|&row| horizontal.split(row).to_vec());

        for (i, rect) in cells.enumerate() {
            let x = i % BOARD_SIZE;
            let y = i / BOARD_SIZE;
            let block = Block::bordered()
                .border_style(Style::new().dim())
                .padding(Padding::horizontal(1))
                .merge_borders(MergeStrategy::Exact);
            frame.render_widget(&block, rect);
            if x == self.cursor.x && y == self.cursor.y {
                frame.render_widget(Block::new().bg(Color::DarkGray), block.inner(rect));
            }
            if self
                .selected
                .is_some_and(|point| point.x == x && point.y == y)
            {
                frame.render_widget(Block::new().bg(Color::Gray), block.inner(rect));
            }
            if self.board[y][x] != BoardEntry::Empty {
                let color = match self.board[y][x] {
                    BoardEntry::Red => Color::Red,
                    BoardEntry::Blue => Color::Blue,
                    BoardEntry::Empty => Color::Reset,
                };
                frame.render_widget(
                    Block::new().bg(color),
                    Rect {
                        x: (CELL_WIDTH + 1) * (x as u16) + 1 + HORIZONTAL_PADDING,
                        y: (CELL_HEIGHT + 1) * (y as u16) + 1 + VERTICAL_PADDING,
                        width: CELL_WIDTH - 2 * HORIZONTAL_PADDING,
                        height: CELL_HEIGHT - 2 * VERTICAL_PADDING,
                    },
                );
            }
        }
    }
}
