struct User {
    active: bool,
    username: String,
    email: String,
    sign_in_count: u64,
}
struct Color(i32, i32, i32); //tuple struct

fn main () {
    let mut user1= User{
        active: true, email:String::from("someone@email.something"),
        username:String::from("Someone"), sign_in_count: 1
    };

    user1.email = String::from("anotheremail@example.com");

    let user2 = User {
        email: String::from("another2@example.com"),
        ..user1() // the rest atributes are copied form user1
        //in this case user1.username would be moved so is no longer valid!!!
    };
    black_= Color(0, 0, 0);
    
}


fn build_user(email: String, username: String) -> User {
    User {
        active: true,
        username: username,
        email, //email: email as they are called the same email: can be omitted
        sign_in_count: 1,
    }
}
