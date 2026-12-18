use std::process::Command;

fn parse_csv(input: &str) -> Vec<Vec<String>> {
    let mut records = Vec::new();
    let mut record = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut chars = input.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    field.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                field.push(c);
            }
        } else {
            match c {
                '"' => in_quotes = true,
                ',' => record.push(std::mem::take(&mut field)),
                '\r' => {
                    if chars.peek() == Some(&'\n') {
                        chars.next();
                    }
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                }
                '\n' => {
                    record.push(std::mem::take(&mut field));
                    records.push(std::mem::take(&mut record));
                }
                _ => field.push(c),
            }
        }
    }

    assert!(!in_quotes, "unterminated quoted CSV field in output");
    if !field.is_empty() || !record.is_empty() {
        record.push(field);
        records.push(record);
    }

    records
}

#[test]
fn cli_csv_output_is_valid_and_contains_demo_functions() {
    let output = Command::new(env!("CARGO_BIN_EXE_lynx_eye"))
        .args(["--format", "csv", "demo/test.js"])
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
    let records = parse_csv(&stdout);

    let header = records.first().expect("CSV output should have a header row");
    assert_eq!(
        header,
        &[
            "NLOC".to_string(),
            "CCN".to_string(),
            "Token".to_string(),
            "Param".to_string(),
            "Score".to_string(),
            "Function".to_string(),
            "Line".to_string(),
            "File".to_string(),
        ],
        "unexpected CSV header"
    );

    let rows = &records[1..];
    assert_eq!(
        rows.len(),
        4,
        "demo/test.js should produce exactly four function rows"
    );

    for row in rows {
        assert_eq!(
            row.len(),
            header.len(),
            "each CSV row should have the same number of columns as the header: {row:?}"
        );
        row[0].parse::<usize>().expect("NLOC should be an integer");
        row[1].parse::<usize>().expect("CCN should be an integer");
        row[2]
            .parse::<usize>()
            .expect("Token should be an integer");
        row[3]
            .parse::<usize>()
            .expect("Param should be an integer");
        row[4].parse::<f64>().expect("Score should be a number");
        row[6].parse::<usize>().expect("Line should be an integer");
        assert!(!row[7].is_empty(), "File should not be empty");
    }

    let names: Vec<&str> = rows.iter().map(|row| row[5].as_str()).collect();
    for expected in ["calculateTotal", "add", "subtract"] {
        assert!(
            names.contains(&expected),
            "expected function {expected:?} in {names:?}"
        );
    }

    let calculate_total = rows
        .iter()
        .find(|row| row[5] == "calculateTotal")
        .expect("calculateTotal row should be present");

    assert_eq!(
        calculate_total[3].parse::<usize>().unwrap(),
        1,
        "calculateTotal should have one parameter"
    );
    assert_eq!(
        calculate_total[6].parse::<usize>().unwrap(),
        1,
        "calculateTotal should start on line 1"
    );
    assert_eq!(
        calculate_total[7], "test.js",
        "file should be relative to demo/"
    );
}
