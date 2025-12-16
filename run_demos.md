# Running All Demo Files

## Method 1: Using Scripts (Recommended)

```bash
# Full test (uses release build, faster)
./test_all.sh

# Quick test (uses debug build, for development)
./quick_test.sh
```

## Method 2: Using Makefile

```bash
# Test with release version
make test-demos

# Test with debug version (for development)
make test-demos-debug
```

## Method 3: Using Cargo Commands

```bash
# Test all JS files in one command
for file in demo/*.js; do cargo run --quiet "$file" 2>/dev/null && echo ""; done

# Test all TS files
for file in demo/*.ts; do cargo run --quiet "$file" 2>/dev/null && echo ""; done

# Test all files
for file in demo/*.{js,ts}; do echo "📄 $file" && cargo run --quiet "$file" 2>/dev/null && echo ""; done
```

## Method 4: Manual Commands

```bash
# Test individual files
cargo run demo/test.js
cargo run demo/control_flow.js
cargo run demo/loops.js
# ... etc
```
