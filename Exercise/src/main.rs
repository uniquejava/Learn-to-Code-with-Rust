use crate::closures::test_closures;
use crate::mymatch::{test_match_array, test_match_int, test_match_string};

pub mod helpers;
pub mod closures;
pub mod mymatch;

fn main() {
    let full_name = helpers::namehelpers::get_full_name("Andrew", "Yin");
    println!("Hello from {}", full_name);
    // test_if();
    // test_while();
    // test_loop();
    // test_for();
    // test_closures();
    // test_match_int();
    // test_match_string();
    test_match_array();
}


#[allow(dead_code)]
fn test_for() {
    let ages = [14, 18, 25, 31, 43];
    let age_to_drive = 16;

    for age in ages {
        if age > age_to_drive {
            println!("You're old enough to drive.");
        } else {
            println!("You need to wait a little bit more ...");
        }
    }
}

#[allow(dead_code)]
fn test_loop() {
    let mut count = 0;
    loop {
        println!("Rust 🦀!");
        count += 1;
        if count >= 5 {
            break;
        }
    }
}

#[allow(dead_code)]
fn test_while() {
    let age_to_drive = 16u8;
    let mut current_age = 0u8;

    while current_age < age_to_drive {
        println!("Waiting ...");
        current_age += 1;
    }
}

#[allow(dead_code)]
fn test_if() {
    let age_to_drive = 16u8;
    println!("Enter the person's age:");
    let myinput = &mut String::from("");
    std::io::stdin().read_line(myinput).unwrap();

    let age = myinput.replace("\n", "").parse::<u8>().unwrap();

    if age > age_to_drive {
        println!("Issuing driver's license, because they are old enough.");
    } else if age == age_to_drive {
        println!("You are just on the verge of being old enough! Wait one more year.");
    } else {
        println!("Wait a bit longer, you aren't old enough for a driver's license!");
    }

    let drivers_license = age > age_to_drive;
    println!("Drivers license issued: {}", drivers_license);
}
