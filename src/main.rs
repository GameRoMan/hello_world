fn main() {
    println!("What is your name?");
    let mut name = String::new();
    std::io::stdin()
        .read_line(&mut name)
        .expect("error: unable to read user input");
    name = name.trim().to_string();
    println!("Hello, {name}!");
}
