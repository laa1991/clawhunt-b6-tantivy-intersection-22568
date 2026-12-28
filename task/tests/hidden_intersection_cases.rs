// Hidden verification tests for task 22568 (tantivy intersection query bug).
// One #[test] per case; expected hit counts are computed from a reference matcher.
// Run:  cargo test --test hidden_intersection_cases -- --test-threads=1
use tantivy::collector::Count;
use tantivy::query::QueryParser;
use tantivy::schema::{Schema, TEXT};
use tantivy::{doc, Index};

fn run_count(docs: &[&str], query: &str) -> usize {
    let mut schema_builder = Schema::builder();
    let text_field = schema_builder.add_text_field("text", TEXT);
    let schema = schema_builder.build();
    let index = Index::create_in_ram(schema);
    let mut writer = index.writer_with_num_threads(1, 15_000_000).unwrap();
    for d in docs {
        writer.add_document(doc!(text_field => *d)).unwrap();
    }
    writer.commit().unwrap();
    let parser = QueryParser::for_index(&index, Vec::new());
    let query = parser.parse_query(query).unwrap();
    let searcher = index.reader().unwrap().searcher();
    searcher.search(&*query, &Count).unwrap()
}

#[test]
fn a01_original_repro() {
    let docs: &[&str] = &["hello happy tax", "hello", "hello", "happy tax"];
    let n = run_count(docs, "+text:hello +text:\"happy tax\"");
    assert_eq!(n, 1, "a01_original_repro: +text:hello +text:'happy tax' -> got {}", n);
}

#[test]
fn a02_ab() {
    let docs: &[&str] = &["a b", "a", "a", "b"];
    let n = run_count(docs, "+text:a +text:\"a b\"");
    assert_eq!(n, 1, "a02_ab: +text:a +text:'a b' -> got {}", n);
}

#[test]
fn a03_red_blue() {
    let docs: &[&str] = &["red blue green", "red", "red", "blue green"];
    let n = run_count(docs, "+text:red +text:\"blue green\"");
    assert_eq!(n, 1, "a03_red_blue: +text:red +text:'blue green' -> got {}", n);
}

#[test]
fn a04_abc() {
    let docs: &[&str] = &["a b c", "a b", "b c", "a b c d"];
    let n = run_count(docs, "+text:a +text:\"b c\"");
    assert_eq!(n, 2, "a04_abc: +text:a +text:'b c' -> got {}", n);
}

#[test]
fn a05_two_terms_phrase() {
    let docs: &[&str] = &["hello happy tax", "hello happy", "hello tax", "happy tax"];
    let n = run_count(docs, "+text:hello +text:happy +text:\"happy tax\"");
    assert_eq!(n, 1, "a05_two_terms_phrase: +text:hello +text:happy +text:'happy tax' -> got {}", n);
}

#[test]
fn a06_phrase_first() {
    let docs: &[&str] = &["hello happy tax", "hello", "hello", "happy tax"];
    let n = run_count(docs, "text:\"happy tax\" +text:hello");
    assert_eq!(n, 3, "a06_phrase_first: text:'happy tax' +text:hello -> got {}", n);
}

#[test]
fn a07_and_form() {
    let docs: &[&str] = &["hello happy tax", "hello", "hello", "happy tax"];
    let n = run_count(docs, "text:hello AND text:\"happy tax\"");
    assert_eq!(n, 1, "a07_and_form: text:hello AND text:'happy tax' -> got {}", n);
}

#[test]
fn a08_zero_hits() {
    let docs: &[&str] = &["hello happy", "tax happy", "hello", "happy"];
    let n = run_count(docs, "+text:hello +text:\"happy tax\"");
    assert_eq!(n, 0, "a08_zero_hits: +text:hello +text:'happy tax' -> got {}", n);
}

#[test]
fn a09_must_not() {
    let docs: &[&str] = &["hello happy tax", "hello happy tax", "hello", "happy tax"];
    let n = run_count(docs, "+text:hello +text:\"happy tax\" -text:zebra");
    assert_eq!(n, 2, "a09_must_not: +text:hello +text:'happy tax' -text:zebra -> got {}", n);
}

#[test]
fn a11_same_doc_repeated() {
    let docs: &[&str] = &["a b c", "a b c", "a b c", "c b a", "b a c"];
    let n = run_count(docs, "+text:a +text:\"b c\"");
    assert_eq!(n, 3, "a11_same_doc_repeated: +text:a +text:'b c' -> got {}", n);
}

#[test]
fn a12_long_docs() {
    let docs: &[&str] = &["x1 y2 z3 hello happy tax w4", "x1 y2 z3 hello w4", "x1 hello w4", "x1 happy tax w4"];
    let n = run_count(docs, "+text:hello +text:\"happy tax\"");
    assert_eq!(n, 1, "a12_long_docs: +text:hello +text:'happy tax' -> got {}", n);
}

#[test]
fn a13_three_must() {
    let docs: &[&str] = &["a b c d", "a b c", "a b d", "a c d", "b c d"];
    let n = run_count(docs, "+text:a +text:b +text:\"b c\"");
    assert_eq!(n, 2, "a13_three_must: +text:a +text:b +text:'b c' -> got {}", n);
}

#[test]
fn a14_small_gap() {
    let docs: &[&str] = &["able baker charlie", "able baker", "able charlie", "able baker charlie delta"];
    let n = run_count(docs, "+text:able +text:\"baker charlie\"");
    assert_eq!(n, 2, "a14_small_gap: +text:able +text:'baker charlie' -> got {}", n);
}

#[test]
fn b01_term() {
    let docs: &[&str] = &["hello world", "hello", "world", "other"];
    let n = run_count(docs, "text:hello");
    assert_eq!(n, 2, "b01_term: text:hello -> got {}", n);
}

#[test]
fn b02_phrase() {
    let docs: &[&str] = &["hello happy tax", "hello", "happy tax", "tax happy"];
    let n = run_count(docs, "text:\"happy tax\"");
    assert_eq!(n, 2, "b02_phrase: text:'happy tax' -> got {}", n);
}

#[test]
fn b03_or() {
    let docs: &[&str] = &["hello", "world", "tax", "other"];
    let n = run_count(docs, "text:hello text:world");
    assert_eq!(n, 2, "b03_or: text:hello text:world -> got {}", n);
}

#[test]
fn b04_term_and_phrase_same_doc() {
    let docs: &[&str] = &["hello happy tax", "hello", "happy tax"];
    let n = run_count(docs, "+text:tax +text:\"happy tax\"");
    assert_eq!(n, 2, "b04_term_and_phrase_same_doc: +text:tax +text:'happy tax' -> got {}", n);
}

#[test]
fn b05_term_only_and() {
    let docs: &[&str] = &["a b", "a c", "b c", "a b c"];
    let n = run_count(docs, "+text:a +text:b");
    assert_eq!(n, 2, "b05_term_only_and: +text:a +text:b -> got {}", n);
}

#[test]
fn b06_phrase_plus_term_mustnot() {
    let docs: &[&str] = &["hello happy tax", "hello happy", "happy tax"];
    let n = run_count(docs, "+text:\"happy tax\" -text:hello");
    assert_eq!(n, 1, "b06_phrase_plus_term_mustnot: +text:'happy tax' -text:hello -> got {}", n);
}

#[test]
fn b07_phrase_three_words() {
    let docs: &[&str] = &["a b c d", "a b c", "a c b", "x a b c"];
    let n = run_count(docs, "text:\"a b c\"");
    assert_eq!(n, 3, "b07_phrase_three_words: text:'a b c' -> got {}", n);
}

#[test]
fn c01_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:alpha +text:\"beta gamma\"");
    assert_eq!(n, 0, "c01_random_corpus: +text:alpha +text:'beta gamma' -> got {}", n);
}

#[test]
fn c02_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:delta +text:\"alpha beta\"");
    assert_eq!(n, 0, "c02_random_corpus: +text:delta +text:'alpha beta' -> got {}", n);
}

#[test]
fn c03_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:gamma +text:eta +text:\"delta epsilon\"");
    assert_eq!(n, 1, "c03_random_corpus: +text:gamma +text:eta +text:'delta epsilon' -> got {}", n);
}

#[test]
fn c04_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:theta +text:\"zeta eta\" -text:alpha");
    assert_eq!(n, 2, "c04_random_corpus: +text:theta +text:'zeta eta' -text:alpha -> got {}", n);
}

#[test]
fn c05_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:beta +text:\"gamma delta\"");
    assert_eq!(n, 0, "c05_random_corpus: +text:beta +text:'gamma delta' -> got {}", n);
}

#[test]
fn c06_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "text:\"alpha beta\"");
    assert_eq!(n, 0, "c06_random_corpus: text:'alpha beta' -> got {}", n);
}

#[test]
fn c07_random_corpus() {
    let docs: &[&str] = &["zeta", "theta gamma gamma beta", "delta beta alpha alpha", "beta theta beta eta eta gamma", "epsilon", "delta delta epsilon zeta epsilon", "delta theta theta alpha eta epsilon", "delta", "zeta epsilon delta zeta eta epsilon", "zeta epsilon alpha", "beta", "gamma epsilon", "gamma beta beta zeta eta delta", "delta theta beta zeta gamma", "delta eta alpha eta", "gamma", "delta eta gamma delta", "delta", "alpha gamma epsilon delta delta gamma", "delta delta beta", "delta eta zeta beta epsilon", "theta alpha delta epsilon", "theta delta zeta epsilon alpha alpha", "theta eta beta gamma", "zeta", "epsilon epsilon delta delta gamma alpha", "zeta delta zeta beta", "delta", "theta gamma zeta beta theta", "eta theta alpha zeta epsilon", "beta epsilon", "eta gamma zeta eta theta zeta", "gamma alpha", "epsilon", "delta", "zeta gamma delta delta", "eta gamma epsilon theta delta epsilon", "gamma eta eta delta beta theta", "delta theta epsilon alpha epsilon zeta", "gamma eta zeta alpha zeta", "eta delta", "eta alpha", "epsilon gamma delta gamma", "alpha alpha theta theta gamma", "eta delta zeta delta", "alpha", "beta", "theta epsilon", "theta zeta epsilon zeta eta", "eta zeta eta", "theta delta gamma eta epsilon epsilon", "eta beta theta epsilon zeta", "alpha delta epsilon", "delta zeta epsilon delta delta gamma", "zeta zeta gamma", "eta zeta delta theta gamma alpha", "zeta", "gamma eta beta alpha eta alpha", "zeta theta gamma alpha epsilon", "theta zeta epsilon epsilon beta"];
    let n = run_count(docs, "+text:eta +text:\"theta alpha\"");
    assert_eq!(n, 2, "c07_random_corpus: +text:eta +text:'theta alpha' -> got {}", n);
}
