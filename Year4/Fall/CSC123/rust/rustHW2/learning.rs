// Run the practice examples from this homework folder in PowerShell.
//
//   rustc --edition=2021 learning.rs -o "$env:TEMP\csc123-rust-learning.exe"
//   & "$env:TEMP\csc123-rust-learning.exe"
//
// Rust HW2 · Expression-tree compiler
//
// Start this after HW1. Read this guide, then edit the TODOs in src/main.rs. The professor's
// starter already handles `Val` and `Neg`. [Compiler
// handout](https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/index.html) · [Starter source](https://github.com/chuckcscccl/csc_7b_fc/blob/main/src/main.rs)
//
// 1. Set up the dependency
//
// From `CSC123`, clone the professor's base crate so it sits alongside the `rust` folder.
// This folder already has a Cargo manifest with the matching local dependency. If you
// already have the base crate elsewhere, point the manifest at it.
//
// git clone https://github.com/chuckcscccl/csc_7b_fc.git
// Set-Location rust/rustHW2
// cargo build
// cargo run -- '7'
// cargo run -- '-7'
//
// Build the VM using g++ inside WSL (Linux). The VM uses POSIX getline.
// Run these commands from rust/rustHW2 in PowerShell:
//
//     Push-Location ../../csc_7b_fc/vm16
//     wsl g++ -include cstdint fponeasm.cpp vmfplusone.cpp -o vm16
//     wsl sh -c 'tr -d "\r" < sample.am16 | ./vm16'
//     Pop-Location
//
// The tr command strips Windows carriage returns before the VM reads them.
// The current sample multiplies 3 by 4 and should end with tos=12. tos means top of stack.
//
// 2. Read the provided cases
//
// The lexer makes tokens, the parser builds an `Expr` tree, and `compile` emits one AM16
// instruction per line. A node such as `Plus` holds two child expressions. Postorder means
// compiling the children before emitting the instruction for their parent. Each completed
// subtree leaves one value on top of the stack.
//
// Trace `Neg(Val(7))` with a paper stack and registers. Write down the stack after each
// push and pop, then identify which register receives the subtraction result. Compare
// against the assembly printed by the starter.
//
// AM16 reference
//
// Registers are ax, bx, and cx. The stack is last in, first out.
// push src places a value on top. pop dst removes it and stores it in dst.
// add, sub, mult, and div take source first, destination second.
// The destination must be a register. A source can be a register or number.
// sub ax bx means bx = bx - ax. Division puts the quotient in the
// destination and the remainder in cx. When cx is the destination, the
// remainder is retained. For instance, div bx ax with ax=9 and bx=2
// leaves ax=4 and cx=1.
//
// Val holds an i32. Neg holds one Box<Expr>. Each binary operator holds two.
// Box gives recursive children a fixed-size handle. compile takes &Expr,
// so matching borrows the children and a borrowed Box can be passed to
// compile as &Expr. For 2+3*4, the root is Plus, with Val(2) and a Times
// subtree. Both children must finish before the parent emits arithmetic.
// Trace the pushes and pops for 5-3 before choosing which register receives
// the subtraction. The result of every subtree belongs on top of the stack.
//
// 3. Fill the binary cases one at a time
//
// The TODOs cover the five binary arithmetic variants in the [Expr
// API](https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/enum.Expr.html). Trace a small example before implementing each case.
//
// | Case | Try | Expected VM result |
// | --- | --- | --- |
// | `Plus` | `2+3` | 5 |
// | `Minus` | `5-3` | 2 |
// | `Times` | `3*4` | 12 |
// | `Divide` | `9/2` | 4 |
// | `Mod` | `9%2` | 1 |
//
// The stack pops the most recently pushed value first. AM16 arithmetic uses source then
// destination, so trace the operand order especially carefully for subtraction and
// division. Division puts the quotient in the destination register and the remainder in
// `cx`. Confirm which result each case should push.
//
// 4. Verify and submit
//
// Print a compound expression's assembly with `cargo run -- '3*20-9%2'`. Its expected VM
// result is 59. To save assembly as a plain text file from PowerShell, use:
//
// cargo run --quiet -- '3*20-9%2' | Set-Content -Encoding ascii program.am16
//
// wsl sh -c 'tr -d "\r" < program.am16 | ../../csc_7b_fc/vm16/vm16'
//
// The VM trace should end with tos=59. Submit only your `src/main.rs`.

fn main() {
    // This traces the provided Neg example using a Rust vector as a stack.
    // Change operand and predict the output before running it again.
    let operand = 7;
    let mut stack = vec![operand];
    println!("After compiling Val({operand}): {stack:?}");
    stack.push(0);
    println!("After push 0: {stack:?}");
    let mut bx = stack.pop().expect("the push supplied bx");
    let ax = stack.pop().expect("the child result supplied ax");
    println!("After the two pops: ax={ax}, bx={bx}, stack={stack:?}");
    bx -= ax;
    stack.push(bx);
    println!("After sub ax bx and push bx: {stack:?}");
}
