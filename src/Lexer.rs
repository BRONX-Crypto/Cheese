use bitvec::prelude::*;
#[derive(Debug, Clone)]
pub enum Token {
    nop,
    push(PushMode),
    pop(LEOMode),
} use Token::*;
#[derive(Debug, Clone)]
pub enum PushMode {
    Msb(BitVec<u8, Msb0>),
    Lsb(BitVec<u8, Msb0>),
} use PushMode::*;
#[derive(Debug, Clone)]
pub enum LEOMode {
    Msb,
    Lsb,
}
pub fn Lex(vec: BitVec<u8, Msb0>) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut i = 0;
    const counter: usize = 1;
    while i < vec.len() {
    if vec[i] == false && !vec[i + 1] {
        tokens.push(nop);
        i += counter;
        continue;
    }
    if vec[i] == false && vec[i + 1] {
        i += counter;
        if vec[i] == false {
            i += 1;
            let mut v: BitVec<u8, Msb0> = BitVec::new();
            v.push(vec[i]);
            tokens.push(push(Msb(v)));
        }
        else {
            i += 1;
            let mut v: BitVec<u8, Msb0> = BitVec::new();
            v.push(vec[i]);
            tokens.push(push(Lsb(v)));
        }
        i += counter;
        continue;
    }
}
    tokens
}