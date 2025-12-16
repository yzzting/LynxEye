#!/bin/bash

# Test all demo files in the demo directory
echo "🔍 Running Lynx Eye on all demo files..."
echo "=========================================="

# Build the project first
echo "📦 Building project..."
cargo build --release --quiet

if [ $? -ne 0 ]; then
    echo "❌ Build failed!"
    exit 1
fi

echo "✅ Build successful!"
echo ""

# Get all JS and TS files in demo directory
demo_files=(demo/*.js demo/*.ts)

for file in "${demo_files[@]}"; do
    if [ -f "$file" ]; then
        echo "📄 Analyzing: $file"
        echo "----------------------------------------"
        ./target/release/lynx_eye "$file"
        echo ""
    fi
done

echo "=========================================="
echo "🎉 All demo files analyzed successfully!"