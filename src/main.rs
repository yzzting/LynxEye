mod parser;
mod analysis;

use analysis::CodeAnalyzer;
use std::env;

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

        println!("{}", function.output(nloc, ccn, tokens, file_path));
    }

    Ok(())
}