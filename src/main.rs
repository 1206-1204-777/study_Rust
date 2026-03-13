use study::tester::*;
use ndarray::Array2;
fn main() {
    println!("String test");
    let s = String::from("test string");
    println!("{:p}", &s.clone());
    println!("{:?}", s.bytes());
    println!("{:?}", s.chars());

    let test_char = String::from("Test tensor");
    let mut test_tensor = Array2::<u8>::zeros((255,255));
    for (i, &word) in test_char.as_bytes().iter().enumerate() {
        test_tensor[[i, i]] = word;
    }
    predict(&mut test_tensor, "test predict success 完了".to_string());
}