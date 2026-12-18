use std::process::Command;

#[test]
fn cli_json_output_is_valid_and_contains_demo_functions() {
    let output = Command::new(env!("CARGO_BIN_EXE_lynx_eye"))
        .args(["--format", "json", "demo/test.js"])
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("failed to execute lynx_eye");

    assert!(
        output.status.success(),
        "lynx_eye exited with {:?}: {}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );

    let stdout = String::from_utf8(output.stdout).expect("stdout was not valid UTF-8");
    let value: serde_json::Value =
        serde_json::from_str(&stdout).expect("stdout was not valid JSON");

    let functions = value
        .as_array()
        .expect("JSON output should be an array of functions");
    assert_eq!(
        functions.len(),
        4,
        "demo/test.js should produce exactly four functions"
    );

    let names: Vec<&str> = functions
        .iter()
        .map(|function| {
            function
                .get("name")
                .and_then(serde_json::Value::as_str)
                .expect("each function should have a string name")
        })
        .collect();

    for expected in ["calculateTotal", "anonymous@L9-L11", "add", "subtract"] {
        assert!(
            names.contains(&expected),
            "expected function {expected:?} in {names:?}"
        );
    }

    for function in functions {
        for field in [
            "name",
            "start_line",
            "end_line",
            "nloc",
            "ccn",
            "token_count",
            "parameter_count",
            "complexity_score",
            "file",
            "is_anonymous",
        ] {
            assert!(
                function.get(field).is_some(),
                "function entry is missing field {field:?}: {function}"
            );
        }
        assert_eq!(
            function.get("file").and_then(serde_json::Value::as_str),
            Some("test.js"),
            "file should be relative to demo/"
        );
    }
}
