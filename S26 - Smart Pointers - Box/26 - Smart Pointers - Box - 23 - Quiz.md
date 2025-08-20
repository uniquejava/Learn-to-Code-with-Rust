What keyword is required to define a trait object?

`Deref`
`Error`
`dynamic`
! `dyn`

---

What keyword precedes a block where the developer acknowledges the possibility of risky code?

`malloc`
`risky`
! `unsafe`
`check`

---

What trait adds support for the dereference operator (`*`) on a type?

`Box`
! `Deref`
`Debug`
`Error`

---

True or False: A String is a smart pointer.

! True
False

---

What trait do all error types in Rust implement?

! `Error`
`Deref`
`Copy`
`Clone`

---

What is wrong with the following code?

```rust
fn main() -> Result<String, dyn MyTrait> {}
```
The order of the concrete types should be reversed.
The `main` function cannot return a value.
! A trait object cannot exist unless it is wrapped in a `Box`.
There is nothing wrong with the code.

---

What trait enables the definition of cleanup behavior when a type is deallocated?

`Clone`
`Copy`
`Error`
! `Drop`

---

True or False: A Vector is a smart pointer.

! True
False

---

A coworker asks for help in getting this code to compile. What is wrong with the code?

```rust
#[derive(Debug)]
enum LinkedList {
    Empty,
    Node { value: i32, next: LinkedList },
}
```
We cannot have one enum variant with data and another one without data.
There is no need to implement the `Debug` trait.
! The compiler will not allow a recursive data structure without some indirection (reference, `Box`, etc).
We should replace the `Debug` trait with the `Copy` trait to make the enum work.

---

What Rust feature converts a reference of one type to a reference of another type to satisfy a function signature?

Trait objects
! Deref coercion
Trait implementations
Smart pointers