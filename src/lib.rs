use std::{ops::Add, time::Instant};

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

pub struct Time{
    now: Instant
}
impl Time {
    pub fn new(now: Instant) -> Time{
        Time { now }
    }
    pub fn now(&self) -> &Instant{
        &self.now
    }
    pub fn set_time(&mut self, now: Instant){
        self.now = now
    }
}

impl Summary for  Time{
    fn summarize(&self) -> String {
        let time = Instant::now();
        format!("{:?}", time)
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