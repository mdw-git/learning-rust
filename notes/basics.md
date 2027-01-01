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