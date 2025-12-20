// Integration tests for the Lynx Eye CLI tool
// These tests simulate end-to-end usage scenarios

use std::fs;
use std::path::Path;
use std::process::Command;

// Helper function to run the CLI with a file and capture output
fn run_cli_with_file(file_path: &str) -> Result<String, Box<dyn std::error::Error>> {
    let output = Command::new("cargo")
        .args(["run", "--quiet", "--", file_path])
        .current_dir(env!("CARGO_MANIFEST_DIR")) // Ensure we're in the right directory
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        return Err(format!(
            "CLI failed with exit code: {}. stderr: {}, stdout: {}",
            output.status.code().unwrap_or(-1),
            stderr,
            stdout
        )
        .into());
    }

    Ok(String::from_utf8(output.stdout)?)
}

// Helper function to create a temporary test file
fn create_test_file(filename: &str, content: &str) -> String {
    let base_dir = env!("CARGO_MANIFEST_DIR");
    let file_path = format!("{}/{}", base_dir, filename);

    // Remove file if it exists
    if Path::new(&file_path).exists() {
        let _ = fs::remove_file(&file_path);
    }

    // Write new content
    if let Err(e) = fs::write(&file_path, content) {
        panic!("Failed to write to file {}: {}", file_path, e);
    }

    file_path
}

// Helper function to clean up test file
fn cleanup_test_file(filename: &str) {
    let base_dir = env!("CARGO_MANIFEST_DIR");
    let file_path = format!("{}/{}", base_dir, filename);
    let _ = fs::remove_file(&file_path);
}

#[test]
fn test_cli_simple_javascript_file() {
    let content = r#"function calculateTotal(items) {
    let total = 0;
    for (let item of items) {
        total += item.price;
    }
    return total;
}

const add = (a, b) => a + b;"#;

    let filename = "test_simple.js";
    let file_path = create_test_file(filename, content);

    let output = run_cli_with_file(&file_path).expect("CLI should run successfully");

    // Should contain expected metrics in output
    assert!(output.contains("calculateTotal"));
    // Arrow functions now show line range (e.g., anonymous@L9-L9)
    assert!(output.contains("anonymous@L"));
    assert!(output.contains(filename));

    // Should show the table structure
    assert!(output.contains("NLOC"));
    assert!(output.contains("CCN"));
    assert!(output.contains("Token"));

    cleanup_test_file(filename);
}

#[test]
fn test_cli_typescript_file() {
    let content = r#"function calculateTotal(items: number[]): number {
    let total = 0;
    for (const item of items) {
        total += item.price;
    }
    return total;
}

class Calculator {
    add(a: number, b: number): number {
        return a + b;
    }
}"#;

    let filename = "test_typescript.ts";
    let file_path = create_test_file(filename, content);

    let output = run_cli_with_file(&file_path).expect("CLI should run successfully");

    // Should contain expected metrics in output
    assert!(output.contains("calculateTotal"));
    assert!(output.contains("add")); // Class method should be detected
    assert!(output.contains(filename));

    cleanup_test_file(filename);
}

#[test]
fn test_cli_demo_files() {
    // Test with the actual demo files in the project
    let demo_files = ["demo/test.js", "demo/test.ts"];

    for demo_file in &demo_files {
        if Path::new(demo_file).exists() {
            let result = run_cli_with_file(demo_file);

            // Should successfully process demo files
            assert!(
                result.is_ok(),
                "Should successfully process demo file: {}",
                demo_file
            );

            let output = result.unwrap();

            // Should contain file name in output
            assert!(output.contains("test") || output.contains("demo"));
        }
    }
}

#[test]
fn test_cli_file_not_found() {
    // Test with non-existent file
    let result = run_cli_with_file("non_existent_file.js");

    // Should handle file not found gracefully
    assert!(result.is_err());
}

#[test]
fn test_cli_empty_file() {
    let content = "// Just a comment file\n// No functions here\nconst a = 1;";
    let filename = "test_empty.js";
    let file_path = create_test_file(filename, content);

    let result = run_cli_with_file(&file_path);

    // Should succeed and show "No functions found"
    assert!(result.is_ok());
    let output = result.unwrap();
    assert!(output.contains("No functions found"));

    cleanup_test_file(filename);
}
