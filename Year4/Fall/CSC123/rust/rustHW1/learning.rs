// Run the practice examples from this homework folder in PowerShell.
//
//   rustc --edition=2021 learning.rs -o "$env:TEMP\csc123-rust-learning.exe"
//   & "$env:TEMP\csc123-rust-learning.exe"
//
// Rust HW1 · Tutorial exercises
//
// Work down this guide in order. Read a section, trace the example by hand, then find its
// TODO in main.rs. Start with the Preliminary Hints. Source handout:
// https://cs.hofstra.edu/~cscccl/csc123/rust/rustasn1.html
//
// From this folder in PowerShell, build the check runner and run only the checkpoint you're
// working on. Rebuild after each edit. The remaining TODOs can stay in place.
//
// rustc --edition=2021 --test main.rs -o "$env:TEMP\csc123-rust-hw1.exe"
// & "$env:TEMP\csc123-rust-hw1.exe" q1_flap
// Preliminary hints
//
// A. Reverse by copying. With T: Copy, out.push(v[i]) can copy an element.
// Vec::len() returns usize, which is unsigned. Start at len and check i > 0
// before accessing i - 1. This also handles an empty vector. For a forward
// lookahead, i + 1 < v.len() avoids subtracting one from an empty length.
//
// B. Reverse by moving. Vec::pop() removes the last element and returns
// Some(value), or None if the vector is empty. It works for any T. All three
// forms below drain v into out in reverse order:
//
//     while !v.is_empty() { v.pop().map(|item| out.push(item)); }
//     while !v.is_empty() { out.push(v.pop().unwrap()); }
//     while let Some(item) = v.pop() { out.push(item); }
//
// The second form relies on the length check because unwrap panics on None.
// The third tests for Some and binds its value in the same step. In a function,
// a trailing expression such as out returns it. A semicolon discards that value.
//
// C. Reverse by borrowing. This is the model for flap.
//
//     fn flip<T>(v: &Vec<T>) -> Vec<&T> {
//         let mut out = Vec::new();
//         let mut i = v.len();
//         while i > 0 {
//             i -= 1;
//             out.push(&v[i]);
//         }
//         out
//     }
//
// If flip instead took ownership with v: Vec<T>, v would be dropped at the
// end of the function. References to its elements couldn't escape. With just
// one borrowed input, Rust infers the lifetime of the returned references.
//
// D. Compare two borrowed vectors. This intersection example returns borrows
// from the left vector and uses the right vector only for comparison.
//
//     fn intersection<'a, 'b, T: Eq>(
//         left: &'a Vec<T>,
//         right: &'b Vec<T>,
//     ) -> Vec<&'a T> {
//         let mut matches = Vec::new();
//         for first in left {
//             for second in right {
//                 if first == second {
//                     matches.push(first);
//                 }
//             }
//         }
//         matches
//     }
//
// 'a ties the output to left. 'b is independent. What would the return type
// need to account for if you pushed second? What happens with repeated values?
//
// 1. flap
//
// A `Vec<&T>` owns a list of references. The original vector still owns the elements. In the
// professor's `flip`, `&v[i]` borrows an element at index `i`. The return lifetime follows the
// only input borrow.
//
// Trace `[a,b,c,d,e]`. Write the indices for the left half, middle, and right half separately.
// Then repeat for six elements. Implement `flap` with its exact signature and no trait bounds.
// Test with `q1_flap`, which includes empty, even, and odd inputs.
// Expected results are [b,a,c,e,d] for [a,b,c,d,e] and [c,b,a,f,e,d] for
// [a,b,c,d,e,f]. Keep the center element in place for odd lengths.
// 2. union
//
// Here the result can borrow from either input. A shared lifetime parameter can express how
// long both inputs remain available. `Eq` gives you equality comparisons, and a slice lets you
// inspect a range of elements.
//
// Before coding, trace `[ab,cd,ab,xz]` and `[ef,ab,cd,gh]`. Mark duplicates within each input
// and across both inputs. Try a helper that counts how many times a target occurs in a
// slice of type &[T]. The slice &v[i..] covers index i through the end of v. Think about
// which slices to check before including a reference. Return each distinct value only once.
// The starter gives union a temporary signature so the harness can compile.
// Replace it with the generic signature you derive. Use only the required `Eq` bound and run
// `q2_union`.
// 2. Replace this temporary signature with your generic borrowed signature.
// 3a. Explain the transitive closure error
//
// A relation is a set of directed pairs. If it contains `(a,b)` and `(b,c)`, the transitive
// closure must also contain (a,c).
//
// The block below reproduces the failed attempt's borrowing pattern.
// To see the error, temporarily uncomment the block below, run the learning.rs build command above, then restore the block comment.
// Write your explanation in the 3a TODO in main.rs. Explain exactly which calls
// borrow friends, which borrow stays active, and why insertion is rejected.
/*
use std::collections::HashSet;
fn broken_transitive_closure(friends: &mut HashSet<(String, String)>) {
    let mut changed = true;
    while changed {
        changed = false;
        for (from, middle) in friends.iter() {
            for (next, to) in friends.iter() {
                if middle == next {
                    changed = friends.insert((from.clone(), to.clone())) || changed;
                }
            }
        }
    }
}
*/
// HashSet::insert reports whether a pair was newly added. Cloning individual
// strings is allowed for this exercise.
// 3b. Fix transitive closure
//
// Add newly inferred pairs to the same set until a pass finds no new pairs. Trace `a → b → c →
// d` and ask what each pass can discover. Consider when a pass is finished reading the set and
// when it can safely write. Run `q3b_transitive`.
// 3b. Add inferred pairs until the relation is transitively closed.
// 3c. Symmetric closure
//
// For each `(a,b)`, the set must also contain `(b,a)`. Trace a pair that already has its
// reverse and a self-pair. Keep the given generic bounds and avoid cloning the entire set. Run
// `q3c_symmetric`.
// 3c. Add reverse pairs without cloning the whole set.
// 3d. Transitive and symmetric closure
//
// The final relation must satisfy both rules. Trace `a → b` and `b → c`. What new paths appear
// once reverse edges exist? Add your own test inside `q3d_combined`, as the handout requires,
// and run it by name.
// 3d. Add pairs until the relation satisfies both closure properties.
// 4. apply_permutation
//
// `perm[i]` is the **source** index for output position `i`. For `[a,b,c,d,e]` and
// `[1,4,2,0,3]`, the first output is `b`. The function owns its input vector, but indexing
// alone can't move an arbitrary element out. The handout uses `Option<T>` slots and swapping
// so a slot can become empty after its value is moved. A permutation of length n
// uses each index from 0 to n - 1 once. Move the inputs into Vec<Option<T>> slots
// with push/pop. Use std::mem::swap to move each selected slot into its output
// position and while let to retrieve the values from the Options instead of unwrap.
// For the example above, the complete expected output is [b,e,c,a,d].
//
// Trace two moves with `Some` and `None` on paper. Implement the given signature with no
// bounds on `T`. Count the number of passes and make sure the worst case is O(n). Run
// `q4_permutation`.
// 4. Move elements into permutation order in worst-case O(n) time.
// Once all checks are ready, run the check executable without a filter to run them together.

fn flip<T>(values: &[T]) -> Vec<&T> {
    let mut reversed = Vec::new();
    let mut index = values.len();
    while index > 0 {
        index -= 1;
        reversed.push(&values[index]);
    }
    reversed
}

fn intersection<'a, T: Eq>(left: &'a [T], right: &[T]) -> Vec<&'a T> {
    let mut matches = Vec::new();
    for first in left {
        for second in right {
            if first == second {
                matches.push(first);
            }
        }
    }
    matches
}

fn reverse_by_moving<T>(values: &mut Vec<T>) -> Vec<T> {
    let mut reversed = Vec::new();
    while let Some(item) = values.pop() {
        reversed.push(item);
    }
    reversed
}

fn main() {
    let words = vec![
        String::from("oak"),
        String::from("elm"),
        String::from("ash"),
    ];
    println!("Borrowed reverse: {:?}", flip(&words));
    println!("Original vector: {words:?}");

    let other = vec![String::from("ash"), String::from("oak")];
    println!("Borrowed intersection: {:?}", intersection(&words, &other));

    let mut numbers = vec![1, 2, 3];
    println!("Reverse by moving: {:?}", reverse_by_moving(&mut numbers));
    println!("Source after moving: {numbers:?}");
}
