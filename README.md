# WebScript

WebScript is an independently implemented JavaScript interpreter written in Rust. It does not embed an existing JavaScript engine or depend on an external runtime.

## Current implementation

- Hand-written tokenizer with line and column diagnostics
- Expression parser with operator precedence
- Number, string, boolean, and null values
- Variable declarations using let and const syntax
- Arithmetic and comparison operators
- A command-line runner and initial unit tests

This is an early interpreter foundation, not a standards-compliant JavaScript implementation yet.

## Build and run

    cargo test
    cargo run -- examples/hello.js

Or pipe source into the interpreter:

    echo 'let answer = 6 * 7; answer' | cargo run

## Roadmap

1. Correct assignment semantics, lexical scopes, and statement parsing
2. Blocks, conditionals, loops, and functions/closures
3. Objects, arrays, properties, and prototypes
4. JavaScript coercion, exceptions, and built-in objects
5. Modules and conformance testing
6. Browser host APIs and integration

The engine is being developed as its own implementation, one tested language feature at a time.
