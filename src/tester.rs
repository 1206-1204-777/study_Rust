use std::{fs::OpenOptions, io::{BufRead, BufReader, Seek, Write}};
use std::collections::HashMap;
use crate::{Iter, StringTensor, TokenTensor};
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

pub fn grep(target: StringTensor) -> TokenTensor<String>{

    let mut map = HashMap::<String, u32>::new();
    let mut current_id = 0;
    let mut string_vec = TokenTensor::<String>::new(Vec::new(), Vec::<u32>::new());
    let len = String::from_utf8(target.data).unwrap();

    len.split_ascii_whitespace().for_each(|word|{
    let words = word.to_string();
    let id = *map.entry(words.clone()).or_insert_with(||{
        let ids = current_id;
        string_vec.data.push(words);
        current_id += 1;
        ids
    });
    string_vec.ids.push(id);
});

    TokenTensor { data: string_vec.data , ids:string_vec.ids}
}