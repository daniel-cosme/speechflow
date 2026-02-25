#!/bin/bash
# Setup script for SpeechFlow Leptos project

echo "🚀 Setting up SpeechFlow..."

# Install Node dependencies
echo "📦 Installing Node.js dependencies..."
npm install -D tailwindcss

# Build CSS
echo "🎨 Building Tailwind CSS..."
npx tailwindcss -i input.css -o style.css --minify

# Build Rust project
echo "🦀 Building Rust project..."
cargo build

echo "✅ Setup complete!"
echo ""
echo "To start the development server, run:"
echo "  cargo run --features ssr"
echo ""
echo "To watch CSS changes, run in another terminal:"
echo "  npm run dev"
