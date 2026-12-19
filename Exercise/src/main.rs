fn main() {
    let full_name = get_full_name("Andrew", "Yin");
    println!("Hello from {}", full_name);
}

fn get_full_name(first: &str, last: &str) -> String {
    format!("{0} {1}", first, last)
}
