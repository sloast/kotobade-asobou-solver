#![allow(dead_code)]

use std::collections::HashMap;

//use browser::Browser;
use crate::kana::{Kana, Word, WORDLEN};
use nohash_hasher::{BuildNoHashHasher, NoHashHasher};

static STATUSES: [&'static str; 6] = [
    "absent",
    "consonant",
    "vowel",
    "present",
    "close",
    "correct",
];

pub const ALL_CORRECT: u16 = 0x5555;

const CONS_MASK: u16 = 0b1111_000_0_0;
const VOWEL_MASK: u16 = 0b0000_111_0_0;
const VOICED_MASK: u16 = 0b0000_000_1_0;
const SMALL_MASK: u16 = 0b0000_000_0_1;
const CLOSE_MASK: u16 = 0b1111_111_0_0;

const HINTS_ENABLED: bool = true;

pub fn get_score(guess: Word, target: Word) -> u16 {
    let mut ret: u16 = 0;
    let mut map: HashMap<u16, u8, std::hash::BuildHasherDefault<NoHashHasher<u16>>> =
        HashMap::with_capacity_and_hasher(7, BuildNoHashHasher::default());

    for i in 0..WORDLEN {
        let g: Kana = guess[i];
        let t: Kana = target[i];
        if g == t {
            ret = set(ret, i, 5);
        } else if g & CLOSE_MASK == t & CLOSE_MASK && HINTS_ENABLED {
            ret = set(ret, i, 4);
        } else {
            match map.get(&g) {
                None => map.insert(t, 1),
                Some(n) => map.insert(t, *n + 1),
            };
        }
    }

    for i in 0..WORDLEN {
        if val_at(ret, i) != 0 {
            continue;
        }
        let g: Kana = guess[i];
        match map.get(&g) {
            Some(n) => {
                if *n > 0 {
                    ret = set(ret, i, 3);
                    map.insert(g, *n - 1);
                    continue;
                }
            }
            None => {}
        }
        let t: Kana = target[i];
        if g & VOWEL_MASK == t & VOWEL_MASK && HINTS_ENABLED {
            ret = set(ret, i, 2);
        } else if g & CONS_MASK == t & CONS_MASK && HINTS_ENABLED {
            ret = set(ret, i, 1);
        }
    }

    return ret;
}

const fn set(score: u16, position: usize, val: u16) -> u16 {
    return score | (val << (position * 4));
}

pub const fn val_at(score: u16, position: usize) -> u16 {
    return score >> (position * 4) & 7;
}

pub fn to_statuses(score: u16) -> [&'static str; WORDLEN] {
    let mut statuses: [&'static str; WORDLEN] = ["", "", "", ""];

    for i in 0..WORDLEN {
        statuses[i] = STATUSES[usize::from(val_at(score, i))];
    }

    return statuses;
}

pub fn print_score(score: u16) {
    println!(
        "{} {} {} {}",
        val_at(score, 0),
        val_at(score, 1),
        val_at(score, 2),
        val_at(score, 3)
    );
}

pub fn print_statuses(score: u16) {
    print!("{:?}", to_statuses(score));
}

const EMOJIS: [&str; 6] = [
    "❌",
    "🛗",
    "🔛",
    "🟨",
    "🟢",
    "🟩",
];

pub fn emojify(score: u16) -> String {
    let mut ret: String = String::new();

    for i in 0..WORDLEN {
        let val = val_at(score, i);
        ret.push_str(EMOJIS[val as usize]);
    }

    return ret;
}
