struct Person {
    first_name: String,
    last_name: String
}
pub fn test_closures() {
    let add = |x: u8, y: u8| {
        println!("x: {}, y: {}", x, y);
        x + y
    };
    let result = add(1,2);

    let print_result = || println!("The result is {}", result);

    print_result();


    let mut p1 = Person { first_name: "Andrew".to_string(), last_name: "Yin".to_string() };
    let mut change_name = |new_last_name: &str| p1.last_name = new_last_name.to_string();
    change_name("Wang");
    println!("last name is {}", p1.last_name);

}
