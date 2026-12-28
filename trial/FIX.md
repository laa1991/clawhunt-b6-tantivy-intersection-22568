# Monotonic scorer intersection

## Root cause

`Intersection::advance` in `src/query/intersection.rs` replaced its candidate with
either `left.seek(candidate)` or a single `left.advance()`, depending on a
100-document distance heuristic. After another scorer returned a higher
`SeekLowerBound`, a single advance could still land below that bound. Assigning
that document to the candidate made subsequent `seek_danger` targets go backwards.

In the four-document reproducer, the intersection first matches document 0. The
`hello` scorer then advances to document 1, while the phrase scorer moves to
document 3 and returns that lower bound. The heuristic advances `hello` only to
document 2 and overwrites candidate 3 with 2. Asking the phrase scorer to seek
document 2 then triggers `assertion failed: target >= self.doc()`.

This violates the `src/docset.rs` contracts: `seek(target)` requires
`target >= doc()`, and consecutive `seek_danger` calls require strictly increasing
targets. In particular, a scorer left in an invalid state by `seek_danger` must
be driven using the returned lower bound, without querying its current document.

## Change

Advance the left scorer once when entering `Intersection::advance`, then use
`left.seek(candidate)` on each loop iteration. Seeking preserves or increases the
candidate, including a lower bound supplied by the right scorer or any remaining
scorer. Each unsuccessful iteration raises the candidate; successful iterations
leave all scorers aligned. Seeking also retains a match exactly at the lower
bound instead of advancing past it. The existing termination handling and debug
assertions remain intact.

`tests/intersection_regression.rs` covers the reported four-document case, normal
term and phrase queries, reversed clause order, three clauses, later matches,
phrase ordering, and an empty result. No dependencies, manifests, lockfile,
profiles, or public APIs were changed.

## Verification

All Cargo builds ran offline with debug assertions enabled. The supplied source
tree is the current working directory; `/workspace` contains only harness files.

The regression was also verified against an isolated `git archive HEAD` copy
with the new test file added and a fresh build directory:
`CARGO_TARGET_DIR=/tmp/tantivy-intersection-baseline-target cargo test --offline
--test intersection_regression`. This unpatched build exited with status 101:

```text
test phrase_intersection_never_seeks_backwards ... FAILED
test phrase_intersection_with_three_clauses_keeps_later_matches ... FAILED
assertion failed: target >= self.doc()
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.02s
```

After the fix, `cargo test --offline --test intersection_regression` exited with
status 0:

```text
test phrase_intersection_never_seeks_backwards ... ok
test phrase_intersection_with_three_clauses_keeps_later_matches ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.06s
```

The full `cargo test --offline` run also exited with status 0:

```text
test result: ok. 988 passed; 0 failed; 5 ignored; 0 measured; 0 filtered out; finished in 25.90s
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.09s
test result: ok. 52 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 11.31s
```

These are the library, integration, and documentation test results, respectively.
`git diff --check` passed with no output. A line-length and tab check found no
lines over 100 columns or tabs in either changed Rust file.

Formatting command attempted:
`rustfmt --edition 2021 --check src/query/intersection.rs tests/intersection_regression.rs`.
The installed toolchain does not include rustfmt:

```text
error: 'rustfmt' is not installed for the toolchain 'stable-x86_64-unknown-linux-gnu'.
```

No installation or network access was attempted. Formatting was reviewed manually.
