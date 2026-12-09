use bitvec::prelude::*;
use crate::Lexer::Token;
use crate::Lexer::Token::*;
use crate::Lexer::PushMode;
use crate::Lexer::PushMode::*;
pub fn process(tokens: Vec<Token>) {
    let mut stack: BitVec<u8, Msb0> = BitVec::new();
    let mut IP = 0;
    match tokens[i] {
        nop => {
            IP += 1;
        }
        push(_) => {
            match tokens[i] {
                push(Msb(v)) => {
                    for x in *v {
                        stack.push(*x);
                    }
                }
                push(Lsb(v)) => {
                    for x in *v {
                        stack.insert(0, *x);
                    }
                }
            }
            IP += 1;
            continue;
        }
    }
    println!("stack: {:?}", stack);
}