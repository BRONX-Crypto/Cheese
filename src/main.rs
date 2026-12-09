mod Lexer;
mod Processer;
use bitvec::prelude::*;
use crate::Lexer::Lex;
use crate::Processer::process;
fn main() {
    const v: u8 = 6;
    println!("cheese {v}");
    let vec: BitVec<u8, Msb0> = bitvec![u8, Msb0; 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 0, 0, 0];
    let tokenized = Lex(vec);
    println!("{:?}", tokenized.clone());
    process(tokenized);
}