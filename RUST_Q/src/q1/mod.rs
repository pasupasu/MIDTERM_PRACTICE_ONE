#[derive(Debug, PartialEq)]
pub enum NumberStatus {
    Factor,
    NotFactor,
    PrimeFactor
}

pub fn compare_numbers(x: i32, y: i32) -> Option<NumberStatus> {
    if y == 0 {
        return None;
    }

    match x {
        x if x % y == 0 && check_prime(y) => Some(NumberStatus::PrimeFactor),
        x if x % y == 0 => Some(NumberStatus::Factor),
        _ => Some(NumberStatus::NotFactor)
    }

}

fn check_prime(x: i32) -> bool {

    let y = match x {
        a if a < 2 => false,
        a if [2, 3].contains(&a) => false,
        a if a % 2 == 0 => false,
        _ => true
    };

    let mut i = 3;
    while i * i <= x {
        if x % i == 0 { return false }
        i += 2;
    }
    
    y
}