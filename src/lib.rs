pub struct NewArticle{
    pub headline: String,
    pub location: String
}
pub trait Summary {
    fn summarize(&self) -> String;
}

impl Summary for NewArticle {
    fn summarize(&self) -> String{
        format!("{}, {}", self.headline, self.location)
    }
}
pub mod logs{
    pub mod log_writer;
}

pub struct TestArray{
    pub row: usize,
    pub col: usize,
    pub data: Vec<f32>
}
pub mod arrays{
    pub mod create_arrays;
}