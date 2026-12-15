pub struct Vector2i
{
    pub x: i32,
    pub y: i32
}

impl Vector2i
{
    pub fn new(x: i32, y: i32) -> Self
    {
        Self { x, y }
    }
}

impl From<[i32; 2]> for Vector2i
{
    fn from(value: [i32; 2]) -> Self 
    {
        Self { x: value[0], y: value[1] }
    }
}