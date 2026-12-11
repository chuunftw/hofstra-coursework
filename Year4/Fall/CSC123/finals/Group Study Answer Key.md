# Group Study Answer Key

Use with [[Group Study]]. The 14 Fall 2025 questions keep their 90 original points. The original 10 free points are now scored review questions. Four additional checks are unscored. The instructor grading key was unavailable. Obvious transcription errors were fixed, and the scoping question focuses on ordinary Rust closure captures.

## 1. C++ ownership and memory management

### Answer 1 (6 points)

Two objects can each have a unique owner and still form an ownership cycle.

```cpp
#include <memory>
#include <utility>

struct Node {
    std::unique_ptr<Node> next;
};

void leak() {
    auto first = std::make_unique<Node>();
    auto second = std::make_unique<Node>();

    first->next = std::move(second);
    first->next->next = std::move(first);
}
```

Each node now owns the other, and both local pointers are empty. When `leak()` exits, no owner outside the cycle can start destruction. Both allocations leak.

### Answer 2 (8 points)

- **a. Yes, a leak whenever the allocation succeeds.** `B = A` overwrites the only pointer to the new array. The function returns the incoming pointer value. The address of the new array is lost.
- **b. No necessary memory error.** `A` is a local copy of the incoming pointer. `A = B` leaves any pointer held by the caller untouched. The function returns the new allocation, which the caller can free with `delete[]`. Whether the caller properly manages the original storage and the returned array depends on how it calls the function.

### Answer 3 (6 points)

```cpp
#include <memory>

void double_ownership() {
    auto owner = std::make_unique<int>(42);
    int* raw = owner.get();
    std::unique_ptr<int> second_owner(raw);
}
```

`get()` exposes the address while `owner` still owns the object. Creating `second_owner` from that address gives two smart pointers responsibility for the same allocation. Both attempt to delete it at scope exit, so the second deletion causes undefined behavior.

### Answer 4 (6 points)

- **a. C++ compiles, then has undefined behavior.** The range-for saves iterators. A `push_back` that reallocates invalidates all of them. Even without reallocation, it invalidates the old end iterator that the loop uses. The loop has no guaranteed result. [C++ draft, vector modifiers](https://eel.is/c++draft/vector.modifiers)
- **b. Java compiles and throws `ConcurrentModificationException`.** The first `v.add(x)` appends `1` and structurally changes the list outside the iterator. The iterator detects the change when it tries to get the next element. A single thread is enough. [Java SE 21, ArrayList](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/util/ArrayList.html)
- **c. Rust fails to compile.** `for x in &v` holds an immutable borrow while iterating, and `v.push(*x)` requires a mutable borrow of the same vector. Copying the integer with `*x` leaves the loop’s borrow in place. [Rust error E0502](https://doc.rust-lang.org/error_codes/E0502.html)

### Answer 5 (8 points)

```cpp
#include <memory>
#include <utility>

template<typename T>
void f(std::unique_ptr<T[]> A, std::unique_ptr<T[]>& B, int length) {
    for (int i = 0; i < length; ++i) {
        B[i] = std::move(A[i]);
    }
}
```

Call it with `f(std::move(A), B, length)`. The function takes ownership of the source allocation and its local `A` deletes the array when the function exits. `B` remains owned by the caller. This works for move-assignable types, including move-only types, and requires that both arrays have space for the requested number of elements.

### Answer 6 (unscored)

The Rule of Three says that if a resource-owning class needs a custom destructor, copy constructor, or copy assignment operator, consider all three together. Define or disable copying consistently. The Rule of Zero uses resource-managing members so the enclosing class can rely on compiler-generated special members. `shared_ptr` keeps an object alive. `weak_ptr` observes it without keeping it alive and can obtain a temporary owner with `lock()` if it still exists. A weak back-reference can break a cycle of strong owners.

## 2. Rust moves, copies, and borrowing

### Answer 7 (5 points)

**It fails to compile.** Each iteration creates a mutable borrow through `v[i-1]` and stores it in `m`. Those borrows stay live because `m` is returned. On the next iteration, indexing asks to borrow `v` mutably again while an earlier borrow is still active. The compiler does not prove that the indices from successive iterations refer to distinct elements. [Rust error E0499](https://doc.rust-lang.org/error_codes/E0499.html)

### Answer 8 (6 points)

**a. Does not compile.** The final `println!` uses `first`, so the shared borrow of `v` remains active across `v.push(...)`, which needs a mutable borrow. Comment out the final print to end the borrow before the push. The modified function prints `ef`. [Rust error E0502](https://doc.rust-lang.org/error_codes/E0502.html)

```rust
// println!("{}", first);
```

**b. Does not compile.** `let second = v[1];` tries to move a non-`Copy` `String` out through indexing. Comment out that line. `pop()` can remove and return the last element because it updates the vector to account for the removal. The loop prints `ab` and then `cd` on separate lines. [Rust error E0507](https://doc.rust-lang.org/error_codes/E0507.html)

```rust
// let second = v[1];
```

### Answer 9 (8 points)

**It fails to compile.** `s.iter()` shares an immutable borrow of the set for the duration of the loop, while `s.insert(...)` needs a mutable borrow. Copy the reversed pairs into a separate vector first. The iteration ends before `s.extend` mutates the set. Pairs already in the set remain single entries.

```rust
use std::collections::HashSet;
use std::hash::Hash;

fn sym_closure<T: Copy + Eq + Hash>(s: &mut HashSet<(T, T)>) {
    let reversed: Vec<(T, T)> = s.iter().map(|(a, b)| (*b, *a)).collect();
    s.extend(reversed);
}
```

## 3. Rust lifetimes

### Answer 10 (5 points)

**It fails to compile because the return reference has no inferred lifetime.** The elided lifetimes of `A` and `B` are distinct. Any returned reference could come from either vector. Give both inputs and the returned references a shared lifetime so the result may be used only while both input borrows are valid. No trait bounds or body changes are needed. [Rust lifetime elision rules](https://doc.rust-lang.org/reference/lifetime-elision.html)

```rust
fn union<'a, T>(A: &'a Vec<T>, B: &'a Vec<T>) -> Vec<&'a T>
{
    let mut U: Vec<&T> = Vec::new();
    for x in A { U.push(x); }
    for x in B { U.push(x); }
    return U;
}
```

## 4. Rust smart pointers and interior mutability

### Answer 11 (6 points)

**Select a. Select g as well if “error handling” in the question means recoverable error handling.** The professor’s intended grading for g is unconfirmed.

| Choice | Answer | Why |
| --- | --- | --- |
| a | True | `RefCell<T>` checks the borrowing rules for its contents at runtime. A conflicting `borrow_mut()` panics. |
| b | False | Ordinary tail-recursive calls have no guaranteed tail-call optimization in Rust. |
| c | False | Safe Rust can leak memory, for example through a cycle of strong `Rc` pointers. |
| d | False | A local struct can live on the stack. `Box<T>` is one way to put a value on the heap. |
| e | False | `Copy` has no method to override. A type can customize its explicit `Clone::clone` implementation, while implicit copying follows Rust’s built-in behavior. |
| f | False | Strong `Rc` pointers can form cycles. Each node can keep the other node’s strong count above zero. |
| g | Wording-dependent | Rust uses types such as `Result` for recoverable errors and lacks conventional try/catch exceptions. It also has `panic!` and can catch some unwinding panics with `catch_unwind`, so “only” is too broad if it includes all error mechanisms. |
| h | False | Both are statically and strongly typed. The statement gives no specific type-system rule in which Rust accepts what F# rejects. |
| i | False | The Rule of Zero favors composing classes from members that manage their own resources so the class can use compiler-generated special member functions. |
| j | False | The first claim is false on its own. Shared references `&T` implement `Copy`. Exclusive references `&mut T` do not. |

[Rust Book on errors](https://doc.rust-lang.org/book/ch09-00-error-handling.html) · [`catch_unwind`](https://doc.rust-lang.org/std/panic/fn.catch_unwind.html) · [`RefCell`](https://doc.rust-lang.org/book/ch15-05-interior-mutability.html) · [Reference cycles](https://doc.rust-lang.org/book/ch15-06-reference-cycles.html) · [`Copy`](https://doc.rust-lang.org/std/marker/trait.Copy.html)

For this practice test, accept a well-justified reading of choice g. The original grading is unconfirmed.

### Answer 12 (1 point)

- **a.** Compiles and prints `value inside the cell: 6`. Both `Rc` handles share one cell. The temporary mutable guard is dropped after the increment, before the shared borrow begins.
- **b.** Compiles and panics at `borrow_mut()`. The shared guard `borrow` is still live. The new mutable borrow is rejected at runtime before any mutation.

Award half a point for each verdict and explanation.

### Answer 13 (unscored)

The recursive variant embeds another complete `Lst<T>`, so the compiler cannot give `Lst<T>` a finite size. Use `Cell(T, Box<Lst<T>>)` to store a fixed-size owning pointer in the node.

## 5. Option and Result

### Answer 14 (8 points)

```rust
let Sum = X.and_then(|x| Y.map(|y| x + y));
```

If `X` is `None`, `and_then` skips the closure and returns `None`. If `X` is `Some(x)`, `Y.map` returns `Some(x + y)` when `Y` is `Some(y)` and `None` otherwise.

### Answer 15 (1 point)

- First expression: `Some (Some 10)`. The inner `map` returns `Some 10`; the outer `map` wraps it.
- Second expression: `Some (Some 4)`. The division returns `Some 4`, the inner `map` wraps it, and the outer `bind` returns that result directly.

Award half a point for each result.

### Answer 16 (2 points)

~~~rust
fn div(x: f64, y: f64) -> Result<f64, &'static str> {
    inverse(y).map(|reciprocal| x * reciprocal)
}
~~~

One point for taking the inverse of `y` and one point for mapping the success value while preserving the original `Err` and following the restrictions.

## 6. Static vs. dynamic scoping

### Answer 17 (8 points)

**Rust rejects the direct translation below at compile time.**

```rust
fn main() {
    let mut pi = 314159;
    let area = |radius: i32| pi * radius * radius;

    let mut dynscope = |r: i32| { // E0502: conflicting mutable capture of pi
        let savedpi = pi;
        pi = 0;
        let result = area(r);
        let quotient = result / 100000;
        println!("\nAccording to your program, area(51) is {}", quotient);
        pi = savedpi;
    };

    dynscope(51);
    println!("your planet is still doomed");
}
```

Creating `area` borrows `pi` immutably. That borrow remains live because `dynscope` calls `area(r)`. Creating `dynscope` needs a mutable borrow of the same `pi` because the closure assigns to it at `pi = 0;` and later restores it at `pi = savedpi;`. Rust reports the conflict at the `let mut dynscope = |r: i32| {` closure expression and points to the assignment that requires the mutable capture. A plain `let mut` variable can still be reassigned when there is no conflicting borrow. This example uses ordinary closure captures of a plain integer. Interior-mutability types such as `Cell<T>` follow different rules. [Rust closure capture rules](https://doc.rust-lang.org/reference/types/closure.html) · [Rust error E0502](https://doc.rust-lang.org/error_codes/E0502.html)

### Answer 18 (1 point)

**Static scoping prints `5`.** The function uses the outer `y = 2` in its definition environment. **Dynamic scoping prints `3`.** The active caller’s binding has `y = 0`. Award half a point for each correctly explained result.

## 7. Closures and capture

### Answer 19 (2 points)

**a.** Each closure expression has a distinct concrete type. `impl Fn` in a return position requires a single concrete return type across both branches. The closures also need to own the captured arguments to outlive the function. Either of these fixes is valid:

~~~rust
fn make_closure(x: i32, y: i32) -> impl Fn(i32) -> i32 {
    move |z| if x < y { x + z } else { x + y + z }
}
~~~

~~~rust
fn make_closure(x: i32, y: i32) -> Box<dyn Fn(i32) -> i32> {
    if x < y {
        Box::new(move |z| x + z)
    } else {
        Box::new(move |z| x + y + z)
    }
}
~~~

**b.** `Fn(&mut T)` can be called through a shared reference to the closure and gets an exclusive reference to its argument. `FnMut(&T)` can mutate its captured state through a mutable reference to the closure, while its argument is a shared reference. A closure that consumes a non-`Copy` capture can be `FnOnce` only. Moving captures into the closure does not by itself make it `FnOnce` only.

Award one point for each part.

## 8. Static vs. dynamic dispatch

### Answer 20 (5 points)

**The call does not type-check.** The single type parameter `T` means both arguments must have the same concrete type. Passing `&c1` makes `T` a `Circle`, so `&r1` would also have to be a `&Circle`. Implementing the same trait lets each type satisfy the `Shape` bound independently. It does not make a `Circle` and a `Rectangle` the same type.

The problem assumes a compatible distance method for the same-type case.

### Answer 21 (1 point)

It prints `1`. Java selects the overload `f(A)` from the declared argument type. If a subclass of the receiver overrides that selected signature, Java can choose the overriding implementation at runtime.

### Answer 22 (unscored)

`f` is generic and normally uses static dispatch for a concrete `T`. `g` accepts a trait object for any compatible implementation passed through `&dyn Shape`. Calls to its trait methods dispatch through the trait object’s vtable at runtime. Both functions are statically type-checked.

## 9. F# pattern matching and expression trees

### Answer 23 (5 points)

- **Java makes a new expression kind easier to add.** For subtraction, add a `Minus` class implementing `expr` with its own `eval()`. The `Num`, `Plus`, and `Mult` classes need no edits.
- **F# makes a new operation on the existing expression kinds easier to add.** For example, add a separate recursive `countNodes` function with cases for `Num`, `Plus`, and `Mult`. The `expr` union and `eval` stay as written. In the Java design shown, placing the new operation on the interface would require editing the interface and each implementing class.

### Answer 24 (unscored)

For `m = [1; 2]`, **a** prints `something else`: the guard fails and matching continues to the wildcard. **b** prints nothing: that branch has already matched. Both print `first two are the same` if the first two elements are equal and `something else` for lists shorter than two elements.

## 10. Zero-overhead abstractions in C++ and Rust

### Answer 25 (2 points)

A zero-overhead abstraction aims to avoid extra runtime work compared with an equivalent hand-written implementation. For example, a C++ function template or Rust generic function can be specialized for a concrete type at compile time, letting the compiler generate a direct call or inline it. Mechanisms with different semantics can have costs, such as vtable dispatch through `dyn Trait` or runtime borrow checks in `RefCell`. Award one point for the principle and one point for a concrete example.

## Question sources

| Group Study | Source |
| --- | --- |
| 1 | [[Old Final 2025 Solved]] Q4 |
| 2 | [[Old Final 2025 Solved]] Q6 |
| 3 | [[Old Final 2025 Solved]] Q7 |
| 4 | [[Old Final 2025 Solved]] Q11 |
| 5 | [[Old Final 2025 Solved]] Q12 |
| 6 | [[Study Guide Solved]] Q4c and smart-pointer topics |
| 7 | [[Old Final 2025 Solved]] Q2 |
| 8 | [[Old Final 2025 Solved]] Q8 |
| 9 | [[Old Final 2025 Solved]] Q10 |
| 10 | [[Old Final 2025 Solved]] Q3 |
| 11 | [[Old Final 2025 Solved]] Q1 |
| 12 | [[Study Guide Solved]] Q15b–c |
| 13 | [[Study Guide Solved]] Q10 |
| 14 | [[Old Final 2025 Solved]] Q5 |
| 15 | [[All Past Quizzes]], F# options Q1c–d |
| 16 | [[Study Guide Solved]] Q13b |
| 17 | [[Old Final 2025 Solved]] Q14 |
| 18 | [[Study Guide Solved]] Q3 |
| 19 | [[Final Nightmare Solved]] Q11 and [[Study Guide Solved]] Q18 |
| 20 | [[Old Final 2025 Solved]] Q13 |
| 21 | [[Scary Test Solved]] Q5 |
| 22 | [[Study Guide Solved]] Q20 |
| 23 | [[Old Final 2025 Solved]] Q9 |
| 24 | [[All Past Quizzes]], F# functions and lists Q3 |
| 25 | [[Study Guide Solved]], zero-overhead topic prompt |
