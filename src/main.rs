#![allow(dead_code)]
mod browser;
mod kana;

use browser::Browser;

const WORDLEN: usize = 5;

static VALID_GUESSES: &'static str = include_str!("data/validGuesses.txt");
static WORDLIST: &'static str = include_str!("data/wordlist.txt");

fn main() {
    let translator = kana::Translator::new();
    let valid_guesses = translator.load_wordlist(&VALID_GUESSES);
    let wordlist = translator.load_wordlist(&WORDLIST);

    println!("{} , {}", valid_guesses.len(), wordlist.len());

    //println!("{}", score("daadn", "abcdd"));

    return;

    let b = Browser::new();

    b.shutdown();
}

// fn score(guess: &str, target: &str) -> i16 {
//     let notgreen: [char; 5];
//     let ret: i16 = 0;

//     for i in 0..WORDLEN {
//         if
//     }

//     return 0;
// }
