#![allow(non_snake_case)]

use macroquad::{color::colors, prelude::*};

mod maths;
mod gameObjects;
mod components;

use gameObjects::{Tetromino, TetrominoType};

use crate::components::Drawable;

fn conf() -> Conf
{
    Conf
    {
        window_title: "Tetris".to_owned(),
        window_width: 1280,
        window_height: 720,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(conf)]
async fn main()
{
    let tetrominos:[Tetromino; 7] = 
    [
        Tetromino::new([50, 50].into(), TetrominoType::T),
        Tetromino::new([150, 50].into(), TetrominoType::I),
        Tetromino::new([250, 50].into(), TetrominoType::J),
        Tetromino::new([350, 50].into(), TetrominoType::L),
        Tetromino::new([50, 150].into(), TetrominoType::S),
        Tetromino::new([150, 150].into(), TetrominoType::O),
        Tetromino::new([250, 150].into(), TetrominoType::Z)
    ];

    loop
    {
        clear_background(colors::BLACK);

        for tetromino in &tetrominos
        {
            tetromino.draw();
        }

        next_frame().await
    }
}
