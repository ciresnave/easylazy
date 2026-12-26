# EasyLazy - Lazy initialization made easy

_NOTE: Do not use this! [LazyCell](https://doc.rust-lang.org/std/cell/struct.LazyCell.html) has been standardized and is better!_

Looking at the available options for lazy initialization, I found that the most
required jumping through odd, unnecessary hoops. EasyLazy aims to make lazy
initialization of a variable lightweight and easy.

EasyLazy has only a few requirements:

- T must implement Clone
- T must implement Default
- The Lazy variable must be mutable so that it can be initialized
- The calculation must be Send and Sync

The calculation runs on the first call to `get` or `get_mut`, not in `new`, and
its result is kept. `get` returns a clone of the value and `get_mut` returns
`&mut T`; both need a mutable `Lazy<T>`. If the calculation panics, nothing is
kept and the next call runs it again.

`Lazy<T>` requires both `Clone` and `Default` of `T`, though it never produces a default value. Its
only functions are `new`, `get` and `get_mut`, and it implements no `Debug`, `Clone`, `Default` or
`Deref`. The crate is `no_std`, needs `alloc`, and needs Rust 1.58.1 or newer.

`new(calculation: Box<dyn Fn() -> T + Send + Sync>)` takes a boxed `'static` `Fn` closure: a `move` closure that owns what it
uses is fine, one that borrows a local is not. In a struct field or signature the
type is `Lazy<T>`. `new` is not `const`, so it cannot initialise a `static` directly.
`Lazy<T>` is `Send` when `T` is, and `Sync` when `T` is.

## Usage

```toml
[dependencies]
easylazy = "0.3"
```

```rust
use easylazy::Lazy;
let mut my_lazy_variable = Lazy::new(Box::new(|| 10));
// my_lazy_variable is uninitialized here
assert_eq!(my_lazy_variable.get(), 10);
*my_lazy_variable.get_mut() = 20;
assert_eq!(my_lazy_variable.get(), 20);
```
