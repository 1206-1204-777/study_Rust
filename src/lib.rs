use std::ops::Add;
pub struct NewArticle{
    pub headline: String,
    pub location: String
}
pub trait Fields {
    fn field(&self) -> String;
}

impl Fields for NewArticle {
    fn field(&self) -> String {
        format!("{}\n{}", self.headline, self.location)
    }
}

pub struct Tensor<T>{
    pub shape: Vec<T>,
    pub data: Vec<T>
}impl <T> Tensor<T>{
    pub fn new(data: Vec<T>, shape: Vec<T>) -> Self{
        Self {shape, data }
    }
}
#[derive(Debug, Copy, Clone, PartialEq)]
pub struct TestPoint{
    pub point_a: usize,
    pub point_b: usize
}

impl Add for TestPoint {
    type Output = TestPoint;
    fn add(self, point: TestPoint) -> TestPoint {
       TestPoint { point_a: self.point_a + &point.point_a, point_b: self.point_b + &point.point_b }
   } 
}