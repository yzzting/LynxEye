#!/bin/bash
# Quick test using debug build (faster for development)
for file in demo/*.js demo/*.ts; do
    if [ -f "$file" ]; then
        echo "📄 $file"
        cargo run --quiet "$file" 2>/dev/null || echo "⚠️  Error analyzing $file"
        echo ""
    fi
done