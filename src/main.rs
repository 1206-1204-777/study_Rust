use study::{NewArticle, Tensor, TestPoint};
fn main() {
    println!("closure test");
    let x = "test".to_string();
    let f = || drop(x);
    f();

    let article = NewArticle{
        headline: String::from("head"),
        location: String::from("Tokyo")
    };
    let print_article = ||{println!("{}", article.headline);
};
print_article();
let mut tensor = Tensor::new(vec![10.5], vec![5.6]);
let mut add_element = |val: f32|{tensor.data.push(val);};
add_element(4.5);
add_element(5.6);
println!("{:?}", tensor.data);

let pointer1 = TestPoint{point_a: 10, point_b: 5};
let pointer2 = TestPoint{point_a: 10, point_b: 5};
let move_pointer = move ||{
    let result = pointer1 + pointer2;
    println!("{:?}", result);
};
move_pointer();
}