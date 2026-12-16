use macroquad::{color::Color, shapes::draw_rectangle};

use crate::{components::Drawable, maths::Vector2f};

pub struct Rect
{
    position: Vector2f,
    size: Vector2f,
    colour: Color
}

impl Rect
{
    pub fn new(position: Vector2f, size: Vector2f, colour: Color) -> Self
    {
        Self {position, size, colour}
    }

    pub fn getPosition(&self) -> &Vector2f
    {
        &self.position
    }

    pub fn getSize(&self) -> &Vector2f
    {
        &self.size
    }
}

impl Drawable for Rect
{
    fn draw(&self) 
    {
        draw_rectangle(self.position.x, self.position.y, self.size.x, self.size.y, self.colour);
    }
}