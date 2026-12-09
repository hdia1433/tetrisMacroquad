use macroquad::prelude::*;

#[macroquad::main("Tetris")]
async fn main()
{
    loop
    {
        clear_background(RED);

        draw_line(40., 40., 100., 120., 60., GREEN);

        draw_text("Hello Macroquad!", 20., 20., 30., DARKGRAY);

        next_frame().await
    }
}
