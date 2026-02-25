use std::ops::Add;

pub  struct User{
    name: String
    
}

impl User {
    pub fn new(name: String) -> User{
        User { name: name }
    }
    /*geter */
    pub fn name(&self) -> &str{
        &self.name
    }
    /*seter */
    pub fn set_name(&mut self, new_name: String){
        self.name = new_name;
    }
}
pub trait Summary {
    fn summarize(&self) -> String;
}
impl Summary for User {
    fn summarize(&self) -> String {
        let test = String::new();
        test.add("rhs")
    }
}