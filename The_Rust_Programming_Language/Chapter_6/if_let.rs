fn main() {
    let config_max = Some(3u8);
    
    //equivalent to:
    match config_max {
        Some(max) => println!("The maximum is configured to be {max}"),
        _ => (),
    }
    //this:
    if let Some(max) = config_max { // pattern Some(max) equals to expression config_max
        println!("The maximum is configured to be {max}");
    }


    let mut count = 0;
    let coin = Coin::Quarter(UsState::Alaska);
    //equivalent to:
    match &coin {
        Coin::Quarter(state) => println!("State quarter from {state:?}!"),
        _ => count += 1,
    }
    //this:
    let null = if let Coin::Quarter(state) = &coin {
        println!("State quarter from {state:?}!");
    } else {
        count += 1;
    };

    let text = describe_state_quarter(&coin);
    if let Some(text_to_print) = text { // Option::Some(text_to_print)
        println!("{}", text_to_print);
    }

    if let Coin::Quarter(_) = &coin {
        println!()
    }
}


enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState), //Quarters have UsStates images inside
}

#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    Hawai,
    //pass
}

impl UsState {
    fn print_state(&self) {
        println!("State: {:?}", self);
    }

    fn existed_in(&self, year: u16) -> bool {
        match self {
            Self::Alabama => year>= 1819,
            UsState::Alaska => year >= 1959,
            other => false,
        }

    }
}

fn describe_state_quarter(coin: &Coin) -> Option<String> {
    // if let Coin::Quarter(state) = coin {
    //     if state.existed_in(1900) {
    //         Some(format!("{state:?} is pretty old, for America!"))
    //     } else {
    //         Some(format!("{state:?} is relatively new."))
    //     }
    // } else {
    //     None
    // }
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}

