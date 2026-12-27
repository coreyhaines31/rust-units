#!/bin/sh
# CLI smoke test, the same checks as the Blood version's CI smoke step.
# Usage: tools/smoke.sh [path/to/units]   (default: target/release/units)
set -eu

units=${1:-target/release/units}

check() {
    expected=$1
    shift
    actual=$("$units" "$@")
    if [ "$actual" != "$expected" ]; then
        echo "FAIL: units $*: expected '$expected', got '$actual'" >&2
        exit 1
    fi
}

check "6.213712 mi" convert 10 km mi
check "37 °C" convert 98.6 F C
check "4.54609 L" convert 1 imp-gal l
check "1.5 GiB" convert 1536 MiB GiB
check "1.5 GiB" convert 1536 MiB
check "3.281 ft" convert 1 m ft --decimals 3
"$units" list length
"$units" convert -40 C F --json | python3 -m json.tool
"$units" --help > /dev/null

status=0
"$units" convert 1 kg m 2> /dev/null || status=$?
if [ "$status" -ne 1 ]; then echo "FAIL: expected a dimension mismatch to exit 1, got $status" >&2; exit 1; fi

status=0
"$units" convert abc m km 2> /dev/null || status=$?
if [ "$status" -ne 1 ]; then echo "FAIL: expected an invalid number to exit 1, got $status" >&2; exit 1; fi

status=0
"$units" convert 1 2> /dev/null || status=$?
if [ "$status" -ne 2 ]; then echo "FAIL: expected a usage error to exit 2, got $status" >&2; exit 1; fi

echo "smoke test passed"
