fn main() {
    // enum IpAddrKind {
    //     V4,
    //     V6,
    // }

    // struct IpAddr {
    //     kind: IpAddrKind,
    //     address: String,
    // }

    // let home = IpAddr {
    //     kind: IpAddrKind::V4,
    //     address: String::from("127.0.0.1"),
    // };

    // let loopback = IpAddr {
    //     kind: IpAddrKind::V6,
    //     address: String::from("::1"),
    // };

// AN ENUM VARIANT CAN HAVE AN ASSOCIATED VALUE! 
    // enum IpAddr {
    //     V4(u8, u8, u8, u8),
    //     V6(String),
    // }

    // let home = IpAddr::V4(127, 0, 0, 1);
    // let loopback = IpAddr::V6(String::from("::1"));

// THE ASSOCIATED VALUE CAN BE A STRUCT! -IpAddr is included in the standard library-
     #[derive(Debug)]
    struct Ipv4Addr {
        address : String, 
    }
     #[derive(Debug)]
    struct Ipv6Addr {
        // --snip--
    }

    #[derive(Debug)]
    enum IpAddr {
        V4(Ipv4Addr), //this is the V4 "variant"
        V6(Ipv6Addr),
    }

    let my_ip = IpAddr::V4(Ipv4Addr { address: String::from("127.0.0.1") });
    println!("My IP is: {my_ip:#?}");
    match &my_ip {
        IpAddr::V4(v4_struct) => println!("My IP is: {}", v4_struct.address),
        IpAddr::V6(_) => println!("My IP is IPv6"),
    }

    let some_number = Option::Some(5);
    let some_char = Some('e'); 
    println!("some_number: {:?}, some_char: {:?}", some_number, some_char);
    let absent_number: Option<i32> = None;

}

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
}

impl Message { //implementation -methods- can be used in enums too.
    fn call(&self) {
        // method body would be defined here
    }
}
