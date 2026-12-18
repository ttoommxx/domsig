#!/bin/bash

set -eu

cd "$( dirname "${BASH_SOURCE[0]}" )"

headless=""

while [[ $# -gt 0 ]]; do
    case $1 in
        -h)
            headless="--headless"
            shift
            ;;
        *)
            echo "Input not recognized"
            exit 0
            ;;
    esac
done

(
    cd domsig-html;
    cargo test  --lib;
)

(
    cd domsig;
    wasm-pack test --chrome $headless;
)
