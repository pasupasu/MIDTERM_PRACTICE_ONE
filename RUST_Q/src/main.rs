
mod q1;
mod q2;

use q1::*;
use q2::*;

fn main() {
    let x = compare_numbers(14, 7);
    assert_eq!(x.unwrap(), NumberStatus::PrimeFactor);

    let x = compare_numbers(14, 2);
    assert_eq!(x.unwrap(), NumberStatus::Factor);

    let x = compare_numbers(14, 3);
    assert_eq!(x.unwrap(), NumberStatus::NotFactor);
}

