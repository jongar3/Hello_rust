pub fn add(left: u64, right: u64) -> u64 {
    left + right
}
pub fn add_two(number: u64) -> u64 { //used in tests/integration_test.rs

    number + 2
}


#[derive(Debug)]  //Previuos example (chapter 5)
struct Rectangle { 
    width: u32,
    height: u32,
}

impl Rectangle {
    fn can_hold(&self, other: &Rectangle) -> bool {
        self.width > other.width && self.height > other.height
    }
}

// Previuos book example
pub struct Guess {
    value: i32,
}

impl Guess {
    pub fn new(value: i32) -> Guess {
        if value < 1 || value > 100 {
            panic!("Guess value must be between 1 and 100, got {value}.");
        }

        Guess { value }
    }
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = add(2, 2);
        assert_eq!(result, 4);
    }
    #[test]
    fn it_works2() -> Result<(), String> {
        let result = add(2, 2);

        if result == 4 {
            Ok(())
        } else {
            Err(String::from("two plus two does not equal four"))
        }
    }
    #[test]
    #[ignore]
    fn another() {
        panic!("Make this test fail");
    }

}


#[cfg(test)]
 // test for previous example
 mod rectangles {
    use super::*;
    #[test]
    fn larger_can_hold_smaller() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(larger.can_hold(&smaller)); 
        //NOTE: can_hold is privated but mod rectangles is a son,
        //in chapter 7 we see that sons have access to fathers implementations.
    }
    
    #[test]
    fn smaller_cannot_hold_larger() {
        let larger = Rectangle {
            width: 8,
            height: 7,
        };
        let smaller = Rectangle {
            width: 5,
            height: 1,
        };

        assert!(!smaller.can_hold(&larger));
    }
}
#[cfg(test)]
mod guess_game_test {
    use super::Guess;
    #[test]
    #[should_panic] //should_panic(expected = "less than or equal to 100") TO FILTER BY panic message
    fn over_100() {
        Guess::new(200);

    }

}


/*

$ cargo test -- --test-threads=1
$ cargo test -- --show-output : to see the output
$ cargo test -- --ignored : run the ignored tests
$ cargo test -- --include-ignored : run all (ignored too)
$ cargo test --test integration_test : only runs integration_test.rs inside tests

*/