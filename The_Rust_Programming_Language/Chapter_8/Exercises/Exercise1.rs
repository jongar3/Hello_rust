// Given a list of integers, use a vector and return the median 
// (when sorted, the value in the middle position) and mode 
// (the value that occurs most often; a hash map will be helpful here) of the list.

fn main() {
    let numbers = vec![89, 8, 8, 2 ,1, 2, 3, 4, 5, 5, 6, 7, 8, 9, 5, 89 ,89 ,89 ,89, 89, 89, 89, 8];
    let median = calculate_median(numbers.clone());
    let mode = calculate_mode(&numbers);

    println!("Median: {}", median);
    println!("Mode: {}", mode);
}

fn calculate_median(mut numbers: Vec<i32>) -> f64 { //takes ownership

    (&mut numbers).sort();
    let len = numbers.len();
    if len == 0 {return 0.0;}
    let mid_l : usize  = len / 2;
    
    if len % 2 == 0 {
        (numbers[mid_l] + numbers[mid_l + 1]) as f64 / 2.0
    } else{
        numbers[mid_l + 1] as f64
    }
}

fn calculate_mode(numbers : &Vec<i32>) -> i32 {
    
    use std::collections::HashMap;
    let mut max = 0;
    let mut mode : i32 = 0;
    let mut number_rep = HashMap::new();
    //CHECK: A hash map does not avoid the loop, i do not know why is this 'helpfull'
    for number in numbers {
        let count = number_rep.entry(number).or_insert(0); 
        *count += 1;
        if *count > max {
            max = *count;
            mode = *number;
        }
    }
    mode

}