#!/bin/bash

set -eu

echo "$0"
exit 0

cd "$( dirname "${BASH_SOURCE[0]}" )"

headless=""

while [[ $# -gt 0 ]]; do
    case $1 in
        -h)
            headless="--headless"
            shift
            ;;
        *)
            ;;
    esac
done

wasm-pack test --chrome $headless
