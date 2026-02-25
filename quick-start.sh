#!/bin/bash
# Quick start em 3 linhas

npm install -D tailwindcss && \
npx tailwindcss -i input.css -o style.css && \
cargo run --features ssr

# Abre http://localhost:3000
