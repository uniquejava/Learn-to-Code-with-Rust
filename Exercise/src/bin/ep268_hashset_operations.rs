use std::collections::HashSet;

fn main() {
    let mut concert_queue: HashSet<&str> = HashSet::new();
    let mut movie_queue: HashSet<&str> = HashSet::new();

    concert_queue.insert("Cyper");
    concert_queue.insert("Kitten");

    movie_queue.insert("Cyper");
    movie_queue.insert("Andrew");

    println!("{:?}", concert_queue.union(&movie_queue));
    println!("{:?}", movie_queue.union(&concert_queue));

    println!("{:?}", concert_queue.difference(&movie_queue));
    println!("{:?}", movie_queue.difference(&concert_queue));

    println!("{:?}", concert_queue.symmetric_difference(&movie_queue));
    println!("{:?}", movie_queue.symmetric_difference(&concert_queue));

    println!("{:?}", concert_queue.is_disjoint(&movie_queue));
    println!("{:?}", movie_queue.is_disjoint(&concert_queue));

    let attendees = HashSet::from(["Cyper"]);
    println!("{:?}", attendees.is_subset(&concert_queue));
    println!("{:?}", concert_queue.is_superset(&attendees));
}
