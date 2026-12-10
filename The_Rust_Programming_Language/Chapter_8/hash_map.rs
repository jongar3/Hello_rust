use std::collections::HashMap;

fn main() {

    let mut scores = HashMap::new();

    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Yellow"), 50);
    println!("{:?}", scores);
    let score = scores.get("Blue").copied().unwrap_or(0); //or  let score = scores.get("Blue").unwrap_or(&0); THIS GETS A REFERENCE
    
    scores.insert(String::from("Blue"), 25);

    println!("The new score of the team Blue is: {}", scores.get("Blue").unwrap_or(&0));
        

    scores.entry(String::from("Yellow")).or_insert(80);
    scores.entry(String::from("Orange")).or_insert(80); // insert 50 only if the key exists

    add_scores(&mut scores, "Blue".to_string(), 10);

    for (key, value) in &scores { // is possible to iterate over a hashmap
        println!("{key}: {value}");
    }

    example("hello world wonderful world");
    
}


fn add_scores(scores: &mut HashMap<String, i32>, team_name: String, points_to_add: i32) {
    let score = scores.entry(team_name).or_insert(0);
    *score += points_to_add; // BECAUSE of entry, score is a mutable reference to the value in the hashmap.

} 

fn example(text: &str) {
    // The function counts the number of occurrences of each word in a string and stores the results in a HashMap. The keys of the HashMap are the words, and the values are the number of times each word occurs.
    println!("\n\nEXAMPLE OF HASHMAPS\n----------------------\n");

    let mut map = HashMap::new();

    for word in text.split_whitespace() {
        let count = map.entry(word).or_insert(0);
        *count += 1;
    }

    println!("{map:?}");
}