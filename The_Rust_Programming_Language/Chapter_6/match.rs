#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    Hawai,
    //pass
}
enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState), //Quarters have UsStates images inside
}



fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => {
            println!("Lucky penny!");
            1
        },
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {:?}!", state);
            25
        }
    }
}

fn main(){
    let coin = Coin::Penny;
    let coin2 = Coin::Quarter(UsState::Hawai);
    value_in_cents(coin);
    value_in_cents(coin2);


    fn plus_one(x: Option<i32>) -> Option<i32> {
        match x {
            None => None,
            Some(i) => {
                println!("New value: {}", i + 1);
                Some(i + 1)
            },
        }
    }

    let five = Some(5);
    let six = plus_one(five);
    let none = plus_one(None);

}