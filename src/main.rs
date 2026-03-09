use study::tester::iter_test;

fn main() {
    println!("iter test");
    let v = vec![10, 5, 6, 8, 456];
    let mut iter = v.iter();
    for _ in 0..iter.len() {
        println!("{:?}", iter.next());
    }
    iter_test();
}