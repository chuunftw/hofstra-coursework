# Rust HW1 · Tutorial exercises

Work down this page in order. Read a section, trace the example by hand, then fill in its TODO in [main.rs](main.rs). Use the handout's Preliminary Hints as you work. [Professor's handout](https://cs.hofstra.edu/~cscccl/csc123/rust/rustasn1.html)

From this folder in PowerShell, build the check runner and run only the checkpoint you're working on. Rebuild after each edit. The remaining TODOs can stay in place.

```powershell
rustc --edition=2021 --test main.rs -o "$env:TEMP\csc123-rust-hw1.exe"
& "$env:TEMP\csc123-rust-hw1.exe" q1_flap
```

## 1. flap

A `Vec<&T>` owns a list of references. The original vector still owns the elements. In the professor's `flip`, `&v[i]` borrows an element at index `i`. The return lifetime follows the only input borrow.

Trace `[a,b,c,d,e]`. Write the indices for the left half, middle, and right half separately. Then repeat for six elements. Implement `flap` with its exact signature and no trait bounds. Test with `q1_flap`, which includes empty, even, and odd inputs.

## 2. union

Here the result can borrow from either input. A shared lifetime parameter can express how long both inputs remain available. `Eq` gives you equality comparisons, and a slice lets you inspect a range of elements.

Before coding, trace `[ab,cd,ab,xz]` and `[ef,ab,cd,gh]`. Mark duplicates within each input and across both inputs. Use the handout's counting hint to plan how you will avoid returning duplicates. The starter gives `union` a temporary signature so the harness can compile. Replace it with the generic signature you derive. Use only the required `Eq` bound and run `q2_union`.

## 3a. Explain the transitive closure error

A relation is a set of directed pairs. If it contains `(a,b)` and `(b,c)`, the transitive closure must also contain `(a,c)`. Compile the handout's failed attempt on its own to read the diagnostic. In the blank explanation next to `transitive_closure`, name the calls that create each borrow and identify where they overlap.

## 3b. Fix transitive closure

Add newly inferred pairs to the same set until a pass finds no new pairs. Trace `a → b → c → d` and ask what each pass can discover. Consider when a pass is finished reading the set and when it can safely write. Run `q3b_transitive`.

## 3c. Symmetric closure

For each `(a,b)`, the set must also contain `(b,a)`. Trace a pair that already has its reverse and a self-pair. Keep the given generic bounds and avoid cloning the entire set. Run `q3c_symmetric`.

## 3d. Transitive and symmetric closure

The final relation must satisfy both rules. Trace `a → b` and `b → c`. What new paths appear once reverse edges exist? Add your own test inside `q3d_combined`, as the handout requires, and run it by name.

## 4. apply_permutation

`perm[i]` is the **source** index for output position `i`. For `[a,b,c,d,e]` and `[1,4,2,0,3]`, the first output is `b`. The function owns its input vector, but indexing alone can't move an arbitrary element out. The handout uses `Option<T>` slots and swapping so a slot can become empty after its value is moved.

Trace two moves with `Some` and `None` on paper. Implement the given signature with no bounds on `T`. Count the number of passes and make sure the worst case is O(n). Run `q4_permutation`.

Once all checks are ready, run the check executable without a filter to run them together.
