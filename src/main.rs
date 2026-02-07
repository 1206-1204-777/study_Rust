// 構造体についての学習
struct User{
    name: String
}
fn main() {
    let user1 = User{
        name: String::from("tester1")
    };
    let user2 = User{
        ..user1
    };
    let x = user2;
    println!("{}", x.name);
    let x = build_user(String::from("tester"));
    let x1 = &x.name;
    println!("{}", x1);
}
fn build_user(name:String) -> User{
    User { name }
}