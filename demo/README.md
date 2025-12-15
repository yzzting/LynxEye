# Demo Files

This folder contains test files used to demonstrate the Lynx Eye code analysis tool.

## Files

- **test.js** - JavaScript test file containing various function types:
  - Function declarations
  - Arrow functions
  - Class methods

- **test.ts** - TypeScript test file containing the same functions with type annotations:
  - Typed function parameters
  - Return type annotations
  - Class with private property

## Usage

Run the Lynx Eye analyzer on these files:

```bash
# Analyze JavaScript file
cargo run demo/test.js

# Analyze TypeScript file
cargo run demo/test.ts
```

## Expected Output

Both files should output function metrics in the format:
```
NLOC CCN token param function@line@file
```

Example output:
```
7 1 21 1 anonymous@1@demo/test.js
3 1 9 2 anonymous@9@demo/test.js
3 1 9 2 add@14@demo/test.js
3 1 9 2 subtract@18@demo/test.js
```