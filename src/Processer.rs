use bitvec::prelude::*;
use crate::Lexer::Token;
use crate::Lexer::Token::*;
use crate::Lexer::PushMode;
use crate::Lexer::PushMode::*;
use crate::Lexer::LEOMode;
pub fn process(tokens: Vec<Token>) {
    let mut stack: BitVec<u8, Msb0> = BitVec::new();
    let mut IP = 0;
    println!("h");
    while IP < tokens.len() {
    match tokens[IP] {
        nop => {
            IP += 1;
        },
        push(_) => {
            match &tokens[IP] {
                push(Msb(v)) => {
                    for x in &*v {
                        stack.push(*x);
                    }
                }
                push(Lsb(v)) => {
                    for x in &*v {
                        stack.insert(0, *x);
                    }
                }
                _ => (),
            }
            IP += 1;
            continue;
        },
        pop(_) => {
            match tokens[IP] {
                pop(LEOMode::Msb) => stack.pop(),
                _ => Some(stack.remove(0)),
            };
            IP += 1;
            continue;
        },
    }
}

    println!("stack: {:?}", stack);
}