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
    let mut s = String::from("value");
    s.push_str("_string");
    println!("{}", s);

    //所有権について
    let s1 = String::from("Helo");
    let mut s2 = s1;
    println!("{}", s2);

    create_string(&mut s2);

    let s = String::from("tester");
    let r2 = &s;
    println!("{}", r2);
    let r3 = &s;
    println!("{}", r3);
    let x1 = [0.5];
    println!("{}", x1[0]);
    println!("{}", &s[0..5]);
}
 
fn test_func(mut x: i64) -> i64{
    println!("{}", x);
    for _ in 1..11 {
        x = x * 17;
    }
    x
}
fn create_string(s:&mut String){
    s.push_str("_string");
    println!("{}", s);
}
