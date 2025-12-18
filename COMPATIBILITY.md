# Compatibility Notes

This document tracks compatibility-related decisions and modifications made to ensure the project works across different Rust versions, particularly for CI/CD environments.

## GitHub Actions Compatibility

### Minimum Supported Rust Version (MSRV): 1.70.0

The project is currently configured to support Rust 1.70.0+ to ensure compatibility with GitHub Actions CI/CD pipeline.

### Edition Compatibility

- **Current Edition**: `2021` (changed from `2024`)
- **Reason**: Rust 1.70.0 does not support the `2024` edition, only `2015`, `2018`, and `2021`
- **Location**: [`Cargo.toml:6`](Cargo.toml#L6)
- **Future Action**: When MSRV is upgraded past 1.80.0, consider upgrading back to `2024` edition

### Method Compatibility

The following Rust methods are NOT available in Rust 1.70.0 (added in 1.80.0):
- `Option::is_none_or()`
- `Option::is_some_and()`

#### Current Workarounds

1. **Using `map_or()` instead of `is_none_or()`**
   ```rust
   // Instead of: cli.min_nloc.is_none_or(|min_nloc| func.nloc >= min_nloc)
   cli.min_nloc.map_or(true, |min_nloc| func.nloc >= min_nloc)
   ```

2. **Using `map_or()` instead of `is_some_and()`**
   ```rust
   // Instead of: f.name.as_ref().is_some_and(|n| n.contains("add"))
   f.name.as_ref().map_or(false, |n| n.contains("add"))
   ```

#### Locations of Workarounds

- [`src/main.rs:141-157`](src/main.rs#L141) - Function filtering logic
- [`src/main.rs:178-187`](src/main.rs#L178) - File type checking
- [`tests/analysis_tests.rs:153-157`](tests/analysis_tests.rs#L153) - Test assertions

### Clippy Compatibility

To prevent conflicts between newer Rust versions' clippy recommendations and MSRV requirements, the following attributes are used:

```rust
#[allow(clippy::unnecessary_map_or)]
```

This allows the use of `map_or()` even when newer Rust versions suggest `is_none_or()` or `is_some_and()`.

## Future Migration Path

When the Minimum Supported Rust Version is upgraded to 1.80.0 or higher:

1. **Upgrade Edition**: Change `edition` from `"2021"` to `"2024"` in `Cargo.toml`
2. **Replace Methods**:
   - Replace `map_or(true, |v| condition)` with `is_none_or(|v| condition)`
   - Replace `map_or(false, |v| condition)` with `is_some_and(|v| condition)`
3. **Remove Clippy Allow**: Remove `#[allow(clippy::unnecessary_map_or)]` attributes
4. **Update Documentation**: Update this file and `CHANGELOG.md`

## GitHub Actions Configuration

The current CI configuration tests against:
- **stable**: Latest stable Rust
- **beta**: Latest beta Rust
- **1.70.0**: Minimum Supported Rust Version

This ensures compatibility across the supported version range.