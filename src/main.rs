use ndarray::{Array2};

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
    println!("{:?}", test_tensor);
    predict(test_tensor, "tensor".to_string());
}

fn predict(tensor: Array2<u8>, input: String){
    println!("入力値：{}", input);

    for (i, b) in input.chars().enumerate(){
        let code = b as u32;
           for &val in tensor.row(i).iter(){
            if val > 0 && val as u32 == code{
            if let Some(c) = char::from_u32(val as u32){
                println!("-> {}", c);
            }
        }
        }
    }
}