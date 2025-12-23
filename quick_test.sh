#!/bin/bash
# Quick test using debug build (faster for development)

echo "=========================================="
echo "📊 Static Analysis Tests"
echo "=========================================="
for file in demo/*.js demo/*.ts; do
    if [ -f "$file" ]; then
        echo "📄 $file"
        cargo run --quiet -- "$file" 2>/dev/null || echo "⚠️  Error analyzing $file"
        echo ""
    fi
done

echo ""
echo "=========================================="
echo "🔍 Dynamic Analysis Tests (JavaScript)"
echo "=========================================="
echo "📁 demo/multi_file/ (cross-file analysis)"
cargo run --quiet -- --trace demo/multi_file/ --entry demo/multi_file/main.js -r 2>/dev/null || echo "⚠️  Error in JS dynamic analysis"

echo ""
echo "=========================================="
echo "🔍 Dynamic Analysis Tests (TypeScript)"
echo "=========================================="
echo "📁 demo/trace_ts/ (TypeScript analysis)"
cargo run --quiet -- --trace demo/trace_ts/ --entry demo/trace_ts/main.ts -r 2>/dev/null || echo "⚠️  Error in TS dynamic analysis"
