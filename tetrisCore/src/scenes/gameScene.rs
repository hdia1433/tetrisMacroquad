use macroquad::{color::colors, window::clear_background};
use tetrisDerive::Scene;
use crate::{components::{Drawable, Scene, Updatable}, shapes::{Line, Rect}};

#[derive(Scene)]
pub struct GameScene
{
    boardRect: Rect,
    cellLines: [Vec<Line>; 2]
}

impl GameScene
{
    pub fn new() -> Self
    {
        let hCellLines: Vec<Line> = Vec::new();
        let vCellLines: Vec<Line> = Vec::new();

        Self {boardRect: Rect::newWithColour([(1280 - 340) / 2, (720 - 680) / 2].into(), [340, 680].into(), colors::DARKGRAY), cellLines: [hCellLines, vCellLines]}
    }
}

impl Updatable for GameScene
{
    fn update(&mut self)
    {
        
    }
}

impl Drawable for GameScene
{
    fn draw(&self)
    {
        clear_background(colors::BLACK);

        self.boardRect.draw();
    }
}