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

pub mod log_writer;