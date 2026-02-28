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