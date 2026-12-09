mod Lexer;
use bitvec::prelude::*;
use crate::Token;
use crate::Token::*;
fn main() {
    const v: u8 = 0;
    let vec: BitVec<u8, Msb0> = bitvec![u8, Msb0; 0, 1, 1];
    let tokenized = Lex(vec);
    println!("{:?}", Lex);
    println!("cheese {v}");
}