//! Dynamic Analysis Module
//!
//! This module provides runtime tracing capabilities for code analysis.
//! It instruments source code to track execution paths and calculates
//! metrics like LiveRate (percentage of code actually executed).

pub mod executor;
pub mod instrumenter;
pub mod reporter;

use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Trace data collected from runtime execution
#[derive(Debug, Default)]
pub struct TraceData {
    /// Map of "file:line" -> execution count
    pub hits: HashMap<String, usize>,
    /// Map of "file" -> set of instrumented lines
    pub instrumented_lines: HashMap<String, HashSet<usize>>,
}

impl TraceData {
    pub fn new() -> Self {
        Self {
            hits: HashMap::new(),
            instrumented_lines: HashMap::new(),
        }
    }

    /// Load trace data from JSON file
    pub fn from_json_file(path: &Path) -> Result<Self, String> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| format!("Failed to read trace file: {}", e))?;

        let hits: HashMap<String, usize> = serde_json::from_str(&content)
            .map_err(|e| format!("Failed to parse trace JSON: {}", e))?;

        Ok(Self {
            hits,
            instrumented_lines: HashMap::new(),
        })
    }

    /// Add instrumented lines for a file
    pub fn add_instrumented_lines(&mut self, file: &str, lines: HashSet<usize>) {
        self.instrumented_lines.insert(file.to_string(), lines);
    }

    /// Get instrumented lines for a file
    pub fn get_instrumented_lines(&self, file: &str) -> Option<&HashSet<usize>> {
        self.instrumented_lines.get(file)
    }

    /// Check if a specific line was executed
    pub fn was_executed(&self, file: &str, line: usize) -> bool {
        let key = format!("{}:{}", file, line);
        self.hits.contains_key(&key)
    }

    /// Get execution count for a specific line
    pub fn execution_count(&self, file: &str, line: usize) -> usize {
        let key = format!("{}:{}", file, line);
        *self.hits.get(&key).unwrap_or(&0)
    }
}

/// Result of dynamic analysis for a function
#[derive(Debug)]
pub struct FunctionTraceInfo {
    /// Function name
    pub name: String,
    /// Start line
    pub start_line: usize,
    /// End line
    pub end_line: usize,
    /// Total lines that could be executed (NLOC)
    pub total_lines: usize,
    /// Lines that were actually executed
    pub executed_lines: usize,
    /// Live rate (executed / total * 100)
    pub live_rate: f64,
    /// Lines that were never executed
    pub dead_lines: Vec<usize>,
}

impl FunctionTraceInfo {
    pub fn calculate_live_rate(executed: usize, total: usize) -> f64 {
        if total == 0 {
            return 100.0;
        }
        (executed as f64 / total as f64) * 100.0
    }
}
