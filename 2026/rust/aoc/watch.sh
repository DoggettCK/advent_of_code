#!/bin/sh
# Rerun a day's tests whenever source or input files change.
#
# Usage: ./watch.sh <day 1-12> [test harness args...]
#   e.g. ./watch.sh 3
#        ./watch.sh 3 --nocapture

set -eu

case "${1:-}" in
  [1-9] | 0[1-9] | 1[0-2]) ;;
  *)
    echo "usage: $0 <day 1-12> [test harness args...]" >&2
    exit 1
    ;;
esac

if ! command -v watchexec >/dev/null 2>&1; then
  echo "watchexec not found (brew install watchexec)" >&2
  exit 1
fi

cd "$(dirname "$0")"

exec watchexec \
  --clear \
  --restart \
  --watch src \
  --watch input \
  --watch Cargo.toml \
  -- cargo run --quiet -- "$@"
