#![allow(non_snake_case)]

use rust_owl::{app::App, macroquad::{self, window::Conf}};

fn windowConfig() -> Conf
{
    Conf
    {
        window_title: "Tetris".to_owned(),
        window_height: 800,
        window_width: 800,
        window_resizable: false,
        ..Default::default()
    }
}

#[macroquad::main(windowConfig())]
async fn main()
{
    let app = App::new();
    app.startGameLoop().await;
}