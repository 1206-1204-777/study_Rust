// モジュールについての学習
use study::Matrix as mat;
fn main() {
    let m = mat::new(78, 19);
    let m1 = mat::add(&m);
    let m2 = mat::sub(&m);
    println!("{}",m1);
    println!("{}", m2);
}
