// Regression test for the tantivy scorer-intersection backward-seek bug (#2811).
// Run: cargo test --offline --test intersection_regression
use tantivy::collector::Count;
use tantivy::query::QueryParser;
use tantivy::schema::{Schema, TEXT};
use tantivy::{doc, Index};

fn run_count(docs: &[&str], query: &str) -> usize {
    let mut schema_builder = Schema::builder();
    let text = schema_builder.add_text_field("text", TEXT);
    let index = Index::create_in_ram(schema_builder.build());
    let mut writer = index.writer_with_num_threads(1, 15_000_000).unwrap();
    for d in docs {
        writer.add_document(doc!(text => *d)).unwrap();
    }
    writer.commit().unwrap();
    let parser = QueryParser::for_index(&index, Vec::new());
    let query = parser.parse_query(query).unwrap();
    let searcher = index.reader().unwrap().searcher();
    searcher.search(&*query, &Count).unwrap()
}

#[test]
fn term_and_phrase_intersection_does_not_seek_backwards() {
    let docs = ["hello happy tax", "hello", "hello", "happy tax"];
    assert_eq!(run_count(&docs, r#"+text:hello +text:"happy tax""#), 1);
}

#[test]
fn normal_queries_still_return_expected_hits() {
    let docs = ["hello happy tax", "hello", "happy tax", "tax happy"];
    assert_eq!(run_count(&docs, r#"text:"happy tax""#), 2);
    assert_eq!(run_count(&docs, "text:hello"), 2);
}
