use clap::{Parser, ValueEnum};
use comfy_table::Table;
use std::path::{Path, PathBuf};
use std::process;

// Use the library's modules instead of re-declaring them
use lynx_eye::trace::{TraceData, executor::JsExecutor, instrumenter::JsInstrumenter, reporter};
use lynx_eye::{CodeAnalyzer, FunctionInfo, Language};

/// Lynx Eye - A code analysis tool for JavaScript, TypeScript, and Rust
#[derive(Parser)]
#[command(name = "lynx_eye")]
#[command(about = "Analyze code metrics for JavaScript, TypeScript, and Rust files")]
#[command(version = env!("CARGO_PKG_VERSION"))]
#[command(author = env!("CARGO_PKG_AUTHORS"))]
struct Cli {
    /// Input files or directories to analyze
    #[arg(required = true, help = "Files to analyze")]
    files: Vec<PathBuf>,

    /// Output format
    #[arg(
        short,
        long,
        value_enum,
        default_value = "table",
        help = "Output format"
    )]
    format: OutputFormat,

    /// Recursively analyze directories
    #[arg(short, long, help = "Process directories recursively")]
    recursive: bool,

    /// Only show functions exceeding these thresholds
    #[arg(long, help = "Show only functions with NLOC >= VALUE")]
    min_nloc: Option<usize>,

    #[arg(long, help = "Show only functions with CCN >= VALUE")]
    min_ccn: Option<usize>,

    #[arg(long, help = "Show only functions with parameter count >= VALUE")]
    min_params: Option<usize>,

    #[arg(long, help = "Show only functions with complexity score >= VALUE")]
    min_score: Option<f64>,

    /// Skip empty functions (functions with no meaningful code)
    #[arg(long, help = "Skip empty functions like `constructor() {}`")]
    skip_empty: bool,

    /// Output file (default: stdout)
    #[arg(short, long, help = "Write output to file")]
    output: Option<PathBuf>,

    // Dynamic analysis options
    /// Enable dynamic analysis (runtime tracing)
    #[arg(long, help = "Enable dynamic analysis with runtime tracing")]
    trace: bool,

    /// Entry point file for dynamic analysis
    #[arg(long, help = "Entry point file to execute (e.g., main.js)")]
    entry: Option<PathBuf>,

    /// Test command for dynamic analysis
    #[arg(long, help = "Test command to run (e.g., \"npm test\")")]
    test_cmd: Option<String>,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
    Csv,
}

fn main() {
    let cli = Cli::parse();

    // Check if dynamic analysis is requested
    if cli.trace {
        run_dynamic_analysis(&cli);
        return;
    }

    // Static analysis mode (default)
    run_static_analysis(&cli);
}

fn run_static_analysis(cli: &Cli) {
    // Collect all files to analyze with their base paths for relative path calculation
    // (file_path, base_path) - base_path is the input directory/file for relative path display
    let mut files_to_analyze: Vec<(PathBuf, PathBuf)> = Vec::new();

    for path in &cli.files {
        if path.is_file() {
            if is_supported_file(path) {
                // For single files, use parent directory as base
                let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
                files_to_analyze.push((path.clone(), base));
            } else {
                eprintln!("Warning: Unsupported file type: {}", path.display());
            }
        } else if path.is_dir() {
            let base = path.clone();
            if cli.recursive {
                collect_files_recursive(path, &base, &mut files_to_analyze);
            } else {
                collect_files(path, &base, &mut files_to_analyze);
            }
        } else {
            eprintln!("Error: Path does not exist: {}", path.display());
            process::exit(1);
        }
    }

    if files_to_analyze.is_empty() {
        eprintln!("No supported files found to analyze.");
        process::exit(1);
    }

    // Analyze files
    let mut all_functions = Vec::new();
    let mut analyzer = CodeAnalyzer::new();

    for (file_path, base_path) in files_to_analyze {
        match std::fs::read_to_string(&file_path) {
            Ok(code) => {
                let path_str = file_path.to_string_lossy();

                // Use the new unified analyze method
                let functions = match analyzer.analyze(&code, &path_str) {
                    Ok(funcs) => funcs,
                    Err(e) => {
                        eprintln!("Error analyzing {}: {}", file_path.display(), e);
                        continue;
                    }
                };

                // Calculate relative path for display
                let display_path = file_path
                    .strip_prefix(&base_path)
                    .unwrap_or(&file_path)
                    .to_string_lossy()
                    .to_string();

                for func in functions {
                    all_functions.push((func, display_path.clone()));
                }
            }
            Err(e) => {
                eprintln!("Error reading file {}: {}", file_path.display(), e);
                continue;
            }
        }
    }

    // Filter functions based on thresholds
    let mut filtered_functions: Vec<_> = all_functions
        .into_iter()
        .filter(|(func, _)| {
            // Skip empty functions if requested
            // Empty = NLOC <= 1 and token_count <= 6 (just brackets/keywords)
            if cli.skip_empty && func.nloc <= 1 && func.token_count <= 6 {
                return false;
            }

            cli.min_nloc.is_none_or(|min_nloc| func.nloc >= min_nloc)
                && cli.min_ccn.is_none_or(|min_ccn| func.ccn >= min_ccn)
                && cli
                    .min_params
                    .is_none_or(|min_params| func.parameter_count >= min_params)
                && cli
                    .min_score
                    .is_none_or(|min_score| func.complexity_score >= min_score)
        })
        .collect();

    // Sort by complexity score (low to high)
    filtered_functions.sort_by(|(a, _), (b, _)| {
        a.complexity_score
            .partial_cmp(&b.complexity_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Generate output
    let output = match cli.format {
        OutputFormat::Table => generate_table_output(&filtered_functions, None),
        OutputFormat::Json => generate_json_output(&filtered_functions, None),
        OutputFormat::Csv => generate_csv_output(&filtered_functions, None),
    };

    // Write output
    match &cli.output {
        Some(path) => {
            if let Err(e) = std::fs::write(path, output) {
                eprintln!("Error writing to output file {}: {}", path.display(), e);
                process::exit(1);
            }
        }
        None => print!("{}", output),
    }
}

fn run_dynamic_analysis(cli: &Cli) {
    use lynx_eye::parser::CodeParser;

    println!("🔍 Starting dynamic analysis...\n");

    // Validate options
    if cli.entry.is_none() && cli.test_cmd.is_none() {
        eprintln!("Error: Dynamic analysis requires --entry or --test-cmd");
        eprintln!("  Example: lynx_eye --trace src/ --entry main.js");
        eprintln!("  Example: lynx_eye --trace src/ --entry main.ts");
        eprintln!("  Example: lynx_eye --trace src/ --test-cmd \"npm test\"");
        process::exit(1);
    }

    // Initialize executor
    let executor = match JsExecutor::new() {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Error: {}", e);
            process::exit(1);
        }
    };

    // Check if entry file is TypeScript
    let entry_is_ts = cli.entry.as_ref().is_some_and(|e| is_ts_file(e));

    // If entry is TypeScript, check for TS executor
    if entry_is_ts && !executor.has_ts_support() {
        eprintln!("Error: TypeScript executor not found.");
        eprintln!("Please install tsx (recommended) or ts-node:");
        eprintln!("  npm install -g tsx");
        eprintln!("  # or");
        eprintln!("  npm install -g ts-node typescript");
        process::exit(1);
    }

    if entry_is_ts {
        println!(
            "📘 TypeScript mode (using {})",
            executor.ts_executor_name().unwrap_or("unknown")
        );
    }

    // Setup runtime
    if let Err(e) = executor.setup_runtime() {
        eprintln!("Error setting up runtime: {}", e);
        process::exit(1);
    }

    // Collect JS/TS files
    let mut files_to_analyze: Vec<(PathBuf, PathBuf)> = Vec::new();
    for path in &cli.files {
        if path.is_file() {
            if is_js_or_ts_file(path) {
                let base = path.parent().unwrap_or(Path::new(".")).to_path_buf();
                files_to_analyze.push((path.clone(), base));
            }
        } else if path.is_dir() {
            let base = path.clone();
            if cli.recursive {
                collect_js_ts_files_recursive(path, &base, &mut files_to_analyze);
            } else {
                collect_js_ts_files(path, &base, &mut files_to_analyze);
            }
        }
    }

    if files_to_analyze.is_empty() {
        eprintln!("No JavaScript/TypeScript files found to analyze.");
        process::exit(1);
    }

    // Count JS and TS files
    let js_count = files_to_analyze
        .iter()
        .filter(|(p, _)| is_js_file(p))
        .count();
    let ts_count = files_to_analyze
        .iter()
        .filter(|(p, _)| is_ts_file(p))
        .count();
    println!(
        "📁 Found {} file(s) to instrument ({} JS, {} TS)",
        files_to_analyze.len(),
        js_count,
        ts_count
    );

    // Instrument files and collect instrumentation info
    let mut parser = CodeParser::new();
    let mut instrumenter = JsInstrumenter::new();
    let mut all_functions: Vec<(FunctionInfo, String)> = Vec::new();
    let mut analyzer = CodeAnalyzer::new();
    // Store instrumented lines per file for accurate LiveRate calculation
    let mut instrumented_lines_map: std::collections::HashMap<
        String,
        std::collections::HashSet<usize>,
    > = std::collections::HashMap::new();

    for (file_path, base_path) in &files_to_analyze {
        let code = match std::fs::read_to_string(file_path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Error reading {}: {}", file_path.display(), e);
                continue;
            }
        };

        let display_path = file_path
            .strip_prefix(base_path)
            .unwrap_or(file_path)
            .to_string_lossy()
            .to_string();

        // Determine language based on file extension
        let is_ts = is_ts_file(file_path);
        let language = if is_ts {
            Language::TypeScript
        } else {
            Language::JavaScript
        };

        // Parse and instrument
        let tree = match parser.parse(&code, language) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("Error parsing {}: {}", file_path.display(), e);
                continue;
            }
        };

        // Set TypeScript mode for instrumenter
        instrumenter.set_typescript(is_ts);
        let instrument_result = instrumenter.instrument(&code, &tree, &display_path);

        // Store instrumented lines for this file
        instrumented_lines_map.insert(
            display_path.clone(),
            instrument_result.instrumented_lines.clone(),
        );

        // Write instrumented code
        if let Err(e) = executor.write_instrumented(&instrument_result.code, &display_path) {
            eprintln!("Error writing instrumented code: {}", e);
            continue;
        }

        // Static analysis
        if let Ok(functions) = analyzer.analyze(&code, &file_path.to_string_lossy()) {
            for func in functions {
                all_functions.push((func, display_path.clone()));
            }
        }

        let file_type = if is_ts { "TS" } else { "JS" };
        println!(
            "  ✓ Instrumented: {} [{}] ({} traceable lines)",
            display_path,
            file_type,
            instrument_result.instrumented_lines.len()
        );
    }

    println!("\n🚀 Executing instrumented code...\n");

    // Execute
    let mut trace_data = if let Some(entry) = &cli.entry {
        let entry_name = entry.file_name().unwrap().to_string_lossy().to_string();
        let entry_path = executor.temp_dir().join(&entry_name);

        // Use appropriate executor based on file type
        let result = if entry_is_ts {
            executor.execute_typescript(&entry_path)
        } else {
            executor.execute(&entry_path)
        };

        match result {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Error executing code: {}", e);
                process::exit(1);
            }
        }
    } else if let Some(cmd) = &cli.test_cmd {
        match executor.execute_test_command(cmd) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("Error executing test command: {}", e);
                process::exit(1);
            }
        }
    } else {
        TraceData::new()
    };

    // Add instrumented lines info to trace data for accurate LiveRate calculation
    for (file, lines) in instrumented_lines_map {
        trace_data.add_instrumented_lines(&file, lines);
    }

    println!("\n📊 Analysis Results:\n");

    // Generate combined analysis
    let combined: Vec<_> = all_functions
        .iter()
        .map(|(func, file_name)| {
            reporter::CombinedAnalysis::new(func.clone(), file_name.clone()).with_trace(&trace_data)
        })
        .collect();

    // Filter and sort
    let mut filtered: Vec<_> = all_functions
        .into_iter()
        .filter(|(func, _)| {
            if cli.skip_empty && func.nloc <= 1 && func.token_count <= 6 {
                return false;
            }
            cli.min_nloc.is_none_or(|min| func.nloc >= min)
                && cli.min_ccn.is_none_or(|min| func.ccn >= min)
                && cli.min_score.is_none_or(|min| func.complexity_score >= min)
        })
        .collect();

    filtered.sort_by(|(a, _), (b, _)| {
        a.complexity_score
            .partial_cmp(&b.complexity_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Generate output with trace data
    let output = generate_table_output(&filtered, Some(&trace_data));
    print!("{}", output);

    // Print dead code report
    let dead_code_report = reporter::generate_dead_code_report(&combined);
    print!("{}", dead_code_report);

    // Cleanup hint
    println!(
        "\n💡 Instrumented files saved to: {}",
        executor.temp_dir().display()
    );
}

fn is_supported_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext_str| Language::from_extension(ext_str).is_some())
}

fn collect_files(dir: &Path, base: &Path, files: &mut Vec<(PathBuf, PathBuf)>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_supported_file(&path) {
                files.push((path, base.to_path_buf()));
            }
        }
    }
}

fn collect_files_recursive(dir: &Path, base: &Path, files: &mut Vec<(PathBuf, PathBuf)>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_supported_file(&path) {
                files.push((path, base.to_path_buf()));
            } else if path.is_dir() {
                collect_files_recursive(&path, base, files);
            }
        }
    }
}

fn is_js_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext_str| matches!(ext_str, "js" | "mjs" | "cjs"))
}

fn is_ts_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext_str| matches!(ext_str, "ts" | "tsx" | "mts" | "cts"))
}

fn is_js_or_ts_file(path: &Path) -> bool {
    is_js_file(path) || is_ts_file(path)
}

fn collect_js_ts_files(dir: &Path, base: &Path, files: &mut Vec<(PathBuf, PathBuf)>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_js_or_ts_file(&path) {
                files.push((path, base.to_path_buf()));
            }
        }
    }
}

fn collect_js_ts_files_recursive(dir: &Path, base: &Path, files: &mut Vec<(PathBuf, PathBuf)>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_js_or_ts_file(&path) {
                files.push((path, base.to_path_buf()));
            } else if path.is_dir() {
                // Skip node_modules
                if path.file_name().is_some_and(|n| n != "node_modules") {
                    collect_js_ts_files_recursive(&path, base, files);
                }
            }
        }
    }
}

fn generate_table_output(
    functions: &[(FunctionInfo, String)],
    trace_data: Option<&TraceData>,
) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let mut table = Table::new();

    if trace_data.is_some() {
        table.set_header(vec![
            "NLOC", "CCN", "Token", "Param", "Score", "LiveRate", "Function", "Line", "File",
        ]);
    } else {
        table.set_header(vec![
            "NLOC", "CCN", "Token", "Param", "Score", "Function", "Line", "File",
        ]);
    }

    for (function, file_name) in functions {
        let mut row = vec![
            function.nloc.to_string(),
            function.ccn.to_string(),
            function.token_count.to_string(),
            function.parameter_count.to_string(),
            format!("{:.1}", function.complexity_score),
        ];

        if let Some(trace) = trace_data {
            // Calculate live rate based on instrumented lines only
            let instrumented = trace.get_instrumented_lines(file_name);
            let mut executed = 0;
            let mut total = 0;

            for line in function.start_line..=function.end_line {
                // Only count lines that were instrumented
                let is_instrumented = instrumented
                    .map(|lines| lines.contains(&line))
                    .unwrap_or(false);

                if is_instrumented {
                    total += 1;
                    if trace.was_executed(file_name, line) {
                        executed += 1;
                    }
                }
            }

            let live_rate = if total > 0 {
                (executed as f64 / total as f64) * 100.0
            } else {
                100.0 // No instrumented lines = assume all executed
            };
            row.push(format!("{:.0}%", live_rate));
        }

        row.push(function.display_name());
        row.push(function.start_line.to_string());
        row.push(file_name.to_string());

        table.add_row(row);
    }

    format!("{}\n", table)
}

fn generate_json_output(
    functions: &[(FunctionInfo, String)],
    trace_data: Option<&TraceData>,
) -> String {
    use serde_json::json;

    let json_array: Vec<_> = functions
        .iter()
        .map(|(f, file_name)| {
            let mut obj = json!({
                "name": f.display_name(),
                "start_line": f.start_line,
                "end_line": f.end_line,
                "nloc": f.nloc,
                "ccn": f.ccn,
                "token_count": f.token_count,
                "parameter_count": f.parameter_count,
                "complexity_score": f.complexity_score,
                "file": file_name,
                "is_anonymous": f.name.is_none(),
            });

            if let Some(trace) = trace_data {
                let instrumented = trace.get_instrumented_lines(file_name);
                let mut executed = 0;
                let mut total = 0;

                for line in f.start_line..=f.end_line {
                    let is_instrumented = instrumented
                        .map(|lines| lines.contains(&line))
                        .unwrap_or(false);

                    if is_instrumented {
                        total += 1;
                        if trace.was_executed(file_name, line) {
                            executed += 1;
                        }
                    }
                }

                let live_rate = if total > 0 {
                    (executed as f64 / total as f64) * 100.0
                } else {
                    100.0
                };
                obj["live_rate"] = json!(live_rate);
                obj["executed_lines"] = json!(executed);
                obj["total_instrumented_lines"] = json!(total);
            }

            obj
        })
        .collect();

    format!("{}\n", json!(json_array))
}

fn generate_csv_output(
    functions: &[(FunctionInfo, String)],
    trace_data: Option<&TraceData>,
) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let header = if trace_data.is_some() {
        "NLOC,CCN,Token,Param,Score,LiveRate,Function,Line,File\n"
    } else {
        "NLOC,CCN,Token,Param,Score,Function,Line,File\n"
    };
    let mut csv = header.to_string();

    for (function, file_name) in functions {
        // Escape quotes in function name for CSV
        let name = function.display_name().replace('"', "\"\"");

        if let Some(trace) = trace_data {
            let instrumented = trace.get_instrumented_lines(file_name);
            let mut executed = 0;
            let mut total = 0;

            for line in function.start_line..=function.end_line {
                let is_instrumented = instrumented
                    .map(|lines| lines.contains(&line))
                    .unwrap_or(false);

                if is_instrumented {
                    total += 1;
                    if trace.was_executed(file_name, line) {
                        executed += 1;
                    }
                }
            }
            let live_rate = if total > 0 {
                (executed as f64 / total as f64) * 100.0
            } else {
                100.0
            };
            csv.push_str(&format!(
                "{},{},{},{},{:.1},{:.0}%,\"{}\",{},{}\n",
                function.nloc,
                function.ccn,
                function.token_count,
                function.parameter_count,
                function.complexity_score,
                live_rate,
                name,
                function.start_line,
                file_name
            ));
        } else {
            csv.push_str(&format!(
                "{},{},{},{},{:.1},\"{}\",{},{}\n",
                function.nloc,
                function.ccn,
                function.token_count,
                function.parameter_count,
                function.complexity_score,
                name,
                function.start_line,
                file_name
            ));
        }
    }

    csv
}
