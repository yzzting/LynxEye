mod parser;
mod analysis;

use analysis::CodeAnalyzer;
use std::env;
use comfy_table::Table;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <file_path>", args[0]);
        std::process::exit(1);
    }

    let file_path = &args[1];
    let code = std::fs::read_to_string(file_path)?;

    let mut analyzer = CodeAnalyzer::new();

    // Determine language type based on file extension
    let functions = if file_path.ends_with(".js") {
        analyzer.analyze_javascript(&code, file_path)?
    } else if file_path.ends_with(".ts") {
        analyzer.analyze_typescript(&code, file_path)?
    } else {
        eprintln!("Unsupported file type. Only .js and .ts files are supported.");
        std::process::exit(1);
    };

    
      // Create beautiful table with comfy-table
    let mut table = Table::new();
    table.set_header(vec!["NLOC", "CCN", "Token", "Param", "Function", "Line", "File"]);

    // For simplicity, output basic function information without complex node lookup
    for function in functions {
        // Simplified NLOC calculation - just count lines in function
        let nloc = if function.end_line > function.start_line {
            function.end_line - function.start_line + 1
        } else {
            1
        };

        // Simplified CCN calculation - base complexity is 1
        let ccn = 1;

        // Simplified token calculation - estimate based on line count
        let tokens = nloc * 3; // Simple estimation

        let name = function.name.as_deref().unwrap_or("anonymous");
        let filename = file_path.split('/').last().unwrap_or(file_path);

        // Add row with styling
        table.add_row(vec![
            nloc.to_string(),
            ccn.to_string(),
            tokens.to_string(),
            function.parameter_count.to_string(),
            name.to_string(),
            function.start_line.to_string(),
            filename.to_string(),
        ]);
    }

    println!("{}", table);

    Ok(())
}