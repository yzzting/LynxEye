use clap::{Parser, ValueEnum};
use comfy_table::Table;
use std::path::{Path, PathBuf};
use std::process;

// Use the library's modules instead of re-declaring them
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
}

#[derive(Clone, ValueEnum)]
enum OutputFormat {
    Table,
    Json,
    Csv,
}

fn main() {
    let cli = Cli::parse();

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

fn generate_table_output(functions: &[(FunctionInfo, String)]) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let mut table = Table::new();
    table.set_header(vec![
        "NLOC", "CCN", "Token", "Param", "Score", "Function", "Line", "File",
    ]);

    for (function, file_name) in functions {
        table.add_row(vec![
            function.nloc.to_string(),
            function.ccn.to_string(),
            function.token_count.to_string(),
            function.parameter_count.to_string(),
            format!("{:.1}", function.complexity_score),
            function.display_name(),
            function.start_line.to_string(),
            file_name.to_string(),
        ]);
    }

    format!("{}\n", table)
}

fn generate_json_output(functions: &[(FunctionInfo, String)]) -> String {
    use serde_json::json;

    let json_array: Vec<_> = functions
        .iter()
        .map(|(f, file_name)| {
            json!({
                "name": f.display_name(),
                "start_line": f.start_line,
                "nloc": f.nloc,
                "ccn": f.ccn,
                "token_count": f.token_count,
                "parameter_count": f.parameter_count,
                "complexity_score": f.complexity_score,
                "file": file_name,
                "is_anonymous": f.name.is_none(),
            })
        })
        .collect();

    format!("{}\n", json!(json_array))
}

fn generate_csv_output(functions: &[(FunctionInfo, String)]) -> String {
    if functions.is_empty() {
        return "No functions found matching the criteria.\n".to_string();
    }

    let mut csv = "NLOC,CCN,Token,Param,Score,Function,Line,File\n".to_string();

    for (function, file_name) in functions {
        // Escape quotes in function name for CSV
        let name = function.display_name().replace('"', "\"\"");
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

    csv
}
