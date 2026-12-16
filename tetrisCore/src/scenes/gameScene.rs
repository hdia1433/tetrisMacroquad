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
        let boardRect = Rect::new([(1280 - 340) / 2, (720 - 680) / 2].into(), [340, 680].into(), colors::DARKGRAY);

        let hCellLines: Vec<Line> = (1..20).map(|i| 
        {
            let y: f32 = boardRect.getPosition().y + i as f32 * (boardRect.getSize().y / 20.);

            Line::new([boardRect.getPosition().x, y].into(), [boardRect.getPosition().x + boardRect.getSize().x, y].into(), 3., colors::BLACK)
        }).collect();

        let vCellLines: Vec<Line> = (1..10).map(|i|
        {
            let x: f32 = boardRect.getPosition().x + i as f32 * (boardRect.getSize().x / 10.);

            Line::new([x, boardRect.getPosition().y].into(), [x, boardRect.getPosition().y + boardRect.getSize().y].into(), 3., colors::BLACK)
        }).collect();

        Self {boardRect, cellLines: [hCellLines, vCellLines]}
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
        for lineSet in &self.cellLines
        {
            for line in lineSet
            {
                line.draw();
            }
        }
    }
}