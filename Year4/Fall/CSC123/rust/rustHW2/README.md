# Rust HW2 · Expression-tree compiler

Start this after HW1. Follow the compiler handout, then edit [src/main.rs](src/main.rs). The professor's starter already handles `Val` and `Neg`. [Compiler handout](https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/index.html) · [Starter source](https://github.com/chuckcscccl/csc_7b_fc/blob/main/src/main.rs)

## 1. Set up the dependency

From `CSC123`, clone the professor's base crate so it sits alongside the `rust` folder. This folder already has a Cargo manifest with the matching local dependency. If you already have the base crate elsewhere, point the manifest at it.

```powershell
git clone https://github.com/chuckcscccl/csc_7b_fc.git
Set-Location rust/rustHW2
cargo build
cargo run -- '7'
cargo run -- '-7'
```

Read the [vm16 instructions](https://github.com/chuckcscccl/csc_7b_fc/tree/main/vm16) in the base crate and build the C++ VM before checking assembly execution.

## 2. Read the provided cases

The lexer makes tokens, the parser builds an `Expr` tree, and `compile` emits one AM16 instruction per line. A node such as `Plus` holds two child expressions. Postorder means compiling the children before emitting the instruction for their parent. Each completed subtree leaves one value on top of the stack.

Trace `Neg(Val(7))` with a paper stack and registers. Write down the stack after each push and pop, then identify which register receives the subtraction result. Compare against the assembly printed by the starter.

## 3. Fill the binary cases one at a time

The TODOs cover the five binary arithmetic variants in the [Expr API](https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/enum.Expr.html). Trace a small example before implementing each case.

| Case | Try | Expected VM result |
| --- | --- | --- |
| `Plus` | `2+3` | 5 |
| `Minus` | `5-3` | 2 |
| `Times` | `3*4` | 12 |
| `Divide` | `9/2` | 4 |
| `Mod` | `9%2` | 1 |

The stack pops the most recently pushed value first. AM16 arithmetic uses source then destination, so trace the operand order especially carefully for subtraction and division. Division puts the quotient in the destination register and the remainder in `cx`. Confirm which result each case should push.

## 4. Verify and submit

Print a compound expression's assembly with `cargo run -- '3*20-9%2'`. Its expected VM result is 59. To save assembly as a plain text file from PowerShell, use:

```powershell
cargo run --quiet -- '3*20-9%2' | Set-Content -Encoding ascii program.am16
```

Run the file using the invocation in the professor's VM instructions. Submit only your `src/main.rs`.
