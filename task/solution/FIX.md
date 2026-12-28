# FIX — tantivy scorer intersection: backward `seek_danger` (issue #2811)

## Root cause

`src/query/intersection.rs`, `impl DocSet for Intersection` → `advance()`.

`advance()` keeps a `candidate` document id that is supposed to increase strictly. At commit
`b86caee` the loop body does:

```rust
candidate = if candidate > left.doc().wrapping_add(100) {
    left.seek(candidate)
} else {
    left.advance()
};
```

`left.advance()` only moves to the next doc after `left.doc()`. When `left.doc()` is far below
the previous `candidate` (which had been bumped forward by the other scorer's `seek_danger`
result), `left.advance()` returns a doc **lower** than `candidate`. The candidate therefore goes
backwards, and the next `right.seek_danger(candidate)` is called with `target < right.doc()` —
violating the `DocSet` contract (`target >= self.doc()`, see `src/docset.rs`). `PhraseScorer`
`seek_danger` has `debug_assert!(target >= self.doc())`, which panics:

```
thread '...' panicked at src/query/phrase_query/phrase_scorer.rs:534:9:
assertion failed: target >= self.doc()
```

Reproduction: 4 docs `["hello happy tax", "hello", "hello", "happy tax"]`, query
`+text:hello +text:"happy tax"` (Boolean MUST term + MUST phrase → `Intersection` of a
`TermScorer` and a `PhraseScorer`): expected 1 hit, got the panic.

## Fix (upstream PR #2812, commit 3f448ecf7)

- `Intersection::advance` starts with `candidate = left.doc() + 1` and always does
  `candidate = left.seek(candidate)` — `candidate` now strictly increases and never goes below
  `left.doc()`; a new `debug_assert` in `Intersection::new` checks that all docsets start aligned.
- `DocSet::seek_danger` default implementation returns `SeekLowerBound(doc)` (the doc actually
  returned by `seek`) instead of `SeekLowerBound(self.doc())`.
- `SegmentPostings::seek`: when the current block is already loaded, check the next doc cheaply —
  keeps the speed that the removed `advance()` shortcut used to give.
- `BlockSegmentPostings::load_block`: compute `byte_offset()` after the already-loaded check.
- The existing debug assertions are kept (messages made more informative); none are removed.

## Verify

```sh
$ cargo test --offline --test intersection_regression
running 2 tests
test term_and_phrase_intersection_does_not_seek_backwards ... ok
test normal_queries_still_return_expected_hits ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.03s
```

Without the fix, the first test panics with the assertion above (unpatched baseline).
