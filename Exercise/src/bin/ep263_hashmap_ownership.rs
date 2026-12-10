use std::collections::HashMap;

fn main() {
    let mut coffee_parings: HashMap<&str, &str> = HashMap::new();
    let drink = String::from("Latte");
    let milk = String::from("Oak Milk");
    coffee_parings.insert(&drink, &milk);
    coffee_parings.insert("Flat White", "Almond Milk");
    println!("{}", coffee_parings.len());
    println!("{drink} {milk}");
}
