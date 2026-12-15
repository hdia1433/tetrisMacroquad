use macroquad::prelude::*;

#[macroquad::main("Tetris")]
async fn main()
{
    loop 
    {
        next_frame().await
    }
}
