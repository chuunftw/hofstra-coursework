# Past Quizzes — CSC 123/252

- [Printed questions](#printed-questions)
- [Worked answer key](#worked-answer-key)

## Printed questions

### C++ quiz — Memory and ownership

For Questions 1–3, determine if each of the following C++ functions contains any memory errors. Describe each error.

**1.**

```cpp
void f1() {
    int* a = new int(1);
    int* b = new int(2);
    a = b;
    delete a;
}
```

**2.**

```cpp
int* f2() {
    int x = 1;
    int* a = new int(2);
    int* b = new int(3);
    delete a;
    a = &x;
    return b;
}
```

**3.**

```cpp
void f3() {
    unique_ptr<int> x = make_unique<int>(2);
    unique_ptr<int> y = make_unique<int>(3);
    x = y;
}
```

**4.** What are the "Rule of Tree" and the "Rule of Zero"?

**5.** Describe what happens during a "transfer of ownership" between unique pointers:

```cpp
a = move(b);
```

**6.** Give a specific example of something bad that can happen when `unique_ptr` are mixed with raw pointers (write code).

**7.** Is it possible to have a memory leak even with the exclusive use of `unique_ptr` and `make_unique` (with no raw pointers)?

**8.** Explain why references are safer than raw pointers.

### Rust quiz — Ownership and borrowing

For Questions 1–4, determine if each function would compile. If it would not, comment out exactly one line of code to make it compile. Do not add or change code.

**1.**

```rust
fn f1() {
    let mut v = vec![1,2,3];
    let bv = &v;
    for i in 0..v.len() {
        v[i] += 1;
    }
    println!("{:?}", bv);
}
```

**2.**

```rust
fn f2() {
    let v = vec![1,2,3];
    let w = v;
    for i in 0 .. v.len() {
        println!("{}", &v[i]);
    }
}
```

**3.**

```rust
fn f3() {
    let mut x = 1;
    let bx = &x;
    x += 1;
    println!("{}", bx);
}
```

**4.**

```rust
fn f4() {
    let mut x = 1;
    let mx = &mut x;
    *mx += 1;
    println!("{}",&x);
}
```

**5.** Determine if the following program would compile in Rust. If not, explain why.

```rust
fn f5() {
    let mut x = 1;
    let f = ||x;
    let mut g = || {
        let x0 = x;
        x = 2;
        println!("{}", f());
        x = x0;
    };
    g();
}
```

**6.** Does the following compile? If not, show how to fix it so it would compile and run. The for loop at the end should print `1 4 3 1`. Do not fix anything that doesn't require fixing.

```rust
fn f6() {
    let mut v = vec![1,2,3,4];

    v[1] = v[v.len()-1];

    v[v.len()-1] = v[0];

    for x in &v { print!("{} ", x); }
}
```

### F# quiz — Options and expression trees

Given:

```fsharp
open Option
let a = Some(8)
let b = Some(2)
let c:int option = None

let safediv x y = if y=0 then None else Some(x/y)
```

**1a.** What is the value of `a |> map(fun x -> x+1)`?

**1b.** What is the value of `c |> map (fun x -> x+1)`?

**1c.** What is the value of `a |> map (fun x -> b |> map (fun y -> x+y))`?

**1d.** What is the value of `a |> bind(fun x -> b |> map(fun y -> safediv x y))`?

**2.** Given:

```fsharp
type expr =
    | Val of int
    | Times of expr*expr
    | Divide of expr*expr
    | Neg of expr;;
```

Show how to write a function `eval` of type `expr -> Option<int>` that evaluates an expression into an option, avoiding division by zero.

### F# quiz — Functions, recursion, and lists

**1.** Write a curried version of `let g(x,y) = x+y+1`.

**1b.** Define a function `Curry` that transforms a non-curried function into a curried one. Its type should be `('a*'b -> 'c) -> ('a -> 'b -> 'c)`.

**2.** Determine the output of the following fragment and explain why.

```fsharp
let x = 1
let f y = x+y
let g() =
    let x = 2
    printfn "%d" (f 0)
g()
```

**3.** Explain the difference, if any, between the following fragments of code.

**a.**

```fsharp
match m with
| a::b::c when (a=b) -> printfn "first two are the same"
| _ -> printfn "something else"
```

**b.**

```fsharp
match m with
| a::b::c -> if (a=b) then printfn "first two are the same"
| _ -> printfn "something else"
```

If they are different, under what value of `m` will the difference show up?

**4.** Is the following function tail-recursive?

```fsharp
let factorial n = if n<2 then 1 else n*factorial(n-1)
```

**5.** Given the type of linked lists as:

```fsharp
type List<'T> = Nil | Cons of 'T*List<'T>;;
```

Define `forall`, which takes a predicate and a list and determines whether all elements of the list satisfy the predicate, returning true or false.

**5b.** Is your `forall` tail-recursive?

**6.** Given:

```fsharp
let safediv a b = if b=0 then None else Some(a/b)
let opt = Some 2;
```

What is the value of:

```fsharp
opt |> Option.map (fun x -> x+x)
    |> Option.map (fun y -> safediv 12 y)
```

**7.** If an array is passed to a function, is it passed a copy or a reference?

## Worked answer key

### C++ answers

**1. Memory leak.** After both allocations succeed, `a = b` overwrites the only pointer to the integer containing `1`. `delete a` frees the integer containing `2`. Both `a` and `b` then dangle until the function returns, but the code never dereferences or deletes either one again.

**2. No necessary memory error on successful allocation.** `delete a` frees the integer containing `2`. `a = &x` points to a live local variable and this pointer never escapes. `return b` returns the heap allocation containing `3`, which the caller must eventually free with `delete`. If the second allocation throws, the first allocation leaks because neither raw pointer provides automatic cleanup.

**3. Compile-time error.** `x = y` tries to call the deleted copy-assignment operator of `std::unique_ptr`. Ownership can be transferred with `x = std::move(y)` if that is the intent. [C++ draft on unique_ptr assignment](https://eel.is/c++draft/unique.ptr.single.asgn)

**4.** The printed “Rule of Tree” refers to the **Rule of Three**. If a class that manages a resource needs a custom destructor, copy constructor, or copy-assignment operator, it usually needs to define or deliberately disable the other two. The **Rule of Zero** favors using resource-managing members such as `std::vector` or `std::unique_ptr`, so the enclosing class can rely on the compiler-generated special member functions and their natural availability. [cppreference on the Rule of Three and Rule of Zero](https://en.cppreference.com/cpp/language/rule_of_three)

**5.** For distinct `std::unique_ptr` objects, move assignment destroys the object that `a` previously owned, if any. `a` takes ownership of what `b` previously held and `b` becomes empty. If `b` started empty, `a` ends empty too. The pointee stays at the same address. [C++ draft on unique_ptr assignment](https://eel.is/c++draft/unique.ptr.single.asgn)

**6.** A raw pointer obtained with `get()` can outlive the object owned by the smart pointer.

```cpp
#include <memory>

int bad_example() {
    auto owner = std::make_unique<int>(42);
    int* alias = owner.get();
    owner.reset();
    return *alias;  // Undefined behavior: the object has been freed.
}
```

**7. Yes.** Exclusive ownership still allows a cycle. Each node below has one owner, held by the other node.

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

Both local pointers end empty. When they leave scope, no outside owner starts the destruction of either node.

**8.** A valid C++ reference must bind to an object or function, and it cannot later be reseated. Those rules remove common raw-pointer mistakes such as leaving the pointer uninitialized, passing null where an object is required, or reassigning it to another target. A reference can still dangle if its referent’s lifetime ends.

### Rust answers

**1. Does not compile.** `bv` borrows `v` immutably until the final print, so `v[i] += 1` conflicts with that borrow. Comment out `println!("{:?}", bv);`. With its last use removed, the borrow can end before the loop. The function then increments the vector and prints nothing.

**2. Does not compile.** `let w = v;` moves the vector into `w`. A `Vec` does not implement `Copy`, so `v` cannot be used afterward. Comment out `let w = v;`. The loop then prints `1`, `2`, and `3` on separate lines.

**3. Does not compile.** `x += 1;` modifies `x` while `bx` still borrows it for the print. Comment out `x += 1;`. The function then prints `1`.

**4. Compiles and prints `2`.** The mutable borrow’s last use is `*mx += 1;`. It ends before `println!`, so `&x` can borrow `x` immutably for the print. [Rust Book on references and borrowing](https://doc.rust-lang.org/book/ch04-02-references-and-borrowing.html)

**5. Does not compile.** The closure `f` captures a shared borrow of `x`. Creating `g` requires a mutable capture of `x` because it assigns to `x`. That conflicts with the shared borrow, which is still live because `g` calls `f()`. Saving and restoring `x` does not remove the overlapping captures. [Rust Reference on closure capture](https://doc.rust-lang.org/reference/types/closure.html)

**6. Does not compile.** The first assignment works because Rust evaluates the right-hand side first. It copies the last integer before mutably indexing `v[1]`. On the second assignment, the left-hand side `v[v.len()-1]` requires mutable indexing while the index expression itself needs to borrow `v` immutably. Compute the index separately. [Rust Reference on assignment evaluation order](https://doc.rust-lang.org/reference/expressions/operator-expr.html#assignment-expressions)

```rust
fn f6() {
    let mut v = vec![1,2,3,4];

    v[1] = v[v.len()-1];

    let last = v.len()-1;
    v[last] = v[0];

    for x in &v { print!("{} ", x); }
}
```

After the first assignment the vector is `[1, 4, 3, 4]`. After the second it is `[1, 4, 3, 1]`. The unchanged loop prints `1 4 3 1` with a trailing space.

### F# answers — Options and expression trees

| Question | Value | Why |
| --- | --- | --- |
| 1a | `Some 9` | `map` adds one to the value inside `Some 8`. |
| 1b | `None` | `map` skips the function for `None`. |
| 1c | `Some (Some 10)` | The inner `map` returns `Some 10`. The outer `map` wraps that option in another `Some`. |
| 1d | `Some (Some 4)` | `safediv 8 2` returns `Some 4`. The inner `map` adds a layer. The outer `bind` adds no layer, so the result still has two. |

[FSharp.Core Option module](https://fsharp.github.io/fsharp-core-docs/reference/fsharp-core-optionmodule.html)

**2.** Evaluate the operands first. `Option.bind` propagates `None` and lets division return an option directly.

```fsharp
let rec eval (expression: expr) : Option<int> =
    let evalBoth combine left right =
        eval left
        |> Option.bind (fun x ->
            eval right |> Option.bind (fun y -> combine x y))

    match expression with
    | Val n -> Some n
    | Times (left, right) ->
        evalBoth (fun x y -> Some (x * y)) left right
    | Divide (left, right) ->
        evalBoth safediv left right
    | Neg inner ->
        eval inner |> Option.map (fun n -> -n)
```

This uses the quiz’s `safediv`. For example, `eval (Neg (Divide (Val 8, Val 2)))` gives `Some (-4)`. `eval (Times (Val 3, Divide (Val 8, Val 0)))` gives `None` because the failed division propagates outward.

### F# answers — Functions, recursion, and lists

**1.**

```fsharp
let g x y = x + y + 1
```

Call it with `g 2 3`. A partial call such as `g 2` returns a function that still takes `y`.

**1b.**

```fsharp
let Curry f x y = f (x, y)
```

`Curry f` accepts its arguments one at a time, then passes them to `f` in a tuple.

**2.** It prints `1`. F# uses static scoping. Inside `f`, `x` refers to the outer binding `let x = 1` that was visible where `f` was defined. The binding inside `g` is local to `g`.

**3.** The difference shows up when `m` has at least two elements and the first two differ, for example `[1; 2]`.

- In **a**, the failed guard makes matching continue to `_`, which prints `something else`.
- In **b**, the list already matched `a::b::c`, so F# enters that branch. The condition is false and the branch prints nothing.
- If the first two elements are equal, both print `first two are the same`. If there are fewer than two elements, both print `something else`.

**4. No.** As printed, the standalone definition also needs `let rec` to refer to itself. With `rec` added, the recursive call still has to return before the multiplication by `n`, so the call is outside tail position.

**5.**

```fsharp
let rec forall predicate items =
    match items with
    | Nil -> true
    | Cons (head, tail) ->
        if predicate head then forall predicate tail
        else false
```

`Nil` returns `true` because there is no counterexample. Each nonempty node either fails immediately or continues with its tail.

**5b. Yes.** When the predicate succeeds, the recursive call directly supplies the function’s return value. There is no operation waiting for it to finish.

**6. `Some (Some 3)`.** The first `map` converts `Some 2` to `Some 4`. The second `map` applies `safediv 12 4`, which returns `Some 3`, and wraps that in another `Some`.

**7.** The function receives a copy of the reference to the same array object. The elements are shared with the caller, so updating an element in the function is visible to the caller. The array itself is not copied. [Microsoft Learn on F# arrays](https://learn.microsoft.com/en-us/dotnet/fsharp/language-reference/arrays)
