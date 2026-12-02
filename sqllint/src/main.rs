use crate::keywords::{KEYWORDS, RESERVED};

mod keywords;
pub mod lexer;
fn main() {
    println!("Hello, world!");
    let mut cnt = 0;
    for words in KEYWORDS {
        cnt += 1;
    }
    let mut cnt2 = 0;
    for words in RESERVED {
        cnt2 += 1;
    }
    println!("{cnt} {cnt2}")
}
