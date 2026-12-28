#!/bin/bash
# Harbor verifier entrypoint: run the hidden intersection tests against the
# workspace source (offline).  Reward 1 = all hidden cases pass, else 0.
set -uo pipefail

mkdir -p /logs/verifier

cd /workspace || { echo 0 > /logs/verifier/reward.txt; exit 0; }

if python3 /tests/check.py; then
  echo 1 > /logs/verifier/reward.txt
else
  echo 0 > /logs/verifier/reward.txt
fi
exit 0
