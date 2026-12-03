# WebScript

WebScript is an independently implemented JavaScript interpreter and runtime foundation written in Rust. It does not embed V8, QuickJS, Boa, or another JavaScript engine.

## Source architecture

- `src/lexer/`: token definitions and source scanner, split across modules.
- `src/interpreter/`: parser/execution loop, evaluator operations, and variable environment.
- `src/gc/`: traceable heap objects and a mark-and-sweep garbage collector.
- `src/error.rs`: shared engine diagnostics.
- `src/lib.rs`: public API and runtime values.
- `src/main.rs`: command-line runner.

## Current language support

The current milestone supports numeric, string, boolean, and null literals; Unicode alphabetic identifiers; line and block comments; decimal and exponent-form numbers; `let` and `const` declarations; reassignment of `let` bindings; constant reassignment and duplicate-declaration errors; arithmetic, comparisons, unary operators, and expression precedence.

This remains an early interpreter, not a standards-compliant JavaScript implementation. The garbage collector is a separate mark-and-sweep heap subsystem ready for object, array, and closure values; those values are not yet integrated into the interpreter.

## Build and test

    cargo test
    cargo run -- examples/first.js

Or:

    echo 'let answer = 6 * 7; answer' | cargo run

## Development roadmap

1. A real statement/expression AST and lexical scope chains.
2. Blocks, conditionals, loops, functions, and closures.
3. Object/array values integrated with the tracing heap.
4. Prototypes, property access, and JavaScript coercion.
5. Exceptions, modules, and language conformance tests.
6. Browser host APIs and integration.

Every subsystem is separated into focused files so it can grow without becoming a monolithic source file.
