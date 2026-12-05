#!/usr/bin/env bash

REPORT_OUTPUT_PATH=$1
DATA_INPUT_PATH=$2
DAY=$3

rust_cmd=$(printf "./rust/target/release/day%02d < ${DATA_INPUT_PATH}" ${DAY})
python_cmd=$(
  printf "uv run ./python/src/day%02d.py < ${DATA_INPUT_PATH}" ${DAY})
hyperfine -S --setup="cd rust && cargo build --release" --warmup 5 --runs 50 \
  -n Rust "eval ${rust_cmd}" \
  -n Python "eval ${python_cmd}" \
  --export-json ${REPORT_OUTPUT_PATH}