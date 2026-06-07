# Rust learning

Using resources :

- [https://rust-lang.org/learn/](https://rust-lang.org/learn/)

# Useful commands 

- `cargo new <name>` : creates a rust package
- `cargo build --release` : builds in release mode
- `cargo run` : compiles and run 
- `cargo run -- arg1 arg2 ..` : to compile/run with provided arguments
- `cargo check` : checks for syntax error, does not compile
- `cargo doc --open`: builds the doc of the project and view it (may need to manually run firefox on the file)
- `cargo add ...` : adds a dependency

Dependencies are locked with the `Cargo.lock` the first time we build. If we need to update the dependencies, we run `cargo update`.

# Specific concepts

A cheatsheet on rust is available at [https://cheats.rs/](https://cheats.rs/).

- shadowing : be carful, redeclaring a variable in a curly brace will redefine it only locally. When we exit the scope of that context, the variables recover their previous values.
- immutable by default ; adds mut
- auto type inference; can typehint the variable with `fn toto(x: i32) -> i32`; `let x = "toto";`
- the last statement of a function can be a return ,remove the trailing `;`,
- an expression can have a value , so we can : `let x = { let y = 3; y + 2}`
- traits : 
- macros vs functions : macros calls are suffixed with a `!` like in `println!(..)` which is a macro call. A function call would have been written `println()`.
 
