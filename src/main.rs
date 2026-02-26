// 列挙型についての再学習
use study::{NetworkError, Summary};
fn main() {

    match &check_status(200){
        NetworkError::Url { x} if *x ==  "test.example" => eprintln!("{}", x),
        NetworkError::NotFound { x } if *x == 404 => eprintln!("Not found"),
        NetworkError::IsRetryable { x } if *x == false => eprintln!("None"),
        _ => {
            println!("エラーなし");
        }
    }
    println!("{}", check_status(200).summarize());
    
}
fn check_status(x: u32) -> NetworkError{
    if x == 404{
        return NetworkError::NotFound { x }
    }else if x == 200 {
        return NetworkError::Url { x: "found.example".to_string()};
    }
    NetworkError::IsRetryable { x: false }
    
}
#[cfg(test)]
mod tests{
    use study::Summary;

    use crate::check_status;

    #[test]
    pub fn test_fn() {
        let test_tuple = (1500, 500);
        assert_eq!(test_tuple.0 + test_tuple.1, 2000);
        assert_eq!(check_status(200).summarize(), "found.example".to_string());
    }
}