use std::{fs::{read_to_string}};

use study::{StringTensor, tester::grep};


fn main() {
    println!("Writer test");
    println!("Reader test");
    
    let p: String = read_to_string("predict.txt").expect("ファイルがありません。");
    let tensor = StringTensor{col: 10, row: 10, data: p.clone().into()};
    let result = grep(tensor);
    println!("{:?}\n{:?}", result.data, result.ids);

}