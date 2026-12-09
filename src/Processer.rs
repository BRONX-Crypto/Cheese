use bitvec::prelude::*;
use crate::Lexer::Token;
use crate::Lexer::Token::*;
use crate::Lexer::PushMode;
use crate::Lexer::PushMode::*;
use crate::Lexer::LEOMode;
pub fn process(tokens: Vec<Token>) {
    let mut stack: BitVec<u8, Msb0> = BitVec::new();
    let mut IP = 0;
    while IP < tokens.len() {
    match tokens[IP] {
        nop => {
            IP += 1;
        },
        push(_) => {
            match &tokens[IP] {
                push(Msb(v)) => {
                        stack.push(*v);
                }
                push(Lsb(v)) => {
                        stack.insert(0, *v);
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
        copy(_) => {
            match tokens[IP] {
                copy(LEOMode::Msb) => {
                    let value = stack[stack.len() - 1];
                    stack.push(value);
                }
                _ => {
                    let value = stack[0];
                    stack.insert(0, value);
                }
            }
            IP += 1;
            continue;
        }
        swap(_) => {
            match tokens[IP] {
                swap(LEOMode::Msb) => {
                    let len = stack.len();
                    stack.swap(len - 1, len - 2)
                },
                _ => stack.swap(0, 1),
            }
            IP += 1;
            continue;
        }
        replace(_) => {                             match &tokens[IP] {                        replace(Msb(v)) => {          if stack.len() >= 1 { stack.pop(); }                                          stack.push(*v);                                              }                                      replace(Lsb(v)) => {                            if stack.len() >= 0 { stack.remove(0); }                    stack.insert(0, *v);                                                                         }                                      _ => (),                           }                                      IP += 1;                               continue;                          },
    }
}

    println!("stack: {:?}", stack);
}