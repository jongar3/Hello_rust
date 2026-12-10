fn main() {
    let mut s = String::new();
    let data = "something";
    let s2 = data.to_string();
    let s3 = "something".to_string();
    println!("s2 + s3 => {}", s2 + &s3); // s2 is moved here and can no longer be used.
    println!("I want to say + s2! => {}!", "I want to say ".to_string() + &s3);

    let mut s1 = String::from("fo");
    s1.push('o');
    let s2 = "bar";
    s1.push_str(s2);
    println!("s2 is {s2}, s1 is {s1}"); //works because s2 is &str so it is not moved.

    
    let s1 = String::from("tic");
    let s2 = String::from("tac");
    let s3 = String::from("toe");

    let s = s1 + "-" + &s2 + "-" + &s3; //also: let s = format!("{s1}-{s2}-{s3}");
    println!("{s}");


    let hello = "Здравствуйте"; //in UTF-8 each letter is 2 bytes.

    println!("The length of hello is {}", hello.len());
    let s = &hello[0..4];
    println!("The first two letters are {s}");
    // let a = &hello[0..1]; PANIC! 
    for c in "Зд".chars() {
        println!("{c}");
    }
    for b in "Зд".bytes() {
        println!("{b}");
    }


    
}