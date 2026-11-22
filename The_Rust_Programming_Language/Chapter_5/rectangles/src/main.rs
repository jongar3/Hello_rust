#[derive(Debug)]
struct Rectangle {
    width: u32,
    height: u32,
}
impl Rectangle {
    fn area(&self) -> u32 {
        self.width * self.height
    }
    fn width(&self) -> bool {
        self.width > 0
    }

    fn can_hold(&self, other_rectangle: &Self) -> bool {
        (self.height > other_rectangle.height) && (self.width > other_rectangle.width)
    }
    fn square(size: u32) -> Self {
        Self { //alias to Rectangle
            width: size,
            height: size,}
    }

}

fn main() {

    let rectangle1 = Rectangle {
        width: dbg!(30),
        height: 50,
    };
    let smaller = Rectangle {
        width: 20,
        height: 10,
    };
    let bigger = Rectangle::square(100);

    println!("rect1 is {rectangle1:#?}");
    println!("The area of the rectangle is {} square pixels.", area(&rectangle1));
    println!("The area of the rectangle is {} square pixels. [WITH METHODS]", rectangle1.area());
    println!("The rectangle has a nonzero width: {}", rectangle1.width());
    println!("The rectangle one can hold the smaller one: {}", rectangle1.can_hold(&smaller));
    println!("The rectangle one can hold the bigger one: {}", rectangle1.can_hold(&bigger));
}

fn area(rectangle: &Rectangle) -> u32 {
    rectangle.width * rectangle.height
}
