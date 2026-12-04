# WebScript

WebScript is an independently implemented JavaScript interpreter and runtime foundation written in Rust. It does not embed V8, QuickJS, Boa, or another JavaScript engine.

## Source architecture

- `src/lexer/`: token definitions and source scanner.
- `src/interpreter/ast/`: expression and statement syntax-tree definitions.
- `src/interpreter/parser.rs`: converts tokens into a syntax tree.
- `src/interpreter/evaluator.rs`: executes syntax trees independently of parsing.
- `src/interpreter/environment.rs`: nested lexical environments with shadowing and outer-binding assignment.
- `src/gc/`: traceable heap objects and a mark-and-sweep garbage collector.
- `src/error.rs`: shared engine diagnostics.
- `src/lib.rs`: public API and runtime values.
- `src/main.rs`: command-line runner.

## Current language support

The current milestone supports numeric, string, boolean, and null literals; Unicode alphabetic identifiers; line and block comments; decimal and exponent-form numbers; `let` and `const` declarations; reassignment; arithmetic, comparisons, unary operators, and expression precedence. Braced blocks create lexical scopes. Conditional `if`/`else` statements and `while` loops are supported, along with `break` and `continue` inside loops.

This remains an early interpreter, not a standards-compliant JavaScript implementation. Parsing produces an AST before evaluation, but automatic semicolon insertion, functions, closures, objects, arrays, logical operators, and full ECMAScript coercion are not implemented. The garbage collector remains a separate mark-and-sweep subsystem and is not yet integrated into interpreter values.

## Build and test

    cargo test
    cargo run -- examples/first.js

Or:

    echo 'let answer = 6 * 7; answer' | cargo run

## Development roadmap

1. Add logical operators and improve statement-boundary parsing.
2. Implement functions, call frames, and closures.
3. Integrate object/array values with the tracing heap.
4. Add prototypes, property access, and JavaScript coercion.
5. Add exceptions, modules, and language conformance tests.
6. Add browser host APIs and integration.

Every subsystem is separated into focused files so it can grow without becoming a monolithic source file.
