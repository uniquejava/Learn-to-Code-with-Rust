pub fn test_match_string() -> &'static str {
    let car_manufacturer = "Porsche";
    match car_manufacturer {
        "Hyundai" => "Korean",
        "Porsche" => "German",
        _ => "Other",
    }
}

pub fn test_match_array() {
    let prices: [u32; 3] = [5000, 12000, 90000];
    match prices[0..=1] {
        [200, 500] => println!("You have some reasonably priced cars."),
        [5000, ..] => println!("You have some reasonably priced 1st car."),
        _ => println!("No you don't have any reasonably priced cars.")
    }
}

pub fn test_match_int() {
    let my_age: u8 = 1;
    let y = 5;
    match my_age {
        0 | 1 => {
            println!("You are newborn infant.");
        }
        1..=35 => {
            println!("Your age is up to 35.")
        }
        70.. => {
            println!("人生七十古来稀。");
        }
        _ => println!("You are too old to code."),
    }
}
