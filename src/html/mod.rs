//! HTML tokenization and tree construction.
mod character_reference;
mod input_stream;
mod parser;
mod tokenizer;

pub use parser::HtmlParser;
pub use tokenizer::HtmlTokenizer;

/// Parse an HTML string into a DOM document.
pub fn parse(source: &str) -> Result<crate::dom::Document, crate::EngineError> {
    HtmlParser::parse(source)
}

#[cfg(test)]
mod tests;
