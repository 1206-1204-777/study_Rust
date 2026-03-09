use crate::{Iter};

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