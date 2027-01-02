# Cargo
### Cargo vs rustc
Generally it is better to use Cargo, as it more clearly describes and maintains dependencies, which are frequently used in more complicated projects.

`cargo new path/to/directory`

makes a `src/` folder and `Cargo.toml` file in the `directory`. 

`cargo run -p directory`

runs the project defined by the files generated/made in the `directory/` folder. This only works if the root workspace `Cargo.toml` contains a `members` field that includes the directory that `directory` is in (i.e. `"path/to/*"`). The `directory` `Cargo.toml` must also have its name equal to the directory it resides in. 

### Cargo running + filenames
The `Cargo.toml` file defines broad version requirements and specifications for what a project needs, whereas `Cargo.lock` is an *automatically* generated file that snapshots what exact dependencies Cargo used to resolve it. 

`cargo check` can be used to see if a project compiles without having to `cargo build` the whole thing, which can take (much) longer. 

Iterative testing still fares best with `cargo run`, which builds+runs the project. It also caches previous builds and runs those in the case that the source files remain unchanged.

### Crates + Cargo file information

Crates are Rust's version of packages/imports that can be used in code. They must be defined in the `[dependencies]` section of the corresponding `Cargo.toml` file with a valid name and version number. 

Ex:

```toml
[dependencies]
rand = "0.10.1"
```


### Documentation

Documentation for crates in current project and functions within crates can be accessed via `cargo doc --open`. Opens in browser.

### Building for release

`cargo build --release` compiles the code and places the result in `target/release` instead of `target/debug`. Do this when testing runtimes of code. To debug runtimes of code, just add `--release` to the end of a `cargo run` command. 

However, `time` records build times, so pre-building `cargo build --release` and then timing executable runs via `time ./target/release/project` is required. 

# Variables
Variables are defined with the `let` keyword, followed by a name.
### Types of Variables
There are many variable types, but the most common is i32 for a signed 32 bit ingeger. Equivalent to a long in C or an int in Java.

### Mutability

By default, all variables are immutable. `mut` keyword changes that. 

# Syntax
### fn
represents a function
```rust
fn main() {
}
```
can represent return type via arrow
```rust
fn function_i32() -> i32 {
    return 4;
    // i32 return function
}
```
it is typically better to avoid using 'return', and instead just use the feature where the last statement in scoped brackets represent a return value in rust:
```rust
fn function_i32() -> i32 {
    4
}
```

### I/O
`println!` is a Rust macro to print to the screen.

`std::io::stdin()` reads from std input. The `read_line(...)` function belongs to the standard input handle, and takes whatever is in the input and *append* it to the end of whatever is in `()`. 

### Result

`Result` is an enum that encodes error handling information, having two potential values: `Ok` and `Err`. These originate from functions such as `read_line`. `Ok` contains the generated value, and `Err` contains information about the error. Rust will throw warnings if possible errors from `Result`s aren't acknowledged. The right way to suppress such warnings is to write error-handling code.

### Ranges

Ranges allow iteration over values in Rust. Many types of ranges exist and are requested by methods, but the most common are bounded inclusive/exclusive:
```rust
start..end // Inclusive start, exclusive end
start..=end // Inclusive start, inclusive end
```
Other types exist that are unbounded in one or more directions. All ranges fall into the `std::ops::*` types. 

Iterating backwards can be done with `.rev()` and stepping more than 1 can be done with `.step_by(n)`. These are functions of Ranges which return another Range.

# Control Flow

### Loops

Loops can be made with a `loop { ... }` expression, which infinitely loops. `break` can exit such loops.

### Match

`match` is a keyword that can be used to match a value against numerous 'stencils' and return value if true. Default cases can be represented by `_`.

Can match on ranges, multiple options, unpack a stencil, values with more conditions, and more. Always returns something, as Rust requires all cases to be defined. 