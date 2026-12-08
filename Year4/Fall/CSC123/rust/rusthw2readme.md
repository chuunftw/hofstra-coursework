# Rust Homework 2

Complete [`twoway.rs`](twoway.rs), a two-way hash map. If you store `Monday ↔ 1`, you can look up either side using the other. Each item has one partner, and both maps must agree after every change.

## Walkthrough

1. Read the comments and trace how the two maps store a pair using `Rc`.
2. Read `forward_get`, then try writing `backward_get`.
3. Read `forward_remove`, then try writing `backward_remove`.
4. Finish `set`. Trace what happens when `Monday ↔ 1` and `Tuesday ↔ 2` already exist and you call `set("Monday", 2)`.
5. Run the professor’s test driver and explain the results together.

## Run it

From this folder in PowerShell:

```powershell
rustc twoway.rs -o twoway.exe
.\twoway.exe
```

[`TwowayMap` assignment instructions](https://cs.hofstra.edu/~cscccl/csc123/csc_7b_fc/target/doc/csc_7b_fc/twoway/struct.TwowayMap.html)
