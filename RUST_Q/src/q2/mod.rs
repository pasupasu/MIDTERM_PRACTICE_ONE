// Contains the parameters of a shape
pub enum Shape {
    Square(i32),
    Rectangle(i32, i32),
    Circle(i32)
}

pub fn calculate_area(x: Shape) -> Result<i32, String> {
    // use pattern matching to determine the area of a shape
    unimplemented!()
}

pub fn check_palindrome(x: &str, t: &str) -> Option<bool> {
    // check if two given strings are palindromes or not
    unimplemented!()
}