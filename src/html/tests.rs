use super::parse;
use crate::dom::NodeKind;

#[test]
fn preprocessing_normalizes_newlines_and_replaces_nulls() {
    let document = parse("<p>a\r\nb\rc\0d</p>").unwrap();
    assert_eq!(document.get_elements_by_tag_name("p")[0].text_content(), "a\nb\nc\u{fffd}d");
}

#[test]
fn rcdata_decodes_references_but_keeps_markup_as_text() {
    let document = parse("<title>A &amp; B <b>not an element</title>").unwrap();
    let title = document.get_elements_by_tag_name("title")[0];
    assert_eq!(title.text_content(), "A & B <b>not an element");
    assert_eq!(document.get_elements_by_tag_name("b").len(), 0);
}

#[test]
fn raw_text_keeps_less_than_signs() {
    let document = parse("<style>.x > .y { content: '<tag>'; }</style>").unwrap();
    assert!(document.get_elements_by_tag_name("style")[0].text_content().contains("'<tag>'"));
}

#[test]
fn script_content_is_not_tokenized_as_markup() {
    let document = parse("<script>if (a < b) x = '<div>';</script><p>ok</p>").unwrap();
    assert!(document.get_elements_by_tag_name("script")[0].text_content().contains("<div>"));
    assert_eq!(document.get_elements_by_tag_name("p").len(), 1);
}

#[test]
fn unknown_declarations_become_comments() {
    let document = parse("<!not-a-doctype><p>x</p>").unwrap();
    assert!(matches!(document.children()[0].kind, NodeKind::Comment(_)));
}

#[test]
fn self_closing_solidus_is_ignored_for_non_void_html_elements() {
    let document = parse("<div/>inside</div>").unwrap();
    let div = document.get_elements_by_tag_name("div")[0];
    assert_eq!(div.text_content(), "inside");
}

#[test]
fn character_reference_numeric_replacement_and_legacy_names() {
    let document = parse("<p>&#x80; &copy &notaref;</p>").unwrap();
    assert_eq!(document.get_elements_by_tag_name("p")[0].text_content(), "€ © &notaref;");
}

#[test]
fn duplicate_attributes_keep_the_first_value() {
    let document = parse("<div id='first' ID='second'></div>").unwrap();
    assert_eq!(document.get_elements_by_tag_name("div")[0].attribute("id"), Some("first"));
}

use super::parse;

#[test]
fn parser_inserts_missing_html_head_and_body_elements() {
    let document = parse("<p>Hello</p>").unwrap();
    let html = document.document_element().unwrap();
    assert_eq!(html.tag_name(), Some("html"));
    assert_eq!(html.children[0].tag_name(), Some("head"));
    assert_eq!(html.children[1].tag_name(), Some("body"));
    assert_eq!(document.get_elements_by_tag_name("p")[0].text_content(), "Hello");
}

#[test]
fn parser_places_title_in_head_and_content_in_body() {
    let document = parse("<title>Example</title><p>Body</p>").unwrap();
    let html = document.document_element().unwrap();
    assert_eq!(html.children[0].tag_name(), Some("head"));
    assert_eq!(html.children[0].children[0].tag_name(), Some("title"));
    assert_eq!(html.children[1].tag_name(), Some("body"));
    assert_eq!(html.children[1].children[0].tag_name(), Some("p"));
}

#[test]
fn parser_preserves_explicit_html_head_and_body() {
    let document = parse("<html><head><title>x</title></head><body><main>y</main></body></html>").unwrap();
    assert_eq!(document.get_elements_by_tag_name("html").len(), 1);
    assert_eq!(document.get_elements_by_tag_name("head").len(), 1);
    assert_eq!(document.get_elements_by_tag_name("body").len(), 1);
}

#[test]
fn parser_closes_paragraphs_before_block_elements() {
    let document = parse("<p>one<div>two</div>three").unwrap();
    let paragraphs = document.get_elements_by_tag_name("p");
    assert_eq!(paragraphs.len(), 1);
    assert_eq!(paragraphs[0].text_content(), "one");
    let body = document.get_elements_by_tag_name("body")[0];
    assert_eq!(body.text_content(), "onetwothree");
}
