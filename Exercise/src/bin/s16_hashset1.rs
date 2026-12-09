use std::collections::HashSet;

fn main() {
    let mut concert_queue: HashSet<&str> = HashSet::new();

    concert_queue.insert("Molly");
    concert_queue.insert("Megan");

    println!("{}", concert_queue.len());

    concert_queue.insert("Molly");
    println!("{:?}", concert_queue);

    println!("{}", concert_queue.remove("Megan"));
    println!("{}", concert_queue.remove("Franny"));
    println!("{:?}", concert_queue);

    // true
    println!("{}", concert_queue.contains("Molly"));

    // Some("Molly")
    println!("{:?}", concert_queue.get("Molly"));
    // None
    println!("{:?}", concert_queue.get("Megan"));
}
