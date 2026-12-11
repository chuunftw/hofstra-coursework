# CSC123 Final Study Guide

Work through these topics in the same order as [[Group Study]]. For each one, practice explaining what the code does and why before you check a solution. The final emphasizes Rust and C++ after the midterm, with earlier material on scoping and dispatch. For F#, focus on reading and tracing code. [[Study Guide Solved]]

## 1. C++ ownership and memory management

Ownership tells you which object or piece of code is responsible for freeing a resource. RAII puts that responsibility in an object whose destructor runs when its lifetime ends. Start by tracing who owns each allocation before and after an assignment, then follow what gets destroyed at scope exit.

- A leak occurs when an allocation is never freed. A pointer or reference dangles when the object it refers to has already been destroyed. Double deletion occurs when two cleanup paths try to free the same allocation.
- Copying a raw pointer copies an address. Moving a `unique_ptr` transfers ownership. A `shared_ptr` keeps an object alive, while a `weak_ptr` observes it without extending its lifetime. Think about what happens when owners form a cycle.
- The Rule of Three asks you to consider the destructor, copy constructor, and copy assignment together. The Rule of Zero uses members that already manage their resources. For vectors, distinguish reallocation, which invalidates all element references and iterators, from an append without reallocation, which still invalidates the old end iterator.

## 2. Rust moves, copies, and borrowing

Rust tracks who owns each value and who can access it. Assigning a `String` or a `Vec<T>` usually transfers ownership. Assigning a `Copy` value such as an `i32` leaves the original usable.

- A shared borrow `&T` permits shared access. A mutable borrow `&mut T` requires exclusive access. To diagnose a conflict, mark where each borrow starts, where it is last used, and which operation requires a new borrow.
- An array has fixed length. A vector can grow. A slice borrows a sequence of elements. An iterator over a shared reference can keep the collection borrowed throughout the loop, so check that borrow before attempting to mutate or grow the collection.

## 3. Rust lifetimes

A lifetime describes how long a reference remains valid. In a function signature, lifetime annotations relate the output reference to the input that supplies the data. They do not keep a local value alive.

- With two borrowed inputs, ask whether the result can come from either one. If it can, the returned reference must be usable within a lifetime both input borrows support.
- If the function creates and owns the data locally, consider returning the owned value. If it borrows caller-owned data, show that relationship in the signature.

## 4. Rust smart pointers and interior mutability

Use `Box<T>` for one owned value behind a pointer. A recursive type such as a linked list can put its next node behind a `Box`, giving the enclosing node a finite size. Use `Rc<T>` when multiple parts of a single-threaded program need to own the same value.

- `RefCell<T>` allows mutation through a shared reference and checks its borrowing rules at runtime. A shared borrow guard must be dropped before a mutable borrow can succeed.
- With `Rc<RefCell<T>>`, cloning the `Rc` gives another owner of the same cell. Trace which guards are alive at each borrow call to predict whether the code will panic.

## 5. Option and Result

`Option<T>` represents a value that may be absent. `Result<T, E>` represents success or failure and preserves the error. In both cases, first identify what the callback returns.

- Use `map` when the callback returns a plain value. Use `and_then` when the callback already returns the same kind of wrapper. For example, mapping a function that returns an option can give you `Some(Some(value))`.
- Practice with `map`, `and_then`, and pattern matching. The general exam guide excludes `unwrap` and ordinary `if` statements on monads. Rust’s `if let` and `while let` are allowed unless the individual question also rules out pattern matching.

## 6. Static vs. dynamic scoping

Static scoping looks up a free variable in the environment where the function was defined. Dynamic scoping searches the active callers. If a function defined next to `x = 10` is called inside a function with its own `x = 20`, trace which binding each rule uses.

- A temporary assignment can reproduce the output for a particular example under static scoping. The rule for finding the binding stays the same.
- In Rust, check whether one closure already borrows a variable when another closure tries to mutate it.

## 7. Closures and capture

A closure uses values from its surrounding environment. Read its body and ask whether it reads a capture, changes it, or consumes it. This tells you how the closure can be called.

- `Fn` can be called through a shared reference. `FnMut` needs mutable access to the closure. A closure that consumes a captured value may be callable only once through `FnOnce`.
- A `move` closure takes its captures by value and can still implement `Fn`. Each closure expression has its own type. If two branches return different closures, consider using a single closure with the branch inside or returning a boxed trait object.

## 8. Static vs. dynamic dispatch

Dispatch is about which implementation runs. In Java, overload resolution uses the declared argument types to choose the method signature. Overriding can then use the receiver’s runtime class to select the implementation for that signature.

- A Rust generic function with one `T` for two parameters expects the same concrete type for both. When the compiler specializes a generic function for a concrete type, it can usually resolve its trait calls at compile time.
- A Rust trait object such as `&dyn Shape` accepts different implementations behind the same interface. Calls to trait methods go through a vtable at runtime.

## 9. F# pattern matching and expression trees

Read a `match` from top to bottom. Ask which shapes of value each pattern accepts. If a matching pattern has a false `when` guard, continue to the next case. An `if` inside a selected branch is evaluated within that branch.

- In an expression tree, trace from the root. A leaf returns its value. An operator node recursively evaluates its children and applies its operation.
- Compare adding a node type with adding an operation. In the class-based example, adding a node can mean adding a class. In the F# union example, adding an operation can mean writing a separate function that matches the existing node types.

## 10. Zero-overhead abstractions in C++ and Rust

An abstraction can make code easier to express while still compiling to the cost of equivalent hand-written code. A C++ template or a Rust generic function can specialize for a concrete type, making direct calls and inlining possible.

For an exam explanation, name the abstraction, describe what the compiler can determine, and identify what still happens at runtime. Trait objects provide runtime dispatch, and `RefCell` provides runtime borrow checking. Those mechanisms solve different problems and have corresponding costs.
