use std::ops::{Add, Mul};

use num_traits::Num;


pub type Vector2f = Vector2<f32>;
pub type Vector2i = Vector2<i32>;

#[derive(Clone)]
pub struct Vector2<T: Num + Copy>
{
    pub x: T,
    pub y: T
}

impl<T: Num + Copy> From<[T; 2]> for Vector2<T>
{
    fn from(value: [T; 2]) -> Self 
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

impl From<Vector2i> for Vector2f
{
    fn from(value: Vector2i) -> Self 
    {
        Self
        {
            x: value.x as f32,
            y: value.y as f32
        }
    }
}

impl<T: Num + Copy> Add for Vector2<T>
{
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output
    {
        Self
        {
            x: self.x + rhs.x,
            y: self.y + rhs.y
        }
    }
}

impl<T: Num + Copy> Mul<T> for Vector2<T>
{
    type Output = Self;

    fn mul(self, rhs: T) -> Self::Output 
    {
        Self
        {
            x: self.x * rhs,
            y: self.y * rhs
        }
    }
}