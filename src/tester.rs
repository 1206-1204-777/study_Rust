use std::{fs::OpenOptions, io::{BufRead, BufReader, Seek, Write}};
use std::collections::HashMap;
use crate::{Iter, StringTensor};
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

pub fn grep<'a>(target:&'a [u8]) -> Result<(HashMap<&'a str, u32>, StringTensor), String>{
    
    let mut map = HashMap::<&str, u32>::new();
    let mut current_id = 0;
    let mut string_tensor = StringTensor{data: Vec::<u32>::new()};
    let len = std::str::from_utf8(target).unwrap();
    let mut ids = Vec::<u32>::new();

    len.split_whitespace().for_each(|word|{
    let id = *map.entry(word).or_insert_with(||{
        let id = current_id;
        current_id += 1;
        ids.push(0);
        
        id
    });
    string_tensor.data.push(id);
    ids[id as usize] += 1;
});

mapping_writer(&map, ids).expect("書き込みに失敗しました。");
Ok((map,string_tensor))
}


fn mapping_writer(result: &HashMap<&str, u32>, ids: Vec<u32>) -> Result<(), ()>{
    match result.is_empty()&&ids.is_empty() {
        true => {
            return Err(());
        },
        false => {
            let mut csv = csv::Writer::from_path("mapping.csv").unwrap();
            csv.write_record(&["key", "value", "frequency"]).expect("ファイルに書き込みできません");

            result.iter().for_each(|(k, v)|{
                let i = ids[*v as usize];
                csv.serialize((k, v, i)).expect("書き込みに失敗しました");
            });
            csv.flush().expect("書き込み終了時に問題が発生");
        }
        
    }
    Ok(())
}

