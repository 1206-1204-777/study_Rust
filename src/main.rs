// モジュールについての学習
use study::Matrix as mat;
use std::collections::HashMap;
fn main() {
    let m = mat::new(78, 19);
    let m1 = mat::add(&m);
    let m2 = mat::sub(&m);
    println!("{}",m1);
    println!("{}", m2);

    //ベクタ
    let mut v: Vec<u32> = Vec::new();
    v.push(4);
    v.push(78);
    let mut v2 = vec![1, 2, 3];
    for i in &mut v2 {
        *i += 50;
    }
    println!("{:?}", v);
    // hashmap
    let mut h1 = HashMap::new();
    h1.insert(String::from("k"), 1780);
    let hs1 = String::from("k");
    let test = h1.get(&hs1).copied().unwrap_or(0);
    for (key, value) in &h1 {
        println!("{key}: {value}");
    }
    println!("{}", test);
    h1.entry(String::from("K")).or_insert(78);
    println!("{:?}", &h1);
}
