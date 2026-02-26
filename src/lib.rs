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

pub enum NetworkError {
    Url{x: String},
    NotFound{x: u32},
    IsRetryable{x: bool}

}

impl NetworkError {
    pub fn test_code(x: u32) -> NetworkError{
        if x == 404{
           return NetworkError::NotFound { x }
        }else if x != 404 {
            return NetworkError::IsRetryable { x: false };
        }
        println!("エラーなし。");
        NetworkError::Url { x: "found.example".to_string() }
    }
}
impl Summary for NetworkError {
    fn summarize(&self) -> String {
        match &self {
            Self::Url { x } => format!("{}", x),
            Self::NotFound { x } => format!("Not Found: {}", x),
            Self::IsRetryable { x }  => format!("{}", x.to_string()),
        }
    }
}