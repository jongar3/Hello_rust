/* Convert strings to Pig Latin. The first consonant of each word is moved to the end of the word and ay is added, 
so first becomes irst-fay. Words that start with a vowel have hay added to the end instead (apple becomes apple-hay). 
Keep in mind the details about UTF-8 encoding! */


const WORD : &str = "First";


fn main(){

   let print_word = convert_to_latin(WORD.to_string());
   println!("The 'Pig latin' word for {} is {}", WORD, print_word);
    
}



fn is_vowel(unicode_caracter : &char) -> bool {
    let vowels : [char; 10] = ['a', 'e', 'o', 'u', 'A', 'E', 'O', 'U', 'i', 'I'];
    for vowel in vowels{
        if vowel == *unicode_caracter {return true;}
    }
    false

}

fn convert_to_latin(string : String) -> String {

    let Some(first_letter) = string.chars().next() else {
        panic!("Define the constant!"); 
    }; // SAME AS: let first_letter = string.chars().next().expect("Define the constant!");
    
    let mut word = String::new();

    if is_vowel(&first_letter) {
        word + WORD + "-hay"

    } else {

        word.extend(string.chars().skip(1));
        format!("{word}-{first_letter}ay") //format! returns an string
    }
}