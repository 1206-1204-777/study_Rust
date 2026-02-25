use std::time::Instant;

// 構造体についての再学習
use study::User;
use study::Summary;
use study::Time;
fn main() {
    let mut user = User::new("test".to_string());
    println!("{}", user.name());
    user.set_name("new_name".to_string());
    assert_eq!(user.name(), "new_name");
    let test = user.summarize();
    println!("{}", test);

    let mut times = Time::new(Instant::now());
    times.set_time(*times.now());
    let now = times.summarize();
    println!("{}", now);
}

#[cfg(test)]
mod tests{
    #[test]
    pub fn test_fn() {
        let test_tuple = (1500, 500);
        assert_eq!(test_tuple.0 + test_tuple.1, 2000);
    }
}