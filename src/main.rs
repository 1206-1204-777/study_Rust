use study::NewArticle;
use study::Summary;

fn test<T:Summary>(sample: &T) {
    println!("{}", sample.summarize());
}
fn lomgest<'a>(x: &'a str, y: &'a str) -> &'a str{
    if x.len() > y.len() { x } else { y }
}
fn main() {
    let article = NewArticle{
        headline: String::from("value"),
        location: String::from("test"),
    };
    test(&article);
    lomgest(&article.headline, &article.location);
}
