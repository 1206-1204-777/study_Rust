pub mod tester;
use serde::Serialize;
use std::ops::{Add, Mul};

// ==========================================
// 1. トレイト定義 (Traits)
// ==========================================

pub trait Fields {
    fn field(&self) -> String;
}

// ==========================================
// 2. 構造体定義 (Structs)
// ==========================================

pub struct NewArticle {
    pub headline: String,
    pub location: String,
}

pub struct Tensor<T> {
    pub shape: Vec<T>,
    pub data: Vec<T>,
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct TestPoint {
    pub point_a: usize,
    pub point_b: usize,
}

pub struct IterPoint {
    pub length: i32,
    pub height: i32,
    pub data: i32,
}

pub struct Iter<I, J, F> {
    iter_a: I,
    iter_b: J,
    op: F,
    index: usize,
}
#[derive(Serialize)]
pub struct StringTensor {
    pub data: Vec<u32>,
}
#[derive(Serialize)]
pub struct TokenTensor<T>{
    pub data: Vec<T> ,
    pub ids: Vec<u8>
}
// ==========================================
// 3. 実装とイテレーター (Implementations & Iterators)
// ==========================================

impl Fields for NewArticle {
    fn field(&self) -> String {
        format!("{}\n{}", self.headline, self.location)
    }
}

impl<T> Tensor<T> {
    pub fn new(data: Vec<T>, shape: Vec<T>) -> Self {
        Tensor { shape, data }
    }
}

impl Add for TestPoint {
    type Output = TestPoint;
    fn add(self, point: TestPoint) -> TestPoint {
        TestPoint {
            point_a: self.point_a + &point.point_a,
            point_b: self.point_b + &point.point_b,
        }
    }
}

impl Mul for IterPoint {
    type Output = IterPoint;
    fn mul(self, point: IterPoint) -> IterPoint {
        IterPoint {
            length: self.length * point.length,
            height: self.height * point.height,
            data: self.data * point.data,
        }
    }
}

impl<I, J, F> Iterator for Iter<I, J, F>
where
    I: Iterator<Item = i32>,
    J: Iterator<Item = i32>,
    F: Fn(i32, i32) -> i32,
{
    type Item = IterPoint;
    fn next(&mut self) -> Option<Self::Item> {
        let a = self.iter_a.next()?;
        let b = self.iter_b.next()?;
        let result = (self.op)(a, b);

        let current_index = self.index;
        self.index += 1;
        Some(IterPoint {
            length: current_index as i32,
            height: 0,
            data: result,
        })
    }
}

impl<T> TokenTensor<T>{
    pub fn new(data: Vec<T>, ids: Vec<u8>) -> Self{
        TokenTensor { data, ids }
    }
}