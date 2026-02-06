fn main() {
    println!("Hello, world!");
    let tmp:(u16, f64, i32) = (1, 2.5, 8);
    let first = tmp.2;
    println!("{}",first);
    let test_a: [i32;5] = [5, 5, 8, 9, 7];
    let tester = test_a[4];
    println!("{}", tester);
    let x = test_func(44);
    println!("{}", x);

    
}
fn test_func(mut x: i64) -> i64{
    println!("{}", x);
    for _ in 1..11 {
        x = x * 17;
    }
    x
}