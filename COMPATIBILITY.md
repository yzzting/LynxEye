# Compatibility Notes

This project now focuses on using modern Rust features and is tested against the latest stable Rust version.

## Current Approach

### Testing Strategy
- **GitHub Actions**: Tests against the latest stable Rust version only
- **Benefits**: Simplified CI/CD pipeline, uses modern Rust features, ensures code quality

### Modern Rust Features Used
- **Edition**: Rust 2024 edition
- **Methods**: `Option::is_none_or()` and `Option::is_some_and()`
- **Clippy**: Strict code quality enforcement

## Legacy Compatibility (Historical)

Previously, this project maintained compatibility with Rust 1.70.0, which required several workarounds. This approach has been discontinued in favor of using modern Rust features.

If backward compatibility is needed in the future, the historical approach included:
- Edition downgrades
- Method compatibility workarounds
- Clippy lint management
- Cargo.lock version handling

See Git history for details on the previous compatibility strategy.