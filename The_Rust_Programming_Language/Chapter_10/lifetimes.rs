struct ImportantExcerpt<'a> {
    part: &'a str,
}



fn longest<'a>(x: &'a str, y: &'a str) -> &'a str { 
    if x.len() > y.len() { x } else { y } //the lifetime of the return value is the the smaller of the parameters
}


fn main() {
    let novel = String::from("Call me Ishmael. Some years ago...");
    let first_sentence = novel.split('.').next().unwrap();
    let i = ImportantExcerpt {
        part: first_sentence,
    };
}

// fn first_word(s: &str) -> &str {
    // no need of lifetimes because it is ""obvius""
    // that the lifetime of the return value is the same as the lifetime of the parameter
    // (lifetime elision)

//Generic type parameters + trait bounds + lifetimes together
use std::fmt::Display;

fn longest_with_an_announcement<'a, T>(
    x: &'a str,
    y: &'a str,
    ann: T, ) -> &'a str
where T: Display {
    println!("Announcement! {ann}");
    if x.len() > y.len() { x } else { y }
}