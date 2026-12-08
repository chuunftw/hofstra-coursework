# CSC123 Rust homework handoff

## Where to start

Ryan is ready to begin HW1 at the Preliminary Hints in [rustHW1/learning.rs](rustHW1/learning.rs), then Question 1, `flap`. No assignment solutions have been written. Start with one short explanation and one prediction question, then wait for Ryan to respond. Work through the exercises in order. Let Ryan write each solution and review it when asked. Share the full answer if Ryan explicitly asks for it.

This file lives in `Year4/Fall/CSC123/rust` in the `hofstra-coursework` checkout. Use the local learning files for the assignment instructions, examples, and commands. The numbered lessons in `rustlearning/` are optional reference.

## HW1 · Rust tutorial exercises

- Read and run [learning.rs](rustHW1/learning.rs). It covers copying, moving, borrowing, lifetimes, and the intentionally broken closure example.
- Edit [main.rs](rustHW1/main.rs). This is a standalone Rust file. Work in this order: `flap`, `union`, explain the transitive-closure compiler error, fix transitive closure, symmetric closure, combined closure with a student-written check, and `apply_permutation`.
- Preserve the handout's signatures and trait bounds. The current `union` signature is temporary. The assignment asks Ryan to derive the generic borrowed signature with only `Eq`. The permutation must work without trait bounds and run in worst-case O(n).
- Compile the test runner and filter it by exercise so other TODOs can stay unfinished. The starter compiles with `--test`, but solution checks are expected to fail until implemented.

From the `rust` folder in PowerShell:

```powershell
Set-Location rustHW1
rustc --edition=2021 learning.rs -o "$env:TEMP\csc123-hw1-learning.exe"
& "$env:TEMP\csc123-hw1-learning.exe"
rustc --edition=2021 --test main.rs -o "$env:TEMP\csc123-hw1-checks.exe"
& "$env:TEMP\csc123-hw1-checks.exe" q1_flap
```

Other filters, in order: `q2_union`, `q3b_transitive`, `q3c_symmetric`, `q3d_combined`, `q4_permutation`. Rebuild the runner after editing.

## HW2 · Expression-tree compiler

- Start after HW1. [learning.rs](rustHW2/learning.rs) is a standalone runnable stack trace and includes setup commands, the AM16 instruction reference, and VM instructions.
- Edit [src/main.rs](rustHW2/src/main.rs). Cargo uses this entry point. `Val` and `Neg` are provided. The remaining TODOs are `Plus`, `Minus`, `Times`, `Divide`, and `Mod`.
- Compile child expressions before the parent. Each subtree leaves one result on the stack. Check source/destination order carefully for subtraction and division. The guide includes small expected results and a compound expression that should produce 59.
- The Cargo manifest expects the professor's `csc_7b_fc` checkout in `CSC123/csc_7b_fc`. It is absent at that location as of this handoff. Setup can wait until HW2. Follow the inline PowerShell and WSL commands then. Submit only HW2's `src/main.rs` for that assignment.

## What has been verified

Both learning files compiled and ran with `rustc`. The HW1 test runner compiled and listed six checks. In a temporary checkout of the professor's crate, the HW2 starter emitted the expected assembly for `7` and `-7`. The WSL VM ran the supplied sample with `tos=12` and the generated negation program with `tos=-7`. The five HW2 TODOs and HW1 solutions are still open.
