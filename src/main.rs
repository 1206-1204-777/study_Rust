use study::{Tensor, TestPoint};
use std::ops::Add;
use std::time::Instant;
use std::hint::black_box;

fn main() {
    let size = 100_000_000;
    let a = vec![1.0f32; size];
    let b = vec![1.0f32; size];
    let shape = vec![size as f32];
    
    let tensor_a = Tensor::new(a, shape.clone());
    let tensor_b = Tensor::new(b, shape);

    let start = Instant::now();
    black_box(add_tensor(&tensor_a, &tensor_b));
    let end = start.elapsed().as_nanos();
    println!("{:?}", end);

    let result = TestPoint{point_a: 10, point_b: 20};
    let a =  result.point_a.add(result.point_b);
    let b = result.point_a + result.point_b;
    let assert = a == b;
    println!("{}", assert);

}

pub fn add_tensor<T>(a: &Tensor<T>, b: &Tensor<T>) -> Tensor<T>
where 
    T:Add<Output = T> + Copy + Default{
    let mut result = Vec::with_capacity(a.data.len());
    for (i, j) in a.data.iter().zip(b.data.iter()){
        result.push(*i + *j);
    }
    Tensor::new(result, a.shape.clone())
}