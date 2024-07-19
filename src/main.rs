#![allow(dead_code)]
mod browser;
mod kana;
mod scoring;

use std::io::{stdin, stdout, Write};

//use browser::Browser;
use kana::{Translator, Word};
use scoring::{emojify, get_score, ALL_CORRECT};

use ahash::AHashMap;
use rand::seq::SliceRandom;

static VALID_GUESSES: &'static str = include_str!("data/validGuesses.txt");
static WORDLIST: &'static str = include_str!("data/wordlist.txt");

fn rank_guesses(valid_guesses: &Vec<Word>, possible_answers: &Vec<Word>) -> Vec<(Word, f32)> {
    let mut results: Vec<(Word, f32)> = Vec::new();
    let num_answers = possible_answers.len() as f32;

    for guess in valid_guesses.iter() {
        let mut map: AHashMap<u16, f32> = AHashMap::new();
        for target in possible_answers.iter() {
            let s = get_score(*guess, *target);
            match map.get(&s) {
                None => map.insert(s, 1f32),
                Some(n) => map.insert(s, *n + 1f32),
            };
        }

        let entropy: f32 = map.values().map(|x| f32::log2(num_answers / *x) * *x / num_answers).sum();

        //println!("{} {1:4.0}", tr.to_hiragana(*guess), entropy);

        results.push((*guess, entropy))
    }

    results.sort_by(|(_,a),(_,b)| b.partial_cmp(a).unwrap_or(std::cmp::Ordering::Equal));

    return results;
}

fn play<F: Fn(Word) -> u16>(valid_guesses: Vec<Word>, wordlist: Vec<Word>, submit: F) -> Option<(i32, Word)> {
    let tr = Translator::new();
    let starting_word = (tr.r("がくせい"), 6.7428894f32);

    let mut possible_answers = wordlist.clone();

    for i in 0..16 {
        let guess: Word;
        let guess_entropy: f32;
        if i == 0 {
            (guess, guess_entropy) = starting_word;
        } else {
            let best_guesses:Vec<(Word, f32)>;
            if possible_answers.len() < 3 {
                if possible_answers.len() == 0 {
                    panic!("No possible answers!");
                }
                best_guesses = rank_guesses(&valid_guesses, &possible_answers).iter()
                    .filter(|x| possible_answers.contains(&x.0))
                    .cloned().collect();
            } else {
                best_guesses = rank_guesses(&valid_guesses, &possible_answers);
            }
            guess = best_guesses[0].0;
            guess_entropy = best_guesses[0].1;
        }
        let score = submit(guess);
        possible_answers = possible_answers.iter()
            .filter(|x| get_score(guess, **x) == score)
            .cloned().collect();
        println!("{} {} ({:.0})\t| Possibilities: {}", emojify(score), tr.h(guess), guess_entropy, possible_answers.len());
        // for ans in possible_answers.iter() {
        //     println!("{} : {:04x}", tr.h(*ans), get_score(guess, *ans));
        // }

        if score == ALL_CORRECT {
            println!("Success! ({} guesses)", i+1);
            return Some((i + 1, guess));
        }
    }

    return None;
}

fn simulate_game(valid_guesses: Vec<Word>, wordlist: Vec<Word>) {
    let tr = Translator::new();
    let target = *wordlist.choose(&mut rand::thread_rng()).unwrap();

    println!("Target: {}", tr.h(target));

    let (_n, ans) = play(valid_guesses, wordlist, |guess| get_score(guess, target)).expect("play() returned None");

    if ans != target {
        panic!("final guess was not correct");
    }
}

fn interactive_game(valid_guesses: Vec<Word>, wordlist: Vec<Word>) {
    let tr = Translator::new();
    let (_n, _ans) = play(valid_guesses, wordlist, |guess| -> u16 {
        let s = input(&tr.h(guess));
        return u16::from_str_radix(&s.trim().chars().rev().collect::<String>(), 16).expect("parse error");
    }).expect("play() returned None");
}

fn input(prompt: &str) -> String {
    print!("{}", prompt);
    stdout().flush().expect("failed to clear stdout");
    let mut s = String::new();
    stdin().read_line(&mut s).unwrap();
    return s;
}

fn starting_words(valid_guesses: Vec<Word>, wordlist: Vec<Word>, only_wordlist: bool) {
    let tr = Translator::new();
    let starting_words = rank_guesses(&wordlist, &wordlist);
    for i in 0..50 {
        let (word, entropy) = starting_words[i];
        println!("{} {}", tr.to_hiragana(word), entropy)
    }
}

fn main() {
    let tr = Translator::new();
    let valid_guesses: Vec<Word> = tr.load_wordlist(&VALID_GUESSES);
    let wordlist: Vec<Word> = tr.load_wordlist(&WORDLIST);

    let choice = input("Select mode (S)im/(i)nt/(a)uto/(w)ords/(h)elp>");
    match choice.as_str() {
        "m" => interactive_game(valid_guesses, wordlist),
        "a" => panic!("Not implemented!"),
        "c" => starting_words(valid_guesses, wordlist, true),
        "h" => println!("Not implemented!"),
        &_ => simulate_game(valid_guesses, wordlist),
    }

    // print_statuses(get_score(tr.r("だそのの"), tr.r("たのえの")));

    return;

    //let b = Browser::new();

    //b.shutdown();
}
