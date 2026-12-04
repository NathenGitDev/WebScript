# WebScript

WebScript is an independently implemented JavaScript interpreter and browser-engine foundation written in Rust. It does not embed V8, QuickJS, Boa, or another JavaScript engine, and it uses no third-party HTML parser.

## Source architecture

- `src/lexer/`: JavaScript token definitions and source scanner.
- `src/interpreter/ast/`: expression and statement syntax-tree definitions.
- `src/interpreter/parser.rs`: converts JavaScript tokens into a syntax tree.
- `src/interpreter/evaluator.rs`: executes syntax trees independently of parsing.
- `src/interpreter/environment.rs`: nested lexical environments with shadowing and outer-binding assignment.
- `src/gc/`: traceable heap objects and a mark-and-sweep garbage collector.
- `src/html/`: HTML tokenization and stack-based document tree construction.
- `src/dom/`: document, element, text, comment, attribute, query, and serialization primitives.
- `src/error.rs`: shared engine diagnostics.
- `src/lib.rs`: public APIs and runtime values.

## Current capabilities

The JavaScript interpreter supports numeric, string, boolean, and null literals; Unicode alphabetic identifiers; comments; decimal and exponent-form numbers; `let` and `const`; reassignment; arithmetic, comparisons, unary operators, `if`/`else`, `while`, `break`, and `continue`.

The HTML parser is being developed against the [WHATWG HTML parsing algorithm](https://html.spec.whatwg.org/multipage/parsing.html). Current implemented foundations include:
- HTML input preprocessing: CRLF/CR normalization and null replacement.
- Start/end tags, quoted/unquoted attributes, duplicate-attribute suppression, comments, doctypes, and bogus comments.
- Initial RCDATA/RAWTEXT/plaintext handling for common elements, including `title`, `textarea`, `style`, and `script`.
- Numeric character references, C1 control remapping, and a deliberately small named-reference table.
- Initial document insertion modes for implied `html`, `head`, and `body` elements, plus basic head/body processing.
- HTML-namespace self-closing-solidus handling (ignored for non-void HTML elements).
- A public Rust entry point: `parse_html(source)`.

## Current limitations

This is not yet a standards-compliant JavaScript or HTML implementation. The tokenizer is still incomplete: script escaped/double-escaped states, the complete WHATWG named-character-reference table, full doctype identifiers/quirks handling, and several malformed-token recovery rules remain outstanding. The tree builder is still a simplified stack algorithm: insertion modes, table foster parenting, adoption-agency handling, template contents, namespaces/SVG/MathML, and full browser error recovery are not implemented. The DOM is currently a native Rust API; JavaScript `document` bindings, mutable DOM host objects, events, CSS, layout, and rendering are future work. The garbage collector is not yet integrated into interpreter values.

## Build and test

    cargo test
    cargo run -- examples/first.js

Or:

    echo 'let answer = 6 * 7; answer' | cargo run

## Development roadmap

1. Improve HTML parsing toward the WHATWG tree-construction algorithm.
2. Add DOM mutation, parent/owner-document relationships, and selector APIs.
3. Implement JavaScript functions, call frames, closures, objects, and arrays.
4. Expose DOM objects and browser host APIs to JavaScript.
5. Integrate the tracing heap with runtime and DOM object lifetimes.
6. Add CSS parsing, style computation, layout, and rendering.

Every subsystem is separated into focused files so it can grow without becoming a monolithic source file.
