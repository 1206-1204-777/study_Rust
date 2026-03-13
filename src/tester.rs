use std::{fs::OpenOptions, io::{BufRead, BufReader, Seek, Write}};

use crate::{Iter};
use ndarray::Array2;
pub fn iter_test(){
    let vec_a = vec![10, 5, 100,56];
    let vec_b = vec![10, 5, 34, 78];
    let test = Iter{
        index:0,
        iter_a: vec_a.into_iter(),
        iter_b: vec_b.into_iter(),
        op: |a:i32, b:i32| a * b,
    };
    for p in test {
        println!("Index {} data {}", p.length, p.data);
    }
}

fn set_string(word: &String){
    if word.is_empty(){
        eprintln!("入力がありません。");
        return;
    }
    println!("set word: {:?}", word);

    let path = "predict.txt";
    let s: String = word.clone().replace(" ", "\n") + "\n";


    let mut f = OpenOptions::new().append(true).read(true).create(true).open(path).expect("ファイル接続に問題あり。");
    let _ = f.write(&s.as_bytes());
    f.seek(std::io::SeekFrom::Start(0)).unwrap();
    let r = BufReader::new(f).lines();
    for (index, i) in r.enumerate() {
        let i = &i.unwrap();
        println!("{} {}",index, i);
    }

}


pub fn predict(tensor: &mut Array2<u8>, input: String){
    println!("入力値：{}", input);
    let token:Vec<&str> = input.split(|c| c == ' '|| c == ',')
    .filter(|s| !s.is_empty())
    .collect();


set_string(&input.to_string());
println!("{:?} {:?}", tensor, token);
}