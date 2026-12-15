use crate::{maths::Vector2f, components::{Drawable, Updatable}};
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
    kind: TetrominoType,
    orientation: Orientation
}

impl Tetromino
{
    pub fn new(position: Vector2f, kind: TetrominoType) -> Self
    {
        Self { position, kind, orientation: Orientation::Up }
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
                Orientation::Up => draw_rectangle(self.position.x - 30., self.position.y - 10., 80., 20., [52, 255, 235, 255].into()),
                Orientation::Right => draw_rectangle(self.position.x + 10., self.position.y - 30., 20., 80., [52, 255, 235, 255].into()),
                Orientation::Down => draw_rectangle(self.position.x  - 30., self.position.y + 10., 80., 20., [52, 255, 235, 255].into()),
                Orientation::Left => draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 80., [52, 255, 235, 255].into()),
            },
            TetrominoType::J => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x - 30., self.position.y - 30., 20., 20., [4, 25, 212, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 60., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 30., 20., 20., [4, 25, 212, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y + 10., 20., 20., [4, 25, 212, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 60., [4, 25, 212, 255].into());
                    draw_rectangle(self.position.x - 30., self.position.y + 10., 20., 20., [4, 25, 212, 255].into());
                }
            },
            TetrominoType::L => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 30., 20., 20., [252, 174, 5, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 60., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y + 10., 20., 20., [252, 174, 5, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x - 30., self.position.y + 10., 20., 20., [252, 174, 5, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y -30., 20., 60., [252, 174, 5, 255].into());
                    draw_rectangle(self.position.x - 30., self.position.y - 30., 20., 20., [252, 174, 5, 255].into());
                }
            },
            TetrominoType::O => draw_rectangle(self.position.x - 10., self.position.y - 10., 40., 40., colors::YELLOW),
            TetrominoType::S => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 40., 20., colors::GREEN);
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 40., 20., colors::GREEN);
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 40., colors::GREEN);
                    draw_rectangle(self.position.x + 10., self.position.y - 10., 20., 40., colors::GREEN);
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y + 10., 40., 20., colors::GREEN);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 40., 20., colors::GREEN);
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 20., 40., colors::GREEN);
                    draw_rectangle(self.position.x - 30., self.position.y - 30., 20., 40., colors::GREEN);
                }
            },
            TetrominoType::T => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 20., [145, 5, 252, 255].into());
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 60., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x + 10., self.position.y - 10., 20., 20., [145, 5, 252, 255].into());
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 60., 20., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 10., self.position.y + 10., 20., 20., [145, 5, 252, 255].into());
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 60., [145, 5, 252, 255].into());
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 20., 20., [145, 5, 252, 255].into());
                }
            },
            TetrominoType::Z => match self.orientation
            {
                Orientation::Up =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 30., 40., 20., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 40., 20., colors::RED);
                },
                Orientation::Right =>
                {
                    draw_rectangle(self.position.x + 10., self.position.y - 30., 20., 40., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y - 10., 20., 40., colors::RED);
                },
                Orientation::Down =>
                {
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 40., 20., colors::RED);
                    draw_rectangle(self.position.x - 10., self.position.y + 10., 40., 20., colors::RED);
                },
                Orientation::Left =>
                {
                    draw_rectangle(self.position.x - 10., self.position.y - 30., 20., 40., colors::RED);
                    draw_rectangle(self.position.x - 30., self.position.y - 10., 20., 40., colors::RED);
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