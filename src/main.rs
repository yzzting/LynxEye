use clap::{Parser, ValueEnum};
use comfy_table::Table;
use std::path::{Path, PathBuf};
use std::process;

mod analysis;
mod parser;

use analysis::CodeAnalyzer;

/// Lynx Eye - A code analysis tool for JavaScript and TypeScript
#[derive(Parser)]
#[command(name = "lynx_eye")]
#[command(about = "Analyze code metrics for JavaScript and TypeScript files")]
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

    /// Output file (default: stdout)
    #[arg(short, long, help = "Write output to file")]
    output: Option<PathBuf>,
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
    Csv,
}

fn main() {
    let cli = Cli::parse();

    // Collect all files to analyze
    let mut files_to_analyze = Vec::new();

    for path in &cli.files {
        if path.is_file() {
            if is_supported_file(path) {
                files_to_analyze.push(path.clone());
            } else {
                eprintln!("Warning: Unsupported file type: {}", path.display());
            }
        } else if path.is_dir() {
            if cli.recursive {
                collect_files_recursive(path, &mut files_to_analyze);
            } else {
                collect_files(path, &mut files_to_analyze);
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

    for file_path in files_to_analyze {
        match std::fs::read_to_string(&file_path) {
            Ok(code) => {
                let path_str = file_path.to_string_lossy();
                let functions = if path_str.ends_with(".js") {
                    match analyzer.analyze_javascript(&code, &path_str) {
                        Ok(funcs) => funcs,
                        Err(e) => {
                            eprintln!("Error analyzing {}: {}", file_path.display(), e);
                            continue;
                        }
                    }
                } else if path_str.ends_with(".ts") {
                    match analyzer.analyze_typescript(&code, &path_str) {
                        Ok(funcs) => funcs,
                        Err(e) => {
                            eprintln!("Error analyzing {}: {}", file_path.display(), e);
                            continue;
                        }
                    }
                } else {
                    eprintln!(
                        "Warning: Skipping unsupported file: {}",
                        file_path.display()
                    );
                    continue;
                };

                // Store file path with each function for display
                let file_name = file_path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("unknown");

                for func in functions {
                    all_functions.push((func, file_name.to_string()));
                }
            }
            Err(e) => {
                eprintln!("Error reading file {}: {}", file_path.display(), e);
                continue;
            }
        }
    }

    // Filter functions based on thresholds
    // COMPATIBILITY NOTE: Using map_or() instead of is_none_or() for Rust 1.70.0 compatibility
    // is_none_or() was added in Rust 1.80.0, so we use map_or(true, ...) as fallback
    // When MSRV >= 1.80.0, this can be simplified using is_none_or()
    #[allow(clippy::unnecessary_map_or)]
    let filtered_functions: Vec<_> = all_functions
        .into_iter()
        .filter(|(func, _)| {
            (cli.min_nloc.map_or(true, |min_nloc| func.nloc >= min_nloc))
                && (cli.min_ccn.map_or(true, |min_ccn| func.ccn >= min_ccn))
                && (cli
                    .min_params
                    .map_or(true, |min_params| func.parameter_count >= min_params))
                && (cli
                    .min_score
                    .map_or(true, |min_score| func.complexity_score >= min_score))
        })
        .collect();

    // Generate output
    let output = match cli.format {
        OutputFormat::Table => generate_table_output(&filtered_functions),
        OutputFormat::Json => generate_json_output(&filtered_functions),
        OutputFormat::Csv => generate_csv_output(&filtered_functions),
    };

    // Write output
    match cli.output {
        Some(path) => {
            if let Err(e) = std::fs::write(&path, output) {
                eprintln!("Error writing to output file {}: {}", path.display(), e);
                process::exit(1);
            }
        }
        None => print!("{}", output),
    }
}

fn is_supported_file(path: &Path) -> bool {
    // COMPATIBILITY NOTE: Using map_or() instead of is_some_and() for Rust 1.70.0 compatibility
    // is_some_and() was added in Rust 1.80.0, so we use map_or(false, ...) as fallback
    // When MSRV >= 1.80.0, this can be simplified using is_some_and()
    #[allow(clippy::unnecessary_map_or)]
    let result = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map_or(false, |ext_str| matches!(ext_str, "js" | "ts"));
    result
}

fn collect_files(dir: &PathBuf, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_supported_file(&path) {
                files.push(path);
            }
        }
    }
}

fn collect_files_recursive(dir: &PathBuf, files: &mut Vec<PathBuf>) {
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && is_supported_file(&path) {
                files.push(path);
            } else if path.is_dir() {
                collect_files_recursive(&path, files);
            }
        }
    }
}

fn generate_table_output(functions: &[(analysis::FunctionInfo, String)]) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let mut table = Table::new();
    table.set_header(vec![
        "NLOC", "CCN", "Token", "Param", "Score", "Function", "Line", "File",
    ]);

    for (function, file_name) in functions {
        let name = function.name.as_deref().unwrap_or("anonymous");

        table.add_row(vec![
            function.nloc.to_string(),
            function.ccn.to_string(),
            function.token_count.to_string(),
            function.parameter_count.to_string(),
            format!("{:.1}", function.complexity_score),
            name.to_string(),
            function.start_line.to_string(),
            file_name.to_string(),
        ]);
    }

    format!("{}\n", table)
}

fn generate_json_output(functions: &[(analysis::FunctionInfo, String)]) -> String {
    use serde_json::json;

    let json_array: Vec<_> = functions
        .iter()
        .map(|(f, file_name)| {
            json!({
                "name": f.name.as_deref().unwrap_or("anonymous"),
                "start_line": f.start_line,
                "nloc": f.nloc,
                "ccn": f.ccn,
                "token_count": f.token_count,
                "parameter_count": f.parameter_count,
                "complexity_score": f.complexity_score,
                "file": file_name,
            })
        })
        .collect();

    format!("{}\n", json!(json_array))
}

fn generate_csv_output(functions: &[(analysis::FunctionInfo, String)]) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let mut csv = "NLOC,CCN,Token,Param,Score,Function,Line,File\n".to_string();

    for (function, file_name) in functions {
        let name = function.name.as_deref().unwrap_or("anonymous");
        csv.push_str(&format!(
            "{},{},{},{},{:.1},{},{},{}\n",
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

    csv
}
