fn main() {
    let _v: Vec <i32> = Vec::new();
    let mut v2 = vec![1, 2, 3];
    let v3 = vec![6, 7];
    v2.push(5);
    // v2.push(v3); doesn't work
    v2.extend(v3); //v3 dissapears!

    // check elements
    let third: &i32 = &v2[2];  // IN THIS EXAMPLE WE CAN TAKE OUT '&', i32 can be copied, 
                               //but in general ownership would be moved. 
    println!("The third element is {third}");

    let third: Option<&i32> = v2.get(2);
    match third {
        Some(third) => println!("The third element is {third}"),
        None => println!("There is no third element."),
    }

    let mut v = vec![100, 32, 57];
    for i in &mut v {
        *i += 50;
        println!("{i}");
    }



    // STRUCT ENUMS etc. Can be stored too!
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Text(String::from("blue")),
        SpreadsheetCell::Float(10.12),
    ];

        {
        let v5 = vec![1, 2, 3, 4];

        // do stuff with v5
    } // <- v5 goes out of scope and is freed here


}