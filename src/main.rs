// 構造体を用いたプログラム例
#[derive(Debug)]
struct Rectangle{
    height: u32,
    width: u32
}
impl Rectangle {
    fn area(&self) -> u32{
        self.height* self.width
    }
    fn can_hold(&self, other :&Rectangle) -> bool{
        self.height >= other.height && self.width >= other.width
    }
}
#[derive(Debug)]
#[allow(dead_code)]
enum TestEnum {
    V4(String),
    V6(String)
}
enum Coin {
    Penny(u32)
}
fn value_in_cents(coin: Coin) -> u32{
    match coin {
        Coin::Penny(year) =>{
            println!("{}", year);
            5
        }
    }
}
fn main() {
    let rect1 = Rectangle{width: 30, height: 50};
    println!("{}", area(&rect1));
    println!("{:?}", rect1.area());
    println!("{}", rect1.can_hold(&rect1));

    let four = TestEnum::V4(String::from("127.0.0.1"));
    let five = TestEnum::V6(String::from("::1"));
    println!("{:?} {:?}", four, five);
    let num = Coin::Penny(0);
    println!("{}",value_in_cents(num));
}
fn area(rectangle: &Rectangle) -> u32{
     rectangle.height * rectangle.width
}