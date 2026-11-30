use csc_7b_fc::Expr::*;
use csc_7b_fc::{lex, parse, Expr};

pub fn compile(e: &Expr) {
    match e {
        Val(x) => println!("push {}", x),
        Neg(a) => {
            compile(a);
            println!("push 0");
            println!("pop bx");
            println!("pop ax");
            println!("sub ax bx");
            println!("push bx");
        }
        Plus(_left, _right) => todo!("Compile addition"),
        Minus(_left, _right) => todo!("Compile subtraction"),
        Times(_left, _right) => todo!("Compile multiplication"),
        Divide(_left, _right) => todo!("Compile the quotient"),
        Mod(_left, _right) => todo!("Compile the remainder"),
        _ => eprintln!("ERROR: COMPILATION FAILED;"),
    }
}

fn main() {
    let mut input = String::from("0");
    std::env::args().nth(1).map(|s| {
        input = String::from(s);
    });
    let tokens = lex(input.trim());
    let exp = parse(&tokens);
    exp.map(|e| {
        compile(&e);
    });
}
