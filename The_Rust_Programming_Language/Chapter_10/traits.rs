pub trait Summary {
    // fn summarize(&self) -> String; NO DEFAULT IMPLEMENTATION
    fn summarize(&self) -> String {
        String::from("(Read more...)")
    }
    fn summarize_author(&self) -> String{
        String::from("Author unknown")
    }

}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct SocialPost {
    pub username: String,
    pub content: String,
    pub reply: bool,
    pub repost: bool,
}

impl Summary for SocialPost {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
    fn summarize_author(&self) -> String {
        format!("@{}", self.username)
    }
}
impl Summary for i32 {} //default implementation

fn main() {
  //use aggregator::{SocialPost, Summary}; Here the lib is in the same file
    let tweet = SocialPost {
        username: String::from("horse_ebooks"),
        content: String::from("of course, as you probably already know, people"),
        reply: false,
        repost: false,
    };

    println!("1: {}", tweet.summarize());
    println!("2: {}", 3_i32.summarize());
    println!("3: {}", tweet.summarize_author());
    notify(&tweet);

    println!("\n\n\n");
    let a = Pair::new(3, 5);
    let b = Pair::new("a", "b");
    a.cmp_display();
    //b.cmp_display(); a and b does not implement PartialOrd!

}

pub fn notify(item: &impl Summary) { //any item with a Summary trait can be passed in
    println!("Breaking news! {}", item.summarize());
}

//pub fn notify<T: Summary>(item: &T) {
//     println!("Breaking news! {}", item.summarize());
// } same as above, but using generic type parameter

//pub fn notify"<T: Summary + Display>(item: &T) { 
//any item with a Summary trait and Display trait could be passed

//WHERE clause syntax

// fn some_function<T: Display + Clone, U: Clone + Debug>(t: &T, u: &U) -> i32 { 
//                                      EQUIVALENT TO
// fn some_function<T, U>(t: &T, u: &U) -> i32
// where
//     T: Display + Clone,
//     U: Clone + Debug,
// {

fn returns_summarizable() -> impl Summary { 
// returns a type that implements the Summary trait, BUT the type is 'unknown' BUT it must be UNIQUE
        SocialPost {
        content: String::from(
            "of course, as you probably already know, people",
        ),
        username: String::from("horse_ebooks"),
        reply: false,
        repost: false, }
}

//Conditional implementation of methods based on trait bounds
use std::fmt::Display;


struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}
