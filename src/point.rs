use std::{
    fmt,
    ops::{Add, Div, Mul, Sub, SubAssign},
};

#[derive(Clone, Copy, Default)]
pub struct Point2D<T> {
    pub x: T,
    pub y: T,
}

impl<T: Default> Point2D<T> {
    pub fn new() -> Self {
        Self {
            x: T::default(),
            y: T::default(),
        }
    }
    pub fn from(x: T, y: T) -> Self {
        Self { x: x, y: y }
    }
}

impl<C: Copy, T> Mul<C> for Point2D<T>
where
    T: Mul<C, Output = T> + Copy,
{
    type Output = Point2D<T>;

    fn mul(self, other: C) -> Point2D<T> {
        Point2D {
            x: (self.x * other),
            y: (self.y * other),
        }
    }
}

impl<C: Copy, T> Div<C> for Point2D<T>
where
    T: Div<C, Output = T> + Copy,
{
    type Output = Point2D<T>;

    fn div(self, other: C) -> Point2D<T> {
        Point2D {
            x: (self.x / other),
            y: (self.y / other),
        }
    }
}

impl<T> Add<Point2D<T>> for Point2D<T>
where
    T: Add<Output = T> + Copy,
{
    type Output = Point2D<T>;

    fn add(self, other: Point2D<T>) -> Point2D<T> {
        Point2D {
            x: (self.x + other.x),
            y: (self.y + other.y),
        }
    }
}

impl<T> Sub<Point2D<T>> for Point2D<T>
where
    T: Sub<Output = T> + Copy,
{
    type Output = Point2D<T>;

    fn sub(self, other: Point2D<T>) -> Point2D<T> {
        Point2D {
            x: (self.x - other.x),
            y: (self.y - other.y),
        }
    }
}

impl<T> SubAssign<Point2D<T>> for Point2D<T>
where
    T: Sub<Output = T> + Copy,
{
    fn sub_assign(&mut self, rhs: Point2D<T>) {
        *self = self.clone() - rhs;
    }
}

impl<T: fmt::Display> fmt::Display for Point2D<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}
