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
Rust must know the types of all variables at compile time. 
### Data Types
There are many data types, but the most common is i32 for a signed 32 bit ingeger. Equivalent to a long in C or an int in Java.

| Length | Signed | Unsigned |
| --- | --- | --- |
| 8-bit | `i8` | `u8` |
| 16-bit | `i16` | `u16` |
| 32-bit | `i32` | `u32` |
| 64-bit | `i64` | `u64` |
| 128-bit | `i128` | `u128` |
| Arch-dependent | `isize` | `usize` |

Other data types in Rust are floats, booleans, and characters. Booleans are just single bits for true or false. Floats are default 64 bits, but can be defined otherwise:
```Rust
let x = 2.0; //f64
let y: f32 = 3.0 //f32
```
Characters are 4 bytes in size and represent a Unicode scalar value, meaning they represent more than just ASCII:
```Rust
let a = 'a';
let b: char = 'ℤ';
let c = '😻';
```

### Tuples

```Rust
let tup: (i32, i64, f32) = (500, 1000, 0.5);
let x = tup.0; // i32, 500 - Index by position
let (_, y, z) = tup; //unpack, ignore a member
```

### Arrays

```Rust
let arr = [1,2,3,4,5]; // Implicit i32 type, *FIXED* length 5
let arr2: [i32, 5] = [1,2,3,4,5]; //Explicit typing.
let threeRepeated = [3; 5]; // = [3,3,3,3,3]
let x = arr[0]; // Index array
```

### Mutability

By default, all variables are immutable. `mut` keyword changes that. `const` is an immutable variable that is evaluated at compile time (faster).

### Shadowing
Variables can be declared again after previously declared, with the new variable 'shadowing' the old until it leaves scope, in which case the old variable takes precedent again. 

This is useful for performing a few transformations on an immutable variable without having to change the mutability of the variable. 

Compiles:
```rust
let spaces = "   ";
let spaces = spaces.len();
```
Does not compile:
```rust 
let mut spaces = "   ";
spaces = spaces.len();
```
Fails due to inability to change mutable variable's type.


# Functions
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
Functions can be defined *after* they are used, as Rust scans the entire scope before resolving names.

### Arguments

```Rust
fn foo(x: i32, y: f32){
    println!("x = {x}, y = {y}");
} // Argument types MUST be declared.
```

### Statements and Expressions

Statements peform some action and do *not* return a value.

Expressions evaluate to a resultant value.

```Rust
let x = 6; // Statement
5 + 6; // Expression, will result in warning (unused_must_use)
// let x = (let y = 6); // ERROR! Not an expression!
fn foo() -> i32 {
    5 // returns a value (it's an expression)
    // 5; // does NOT return a value, as statements do not evaluate to anything!
}
```

# Syntax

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

Loops can be made with a `loop { ... }` expression, which infinitely loops. `break` can exit such loops. They can be labeled to be able to 'break' to them if needbe.
```Rust
'label_one: loop {
    //...
    loop {
        //...
        break 'label_one;
        //...
    }
    //...
}
```

### While

```Rust 
let mut i = 0;
while i <= 10 {
    print!("{} ", i * i);
    i += 1;
}
println!();
```

### For Loops
```Rust
let a: [i32; 5] = [1, 2, 3, 4, 5];
for item in a {
    print!("{} ", item);
}
println!();

for i in 0..5 {
    print!("{} ", a[i]);
}
println!();
```


### Match

`match` is a keyword that can be used to match a value against numerous 'stencils' and return value if true. Default cases can be represented by `_`.

Can match on ranges, multiple options, unpack a stencil, values with more conditions, and more. Always returns something, as Rust requires all cases to be defined. 

### If/Else

```Rust
let mut x = 5;
if x > 0 {
    x += 1;
} else {
    x -= 1
}
```