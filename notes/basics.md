# Cargo vs rustc
Generally it is better to use Cargo, as it more clearly describes and maintains dependencies, which are frequently used in more complicated projects.

`cargo new path/to/directory`

makes a `src/` folder and `Cargo.toml` file in the `directory`. 

`cargo run -p directory`

runs the project defined by the files generated/made in the `directory/` folder. This only works if the root workspace `Cargo.toml` contains a `members` field that includes the directory that `directory` is in (i.e. `"path/to/*"`). The `directory` `Cargo.toml` must also have its name equal to the directory it resides in. 

# More Cargo stuff
The `Cargo.toml` file defines broad version requirements and specifications for what a project needs, whereas `Cargo.lock` is an *automatically* generated file that snapshots what exact dependencies Cargo used to resolve it. 

`cargo check` can be used to see if a project compiles without having to `cargo build` the whole thing, which can take (much) longer. 

Iterative testing still fares best with `cargo run`, which builds+runs the project. It also caches previous builds and runs those in the case that the source files remain unchanged.

# Building for release

`cargo build --release` compiles the code and places the result in `target/release` instead of `target/debug`. Do this when testing runtimes of code. To debug runtimes of code, just add `--release` to the end of a `cargo run` command. 

However, `time` records build times, so pre-building `cargo build --release` and then timing executable runs via `time ./target/release/project` is required. 

# Variable Types
There are many variable types, but the most common is i32 for a signed 32 bit ingeger. Equivalent to a long in C or an int in Java.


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