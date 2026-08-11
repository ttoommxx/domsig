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
    cd ./html-template;
    cargo test  --lib;
)

wasm-pack test --chrome $headless
