mod browser;
use browser::Browser;

//static CHARS: [char; 82] = [];

fn main() {
    println!("Hello, world!");
    println!("{}", score("daadn", "abcdd"));
    
    let b = Browser::new();


    
    b.shutdown();
}

const fn score(guess: &str, target: &str) -> i16 {
    let notgreen: [char; 5];

    return 0;
}
