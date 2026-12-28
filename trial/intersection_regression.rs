use tantivy::collector::Count;
use tantivy::query::QueryParser;
use tantivy::schema::{Schema, TEXT};
use tantivy::{doc, Index};

#[test]
fn phrase_intersection_never_seeks_backwards() {
    let mut schema = Schema::builder();
    let text = schema.add_text_field("text", TEXT);
    let index = Index::create_in_ram(schema.build());
    let mut writer = index.writer_with_num_threads(1, 15_000_000).unwrap();
    for document in ["hello happy tax", "hello", "hello", "happy tax"] {
        writer.add_document(doc!(text => document)).unwrap();
    }
    writer.commit().unwrap();

    let parser = QueryParser::for_index(&index, Vec::new());
    let searcher = index.reader().unwrap().searcher();
    for (query, expected) in [
        ("text:hello", 3),
        (r#"text:"happy tax""#, 2),
        (r#"+text:hello +text:"happy tax""#, 1),
        (r#"+text:"happy tax" +text:hello"#, 1),
    ] {
        let parsed = parser.parse_query(query).unwrap();
        assert_eq!(searcher.search(&*parsed, &Count).unwrap(), expected, "{query}");
    }
}

#[test]
fn phrase_intersection_with_three_clauses_keeps_later_matches() {
    let mut schema = Schema::builder();
    let text = schema.add_text_field("text", TEXT);
    let index = Index::create_in_ram(schema.build());
    let mut writer = index.writer_with_num_threads(1, 15_000_000).unwrap();
    for document in [
        "hello happy tax",
        "hello happy",
        "hello happy",
        "happy tax",
        "hello tax happy",
        "hello happy tax",
    ] {
        writer.add_document(doc!(text => document)).unwrap();
    }
    writer.commit().unwrap();

    let parser = QueryParser::for_index(&index, Vec::new());
    let searcher = index.reader().unwrap().searcher();
    for (query, expected) in [
        (r#"text:"happy tax""#, 3),
        (r#"+text:hello +text:"happy tax""#, 2),
        (r#"+text:hello +text:happy +text:"happy tax""#, 2),
        (r#"+text:hello +text:"tax happy""#, 1),
        (r#"+text:hello +text:"tax tax""#, 0),
    ] {
        let parsed = parser.parse_query(query).unwrap();
        assert_eq!(searcher.search(&*parsed, &Count).unwrap(), expected, "{query}");
    }
}
