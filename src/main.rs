#![allow(non_snake_case)]

use rust_owl::{app::App, macroquad::{color::{GREEN, RED}, text::draw_text, window::{clear_background, next_frame}}};

fn main()
{
    let app = App::newEx("Tetris").sFullscreen(false).sWindowSize(850, 850).done();
    app.runManualLoop(aMain());
}

async fn aMain()
{
    loop 
    {
        clear_background(RED);
        draw_text("Tetris!", 20., 20., 30., GREEN);
        next_frame().await
    }
}