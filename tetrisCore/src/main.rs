#![allow(non_snake_case)]

use macroquad::{color::colors, prelude::*};

mod maths;
mod gameObjects;
mod scenes;
mod components;
mod shapes;

use gameObjects::{Tetromino, TetrominoType};

use crate::{components::{Drawable, Updatable}, scenes::GameScene};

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
    let mut gameScene = GameScene::new();

    loop
    {
        gameScene.update();
        gameScene.draw();

        next_frame().await
    }
}
