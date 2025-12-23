# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

Lynxeye is a code analysis tool similar to Lizard, built with Rust and tree-sitter. It analyzes code metrics for JavaScript and TypeScript, focusing on function-level static analysis.

## Core Objectives

- Analyze function-level code metrics: NLOC (Non-commenting Lines of Code), CCN (Cyclomatic Complexity Number), token count, parameter count
- Identify complex or oversized functions that may need refactoring
- Output warnings when functions exceed configurable thresholds (e.g., CCN > 15)

## Technical Approach

The tool uses tree-sitter to parse source code into a CST (Concrete Syntax Tree), then:

1. Traverse the tree to find function nodes (function_declaration, arrow_function, method_definition, etc.)
2. Extract function metadata (name, start/end line, parameters)
3. Calculate NLOC by counting non-empty, non-comment lines within function boundaries
4. Calculate CCN by counting branch nodes (if_statement, for_statement, while_statement, ternary_expression, etc.)

## Dependencies

- `tree-sitter` (v0.25.10) - Parser generator tool
- `tree-sitter-javascript` (v0.25.0) - JavaScript grammar for tree-sitter
- `tree-sitter-typescript` (v0.23.2) - TypeScript grammar for tree-sitter

## Common Commands

### Build and Run

- `cargo build` - Build the project
- `cargo run` - Build and run the project
- `cargo build --release` - Build optimized release version

### Testing

- `cargo test` - Run all tests
- `cargo test <test_name>` - Run a specific test

### Development

- `cargo check` - Quick check without building
- `cargo clippy` - Run linter
- `cargo fmt` - Format code
- `cargo clean` - Clean build artifacts

## Project Structure

- `src/main.rs` - Main entry point
- `Cargo.toml` - Project configuration and dependencies
- `target/` - Build output directory (gitignored)

## Metrics Definition

### NLOC (Non-commenting Lines of Code)

**Definition**: The number of lines containing actual code, excluding empty lines and comments.

**Calculation Rules**:

- Count lines within function boundaries (start_line to end_line)
- Exclude empty lines: `line.trim().is_empty()`
- Exclude single-line comments: lines starting with `//`
- Exclude multi-line comment blocks: lines starting with `/*`
- Include all other lines with code

**Function Implementation**: `calculate_nloc(node, source_lines)`

### CCN (Cyclomatic Complexity Number)

**Definition**: The number of independent paths through the code, representing decision complexity.

**Calculation Rules**:

- Base complexity: 1 (every function has at least one path)
- Add 1 for each decision point (branch node):
  - `if_statement`
  - `for_statement`, `for_in_statement`
  - `while_statement`, `do_statement`
  - `switch_case` (each case counts separately)
  - `ternary_expression` / `conditional_expression`
  - `catch_clause`
  - `&&` and `||` binary expressions

**Function Implementation**: `calculate_ccn(node)` with `count_branch_nodes()`

### Token Count

**Definition**: The number of smallest syntactic units (tokens) in the function code.

**Calculation Rules**:

- Count all leaf nodes in the tree-sitter syntax tree
- Leaf nodes are nodes with no children (actual tokens)
- Includes keywords, identifiers, operators, literals, punctuation

**Function Implementation**: `calculate_token_count(node)` with `count_tokens_recursive()`

### Parameter Count

**Definition**: The number of parameters a function accepts.

**Calculation Rules**:

- Count all parameter-like nodes within `formal_parameters`:
  - `identifier`: regular JS parameters
  - `required_parameter`: TypeScript typed parameters
  - `optional_parameter`: TypeScript optional parameters
  - `rest_pattern`: rest parameters (`...args`)
  - `assignment_pattern`: default parameters (`a = 1`)

**Function Implementation**: `count_parameters(node)`

### Line Number

**Definition**: The starting line number of the function in the source file (1-based indexing).

**Calculation Rules**:

- Use `node.start_position().row + 1` from tree-sitter

### Function Name

**Definition**: The identifier of the function, if available.

**Extraction Rules**:

- `function_declaration`: skip `function` keyword, get identifier
- `function_expression`: look for variable name in parent context
- `arrow_function`: similar to function_expression
- `method_definition`: use method identifier
- Anonymous functions: return `None` (displayed as "anonymous")

**Function Implementation**: `extract_function_name(node, code)`

### Code Complexity Score

**Definition**: A composite score (0-100) that evaluates overall function complexity based on key metrics.

**Rationale**: Traditional metrics are good but don't provide a single, easy-to-understand complexity indicator. The score helps developers quickly identify functions that need attention.

**Formula**: Weighted scoring with normalized metrics

```rust
Score = 0.5·CCN_norm + 0.3·NLOC_norm + 0.2·Density_norm
```

**Normalization**:

```rust
CCN_norm = min(CCN / 15.0, 1.0)        // CCN ≥ 15 = maximum complexity
NLOC_norm = min(NLOC / 30.0, 1.0)      // 30+ lines = considered large
Density_norm = min((Token/NLOC) / 8.0, 1.0)  // 8+ tokens per line = dense code
```

**Score Interpretation**:

- **0-30**: Simple function ✅ - Well structured, easy to understand
- **30-60**: Moderate complexity ⚠️ - Acceptable but worth reviewing
- **60-100**: High complexity ❌ - Consider refactoring

**Key Design Decisions**:

1. **CCN has highest weight (50%)** - Decision complexity is most important
2. **No Parameter Count** - Parameter count alone doesn't indicate complexity (object can be more complex than many simple params)
3. **Code Density > Raw Token Count** - Tokens per line is more meaningful than total tokens
4. **Cap at reasonable limits** - Prevents any single metric from dominating

**Function Implementation**: `calculate_complexity_score(nloc, ccn, token_count)`

## Output Format

The tool outputs a formatted table with the following columns:

```text
+------+-----+-------+-------+-----------+------+---------+
| NLOC | CCN | Token | Param | Function  | Line | File    |
+=========================================================+
| 7    | 2   | 30    | 1     | calculateTotal | 1    | test.js |
+------+-----+-------+-------+-----------+------+---------+
```

## Code Architecture

### FunctionInfo Structure

```rust
pub struct FunctionInfo {
    pub name: Option<String>,      // Function name or None for anonymous
    pub start_line: usize,         // Starting line number (1-based)
    pub parameter_count: usize,     // Number of parameters
    pub nloc: usize,               // Non-commenting lines of code
    pub token_count: usize,        // Total token count
    pub ccn: usize,                // Cyclomatic complexity number
}
```

### Analysis Pipeline

1. **Parsing Phase**:
   - Use tree-sitter to parse source code into CST
   - Support JavaScript and TypeScript grammars

2. **Function Detection**:
   - Traverse tree to find function nodes
   - Support multiple function types (declaration, expression, arrow, method)

3. **Metrics Calculation**:
   - Calculate all 6 metrics at function creation time
   - Store results in FunctionInfo struct

4. **Output Generation**:
   - Format results as a table using comfy-table
   - Display function metrics in readable format

### Testing Strategy

- **Unit Tests**: Test individual metric calculations
- **Integration Tests**: Test complete analysis pipeline
- **Demo Files**: Comprehensive test files covering edge cases:
  - `demo/test.js`, `demo/test.ts`: Basic functionality
  - `demo/control_flow.js`: Complex control structures
  - `demo/loops.js`: Various loop types
  - `demo/function_types.js`: Different function patterns
  - `demo/typescript_advanced.ts`: Advanced TypeScript features
  - `demo/validation_test.js`: Known-expected results

## JS/TS Function Node Types to Detect

- `function_declaration` - function foo() {}
- `function_expression` - const foo = function() {}
- `arrow_function` - const foo = () => {}
- `method_definition` - class methods, getters, setters
- `generator_function_declaration` - function* foo() {}

## Branch Node Types for CCN Calculation

- `if_statement`
- `for_statement`
- `for_in_statement`
- `while_statement`
- `do_statement`
- `switch_case` (each case)
- `ternary_expression` / `conditional_expression`
- `catch_clause`
- `&&` and `||` binary expressions

---

## Dynamic Analysis (Runtime Tracing) - Planned Feature

### Overview

Static analysis provides ~70% accuracy in understanding code complexity. Dynamic analysis through runtime tracing can improve this by measuring **actual execution paths**.

**Goal**: Determine how many lines of code are actually executed at runtime, identifying dead code and rarely-used branches.

### Architecture

```
┌─────────────────────────────────────────────────────────────────┐
│                     LynxEye Dynamic Analysis                     │
├─────────────────────────────────────────────────────────────────┤
│                                                                  │
│  Source Code ──► Tree-sitter Parse ──► AST Instrumentation      │
│                                              │                   │
│                                              ▼                   │
│                                    Instrumented Code             │
│                                              │                   │
│                                              ▼                   │
│                          Runtime Execution (Node.js/rustc/etc)   │
│                                              │                   │
│                                              ▼                   │
│                                    Trace Data Collection         │
│                                              │                   │
│                                              ▼                   │
│                              Analysis Report (LiveRate, etc)     │
│                                                                  │
└─────────────────────────────────────────────────────────────────┘
```

### Instrumentation Strategy

#### JavaScript/TypeScript Instrumentation

**Original Code**:
```javascript
function calculate(x, y) {
  if (x > 0) {
    return x + y;
  }
  return y;
}
```

**Instrumented Code**:
```javascript
const __lynx = require('./__lynx_runtime');
function calculate(x, y) {
  __lynx.hit('file.js', 2);
  if (x > 0) {
    __lynx.hit('file.js', 3);
    return x + y;
  }
  __lynx.hit('file.js', 5);
  return y;
}
```

#### Instrumentation Rules

| Code Pattern | Instrumentation Approach |
|--------------|-------------------------|
| Statement | Insert `__lynx.hit()` before each statement |
| Single-line if | `if (x) return y;` → `if (x) { __lynx.hit(); return y; }` |
| Arrow function | `x => x+1` → `x => { __lynx.hit(); return x+1; }` |
| Ternary expression | Track condition evaluation only |
| Block statement | Insert at start of block |

#### Runtime Collector (`__lynx_runtime.js`)

```javascript
const hits = new Map();

module.exports = {
  hit(file, line) {
    const key = `${file}:${line}`;
    hits.set(key, (hits.get(key) || 0) + 1);
  },
  
  getReport() {
    return Object.fromEntries(hits);
  },
  
  reset() {
    hits.clear();
  }
};

// Output report on process exit
process.on('exit', () => {
  const report = module.exports.getReport();
  require('fs').writeFileSync(
    '__lynx_trace.json',
    JSON.stringify(report, null, 2)
  );
});
```

### New Metrics

#### Live Rate (Execution Coverage)

**Definition**: Percentage of code lines that were actually executed during runtime.

**Formula**:
```
LiveRate = (Executed Lines / Total NLOC) × 100%
```

**Interpretation**:
- **90-100%**: Most code is actively used ✅
- **70-90%**: Some unused branches (normal for error handling)
- **50-70%**: Significant dead code ⚠️
- **< 50%**: Major dead code problem ❌

#### Execution Frequency

**Definition**: How many times each line was executed.

**Use Cases**:
- Identify hot paths (frequently executed code)
- Find cold paths (rarely executed, potential dead code)
- Performance optimization targets

### CLI Interface

```bash
# Static analysis only (current behavior)
lynx_eye src/

# Dynamic analysis with entry point
lynx_eye --trace src/ --entry main.js

# Dynamic analysis with test command
lynx_eye --trace src/ --test "npm test"

# Dynamic analysis with custom Node.js path
lynx_eye --trace src/ --entry main.js --node /usr/local/bin/node
```

### Output Format (with Dynamic Analysis)

```
+------+-----+-------+-------+-------+----------+----------------+------+
| NLOC | CCN | Token | Param | Score | LiveRate | Function       | File |
+========================================================================+
| 100  | 8   | 450   | 3     | 52.3  | 85%      | processOrder   | a.js |
| 50   | 3   | 200   | 1     | 28.1  | 100%     | calculateTax   | b.js |
| 30   | 5   | 150   | 2     | 35.0  | 60%      | legacyHandler  | c.js |
+------+-----+-------+-------+-------+----------+----------------+------+

Dead Code Report:
  legacyHandler (c.js:45-75)
    - Lines 50-60: Never executed (error handling branch)
    - Lines 70-75: Never executed (deprecated logic)
```

### Implementation Phases

#### Phase 1: JavaScript Instrumentation (MVP) ✅ Completed
- [x] Parse JS with tree-sitter
- [x] Generate instrumented code with `__lynx.hit()` calls
- [x] Create `__lynx_runtime.js` collector
- [x] Execute with Node.js and collect trace data
- [x] Calculate LiveRate per function
- [x] Output combined static + dynamic report
- [x] Multi-file support (cross-file require/import tracking)

#### Phase 2: TypeScript Support ✅ Completed
- [x] Reuse JS instrumentation logic (TS is superset of JS)
- [x] Detect ts-node/tsx for execution
- [x] Handle TypeScript-specific syntax in instrumentation
- [x] Test with .ts and .tsx files

#### Phase 3: Multi-language Extension
- [ ] Abstract instrumentation interface (`trait Instrumenter`) - will do when adding Rust
- [ ] Rust instrumentation (proc macros or source rewriting)
- [ ] Other languages as needed

### TypeScript Dynamic Analysis (Phase 2 Details)

#### Approach: Direct TS Instrumentation + ts-node Execution

**Why this approach**:
1. Line numbers stay consistent with source .ts files
2. No intermediate compilation step needed
3. `__lynx.hit()` is pure JS - valid in TypeScript without type annotations
4. tree-sitter-typescript already handles TS parsing

**Instrumentation Example**:

```typescript
// Original TypeScript
interface User {
  name: string;
  age: number;
}

function greet(user: User): string {
  if (user.age > 18) {
    return `Hello, ${user.name}!`;
  }
  return `Hi, ${user.name}!`;
}
```

```typescript
// Instrumented TypeScript (still valid TS)
const __lynx = require('./__lynx_runtime.js');

interface User {
  name: string;
  age: number;
}

function greet(user: User): string {
  __lynx.hit('file.ts', 8);
  if (user.age > 18) {
    __lynx.hit('file.ts', 9);
    return `Hello, ${user.name}!`;
  }
  __lynx.hit('file.ts', 11);
  return `Hi, ${user.name}!`;
}
```

**Key Points**:
- `interface`, `type`, and type annotations are NOT instrumented (they don't execute)
- Only executable statements get `__lynx.hit()` calls
- The instrumented code is still valid TypeScript

#### Execution Strategy

```bash
# Priority order for TS execution:
1. tsx (fastest, recommended)
2. ts-node
3. npx ts-node (fallback)
```

**Detection Logic**:
```rust
fn find_ts_executor() -> Result<String, String> {
    // Try tsx first (faster)
    if command_exists("tsx") {
        return Ok("tsx".to_string());
    }
    // Try ts-node
    if command_exists("ts-node") {
        return Ok("ts-node".to_string());
    }
    // Try npx ts-node
    if command_exists("npx") {
        return Ok("npx ts-node".to_string());
    }
    Err("TypeScript executor not found. Install tsx or ts-node.")
}
```

#### TS-Specific Considerations

| TS Feature | Instrumentation Behavior |
|------------|-------------------------|
| `interface` | Skip (no runtime code) |
| `type` alias | Skip (no runtime code) |
| Type annotations | Preserve as-is |
| `enum` | Instrument value assignments |
| `namespace` | Instrument inner statements |
| Decorators | Instrument decorated functions |
| Generic functions | Treat like regular functions |

#### File Detection

```rust
fn is_typescript_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("ts" | "tsx" | "mts" | "cts")
    )
}
```

### Technical Challenges & Solutions

| Challenge | Solution |
|-----------|----------|
| Preserving source maps | Track original line numbers during instrumentation |
| Import/require paths | Keep relative paths unchanged, inject runtime at execution |
| Async code | `__lynx.hit()` is synchronous, doesn't affect async flow |
| Large codebases | Instrument only target files, not node_modules |
| TypeScript types | Types are not instrumented (no runtime effect) |
| Expression statements | Wrap in blocks: `x && y` → `((__lynx.hit(), x) && y)` |
| TS execution | Auto-detect tsx/ts-node, guide user to install if missing |

### File Structure

```
src/
├── analysis.rs          # Static analysis
├── parser.rs            # Tree-sitter parsing
├── languages/           # Language configs
│   ├── mod.rs
│   ├── javascript.rs
│   └── rust.rs
├── trace/               # Dynamic analysis
│   ├── mod.rs           # TraceData, FunctionTraceInfo
│   ├── instrumenter.rs  # JS/TS instrumentation
│   ├── executor.rs      # Node.js/ts-node execution
│   ├── reporter.rs      # Report generation
│   └── runtime/
│       └── js_runtime.js  # Runtime collector (works for both JS and TS)
├── lib.rs
└── main.rs
```

### Prerequisites for Users

Dynamic analysis requires the target language runtime:

| Language | Requirement | Recommended |
|----------|-------------|-------------|
| JavaScript | Node.js (v14+) | - |
| TypeScript | Node.js + tsx or ts-node | `npm i -g tsx` |
| Rust | rustc + cargo | 🔜 Planned |

LynxEye will detect and guide users to install missing dependencies.
