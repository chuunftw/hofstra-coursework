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
        Plus(left, right) => compile_binary(left, right, "add", "ax"),
        Minus(left, right) => compile_binary(left, right, "sub", "ax"),
        Times(left, right) => compile_binary(left, right, "mult", "ax"),
        Divide(left, right) => compile_binary(left, right, "div", "ax"),
        Mod(left, right) => compile_binary(left, right, "div", "cx"),
        _ => eprintln!("ERROR: COMPILATION FAILED;"),
    }
}

fn compile_binary(left: &Expr, right: &Expr, instruction: &str, result_register: &str) {
    compile(left);
    compile(right);
    // The right operand is on top. AM16 takes the source before the destination.
    println!("pop bx");
    println!("pop ax");
    println!("{instruction} bx ax");
    println!("push {result_register}");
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
