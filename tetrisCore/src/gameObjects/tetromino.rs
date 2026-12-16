use crate::{maths::{Vector2f, Vector2i}, components::{Drawable, Updatable}};
use macroquad::{color::colors, prelude::*};

pub enum TetrominoType
{
    O,
    I,
    J,
    L,
    S,
    Z,
    T
}

pub enum Orientation
{
    Up,
    Right,
    Down,
    Left
}

impl Orientation
{
    pub fn rotate(&mut self)
    {
        *self = match self
        {
            Orientation::Up => Orientation::Right,
            Orientation::Right => Orientation::Down,
            Orientation::Down => Orientation::Left,
            Orientation::Left => Orientation::Up
        }
    }
}

pub struct Tetromino
{
    position: Vector2f,
    boardCoords: Vector2i,
    boardPosition: Vector2f,
    cellSize: f32,
    kind: TetrominoType,
    orientation: Orientation
}

impl Tetromino
{
    pub fn new(boardCoords: Vector2i, boardPosition: Vector2f, cellSize: f32, kind: TetrominoType) -> Self
    {
        Self { position: boardPosition.clone() + (Vector2f::from(boardCoords.clone()) * cellSize), boardCoords, boardPosition, cellSize, kind, orientation: Orientation::Up }
    }
}

impl Drawable for Tetromino
{
    fn draw(&self)
    {
        match self.kind
        {
            TetrominoType::I => match self.orientation
            {
                Orientation::Up => draw_rectangle(self.position.x - 51., self.position.y - 10., 136., 34., [52, 255, 235, 255].into()),
                Orientation::Right => draw_rectangle(self.position.x + 10., self.position.y - 51., 34., 136., [52, 255, 235, 255].into()),
                Orientation::Down => draw_rectangle(self.position.x  - 51., self.position.y + 10., 136., 34., [52, 255, 235, 255].into()),
                Orientation::Left => draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 136., [52, 255, 235, 255].into()),
            },
            TetrominoType::J => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x - 51., self.position.y - 51., 34., 34., [4, 25, 212, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 102., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 51., 34., 34., [4, 25, 212, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y + 10., 34., 34., [4, 25, 212, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 102., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x - 51., self.position.y + 10., 34., 34., [4, 25, 212, 255].into());
                }
            },
            TetrominoType::L => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 51., 34., 34., [252, 174, 5, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 102., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y + 10., 34., 34., [252, 174, 5, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x - 51., self.position.y + 10., 34., 34., [252, 174, 5, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y -51., 34., 102., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x - 51., self.position.y - 51., 34., 34., [252, 174, 5, 255].into());
                }
            },
            TetrominoType::O => draw_rectangle(self.position.x - 10., self.position.y - 10., 68., 68., colors::YELLOW),
            TetrominoType::S => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 68., 34., colors::GREEN);
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 68., 34., colors::GREEN);
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 68., colors::GREEN);
                    draw_rectangle(self.position.x + 10., self.position.y - 10., 34., 68., colors::GREEN);
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y + 10., 68., 34., colors::GREEN);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 68., 34., colors::GREEN);
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 34., 68., colors::GREEN);
                    draw_rectangle(self.position.x - 51., self.position.y - 51., 34., 68., colors::GREEN);
                }
            },
            TetrominoType::T => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 34., [145, 5, 252, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 102., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 10., 34., 34., [145, 5, 252, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 102., 34., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 10., self.position.y + 10., 34., 34., [145, 5, 252, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 102., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 34., 34., [145, 5, 252, 255].into());
                }
            },
            TetrominoType::Z => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 51., 68., 34., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 68., 34., colors::RED);
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x + 10., self.position.y - 51., 34., 68., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 34., 68., colors::RED);
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 68., 34., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y + 10., 68., 34., colors::RED);
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 51., 34., 68., colors::RED);
                    draw_rectangle(self.position.x - 51., self.position.y - 10., 34., 68., colors::RED);
                }
            }
        }
    }
}

impl Updatable for Tetromino
{
    fn update(&mut self)
    {
        if is_key_pressed(KeyCode::J) || is_key_pressed(KeyCode::C)
        {
            self.orientation.rotate();
        }
    }
}