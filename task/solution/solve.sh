#!/bin/bash
# Oracle solution: apply the reference patch, add the regression test and FIX.md,
# then run the regression test.
set -euo pipefail
cd /workspace

patch -p1 < /solution/reference.patch

mkdir -p /workspace/tests
cp /solution/intersection_regression.rs /workspace/tests/intersection_regression.rs
cp /solution/FIX.md /workspace/FIX.md

cargo test --offline --test intersection_regression
echo "solve.sh done"
