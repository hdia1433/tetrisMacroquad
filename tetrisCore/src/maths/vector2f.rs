pub struct Vector2f
{
    pub x: f32,
    pub y: f32
}

impl From<[f32; 2]> for Vector2f
{
    fn from(value: [f32; 2]) -> Self 
    {
        Self
        {
            x: value[0],
            y: value[1]
        }
    }
}

impl From<[i32; 2]> for Vector2f
{
    fn from(value: [i32; 2]) -> Self
    {
        Self
        {
            x: value[0] as f32,
            y: value[1] as f32
        }
    }
}