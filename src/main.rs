fn largest<T: PartialOrd + Copy>(list: &[T]) -> T{
    let mut largest = list[0];
    for &item in list.iter() {
        if item > largest{
            largest = item;
        }
    }
    largest
}
fn main() {
    let num = vec![10, 20, 78, 43];
    let result = largest(&num);
    println!("{}", result);
}
