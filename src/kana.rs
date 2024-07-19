use std::collections::HashMap;

pub type Kana = u16;

pub const WORDLEN: usize = 4;
pub type Word = [Kana; WORDLEN];

pub const ZERO: Kana = 0;
pub const ZERO_WORD: Word = [ZERO, ZERO, ZERO, ZERO];

static KANADATA: [(char, char, u16); 82] = [
    ('わ', 'ワ', 0b0000_000_0_0),
    ('ら', 'ラ', 0b0001_000_0_0),
    ('や', 'ヤ', 0b0010_000_0_0),
    ('ま', 'マ', 0b0011_000_0_0),
    ('は', 'ハ', 0b0100_000_0_0),
    ('な', 'ナ', 0b0101_000_0_0),
    ('た', 'タ', 0b0110_000_0_0),
    ('さ', 'サ', 0b0111_000_0_0),
    ('か', 'カ', 0b1000_000_0_0),
    ('あ', 'ア', 0b1001_000_0_0),
    ('り', 'リ', 0b0001_001_0_0),
    ('み', 'ミ', 0b0011_001_0_0),
    ('ひ', 'ヒ', 0b0100_001_0_0),
    ('に', 'ニ', 0b0101_001_0_0),
    ('ち', 'チ', 0b0110_001_0_0),
    ('し', 'シ', 0b0111_001_0_0),
    ('き', 'キ', 0b1000_001_0_0),
    ('い', 'イ', 0b1001_001_0_0),
    ('る', 'ル', 0b0001_010_0_0),
    ('ゆ', 'ユ', 0b0010_010_0_0),
    ('む', 'ム', 0b0011_010_0_0),
    ('ふ', 'フ', 0b0100_010_0_0),
    ('ぬ', 'ヌ', 0b0101_010_0_0),
    ('つ', 'ツ', 0b0110_010_0_0),
    ('す', 'ス', 0b0111_010_0_0),
    ('く', 'ク', 0b1000_010_0_0),
    ('う', 'ウ', 0b1001_010_0_0),
    ('れ', 'レ', 0b0001_011_0_0),
    ('め', 'メ', 0b0011_011_0_0),
    ('へ', 'ヘ', 0b0100_011_0_0),
    ('ね', 'ネ', 0b0101_011_0_0),
    ('て', 'テ', 0b0110_011_0_0),
    ('せ', 'セ', 0b0111_011_0_0),
    ('け', 'ケ', 0b1000_011_0_0),
    ('え', 'エ', 0b1001_011_0_0),
    ('を', 'ヲ', 0b0000_100_0_0),
    ('ろ', 'ロ', 0b0001_100_0_0),
    ('よ', 'ヨ', 0b0010_100_0_0),
    ('も', 'モ', 0b0011_100_0_0),
    ('ほ', 'ホ', 0b0100_100_0_0),
    ('の', 'ノ', 0b0101_100_0_0),
    ('と', 'ト', 0b0110_100_0_0),
    ('そ', 'ソ', 0b0111_100_0_0),
    ('こ', 'コ', 0b1000_100_0_0),
    ('お', 'オ', 0b1001_100_0_0),
    ('ゃ', 'ャ', 0b0010_000_0_1),
    ('ぱ', 'パ', 0b0100_000_0_1),
    ('ば', 'バ', 0b0100_000_1_0),
    ('だ', 'ダ', 0b0110_000_1_0),
    ('ざ', 'ザ', 0b0111_000_1_0),
    ('が', 'ガ', 0b1000_000_1_0),
    ('ぁ', 'ァ', 0b1001_000_0_1),
    ('ー', 'ー', 0b1100_110_0_0),
    ('ぴ', 'ピ', 0b0100_001_0_1),
    ('び', 'ビ', 0b0100_001_1_0),
    ('ぢ', 'ヂ', 0b0110_001_1_0),
    ('じ', 'ジ', 0b0111_001_1_0),
    ('ぎ', 'ギ', 0b1000_001_1_0),
    ('ぃ', 'ィ', 0b1001_001_0_1),
    ('ゔ', 'ヴ', 0b1010_010_1_0),
    ('ゅ', 'ュ', 0b0010_010_0_1),
    ('ぷ', 'プ', 0b0100_010_0_1),
    ('ぶ', 'ブ', 0b0100_010_1_0),
    ('っ', 'ッ', 0b0110_010_0_1),
    ('づ', 'ヅ', 0b0110_010_1_0),
    ('ず', 'ズ', 0b0111_010_1_0),
    ('ぐ', 'グ', 0b1000_010_1_0),
    ('ぅ', 'ゥ', 0b1001_010_0_1),
    ('ん', 'ン', 0b1011_101_0_0),
    ('ぺ', 'ペ', 0b0100_011_0_1),
    ('べ', 'ベ', 0b0100_011_1_0),
    ('で', 'デ', 0b0110_011_1_0),
    ('ぜ', 'ゼ', 0b0111_011_1_0),
    ('げ', 'ゲ', 0b1000_011_1_0),
    ('ぇ', 'ェ', 0b1001_011_0_1),
    ('ょ', 'ョ', 0b0010_100_0_1),
    ('ぽ', 'ポ', 0b0100_100_0_1),
    ('ぼ', 'ボ', 0b0100_100_1_0),
    ('ど', 'ド', 0b0110_100_1_0),
    ('ぞ', 'ゾ', 0b0111_100_1_0),
    ('ご', 'ゴ', 0b1000_100_1_0),
    ('ぉ', 'ォ', 0b1001_100_0_1),
];

pub struct Translator {
    kana_map: HashMap<char, Kana>,
    to_hira_map: HashMap<Kana, char>,
    to_kata_map: HashMap<Kana, char>,
}

impl Translator {
    pub fn new() -> Translator {
        let mut kana_map: HashMap<char, Kana> = HashMap::new();
        let mut to_hira_map: HashMap<Kana, char> = HashMap::new();
        let mut to_kata_map: HashMap<Kana, char> = HashMap::new();

        for (hira, kata, val) in KANADATA {
            kana_map.insert(hira, val);
            to_hira_map.insert(val, hira);
            kana_map.insert(kata, val);
            to_kata_map.insert(val, kata);
        }

        return Translator {
            kana_map,
            to_hira_map,
            to_kata_map,
        };
    }

    pub fn to_hiragana(&self, word: Word) -> String {
        return self.to_kana(word, &self.to_hira_map);
    }

    pub fn _to_katakana(&self, word: Word) -> String {
        return self.to_kana(word, &self.to_kata_map);
    }

    fn to_kana(&self, word: Word, charmap: &HashMap<Kana, char>) -> String {
        let mut s: String = String::new();

        for n in word.iter() {
            let v = charmap.get(n);
            if v.is_some() {
                s.push(*v.unwrap());
            } else {
                s.push('#');
            }
        }

        return s;
    }

    pub fn read(&self, string: &str) -> Result<Word, char> {
        let mut word: Word = ZERO_WORD;

        let mut chars = string.chars();
        for i in 0..WORDLEN {
            let c = chars.next().expect("word is too short");
            let n = self.kana_map.get(&c);
            if n.is_none() {
                //println!("invalid kana: {}", c);
                return Err(c);
            }
            word[i] = *n.unwrap();
        }

        return Ok(word);
    }

    pub fn r(&self, string: &str) -> Word {
        return self
            .read(string)
            .expect(&format!("r() call failed: {}", string));
    }

    pub fn h(&self, word: Word) -> String {
        return self.to_hiragana(word)
    }

    pub fn load_wordlist(&self, words: &str) -> Vec<Word> {
        let lines = words.trim().lines();
        let words: Vec<Word> = lines
            .map(|l| self.read(l))
            .filter(|w| w.is_ok())
            .map(|w| w.unwrap())
            .collect();
        return words;
    }
}
