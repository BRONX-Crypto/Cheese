use bitvec::prelude::*;
#[derive(Debug, Clone)]
pub enum Token {
    nop,
    push(PushMode),
    pop(LEOMode),
    copy(LEOMode),
    swap(LEOMode),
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
    const counter: usize = 3;
    while i < vec.len() {
    if vec[i] == false && !vec[i + 1] && !vec[i+2] {
        tokens.push(nop);
        i += counter;
        continue;
    }
    else if vec[i] == false && !vec[i + 1] && vec[i+2] {
        i += counter;
        if vec[i] == false {
            let mut v: BitVec<u8, Msb0> = BitVec::new();
            i += 1;
            v.push(vec[i]);
            tokens.push(push(Msb(v)));
        }
        else {
            let mut v: BitVec<u8, Msb0> = BitVec::new();
            i += 1;
            v.push(vec[i]);
            tokens.push(push(Lsb(v)));
        }
        i += 1;
        continue;
    }
    if vec[i] == false && vec[i + 1] && !vec[i+2] {
        i += counter;
        if vec[i] == false {
        tokens.push(pop(LEOMode::Msb));
        }
        else {
            tokens.push(pop(LEOMode::Lsb));
        }
        i += 1;
        continue;
    }
    if !vec[i] && vec[i+1] && vec[i+2] {
        i += counter;
        if vec[i] == false {
            tokens.push(copy(LEOMode::Msb));
        }
        else {
            tokens.push(copy(LEOMode::Lsb));
        }
        i += 1;
        continue;
    }
    if vec[i] && !vec[i+1] && !vec[i+2] {
        i += counter;
        if vec[i] == false {
            tokens.push(swap(LEOMode::Msb));
        }
        else {
            tokens.push(swap(LEOMode::Lsb));
        }
        i += 1;
        continue;
    }
}
    tokens
}