use macroquad::{color::Color, prelude::*};

use crate::{components::Drawable, maths::Vector2f};

pub struct Line
{
    position1: Vector2f,
    position2: Vector2f,
    thickness: f32,
    colour: Color
}

impl Line
{
    pub fn new(position1: Vector2f, position2: Vector2f, thickness: f32, colour: Color) -> Self
    {
        Self { position1, position2, thickness, colour }
    }
}

impl Drawable for Line
{
    fn draw(&self)
    {
        draw_line(self.position1.x, self.position1.y, self.position2.x, self.position2.y, self.thickness, self.colour);
    }
}