//! Trace Reporter
//!
//! This module analyzes trace data and generates reports combining
//! static analysis with dynamic execution information.

use super::{FunctionTraceInfo, TraceData};
use crate::analysis::FunctionInfo;

/// Analyze trace data for a specific function
pub fn analyze_function_trace(
    func: &FunctionInfo,
    trace: &TraceData,
    file_name: &str,
) -> FunctionTraceInfo {
    let mut executed_lines = 0;
    let mut dead_lines = Vec::new();

    // Get the set of lines that were actually instrumented for this file
    let instrumented = trace.get_instrumented_lines(file_name);

    // Only check lines that were instrumented AND are within this function
    for line in func.start_line..=func.end_line {
        // If we have instrumentation info, only check instrumented lines
        // Otherwise fall back to checking all lines (less accurate)
        let should_check = instrumented
            .map(|lines| lines.contains(&line))
            .unwrap_or(true);

        if should_check {
            if trace.was_executed(file_name, line) {
                executed_lines += 1;
            } else {
                dead_lines.push(line);
            }
        }
    }

    // Total is the number of instrumented lines in this function, not NLOC
    let total_lines = if let Some(instr_lines) = instrumented {
        instr_lines
            .iter()
            .filter(|&&l| l >= func.start_line && l <= func.end_line)
            .count()
    } else {
        func.nloc
    };

    let live_rate = FunctionTraceInfo::calculate_live_rate(executed_lines, total_lines);

    FunctionTraceInfo {
        name: func.display_name(),
        start_line: func.start_line,
        end_line: func.end_line,
        total_lines,
        executed_lines,
        live_rate,
        dead_lines,
    }
}

/// Combined analysis result
#[derive(Debug)]
pub struct CombinedAnalysis {
    /// Static analysis info
    pub static_info: FunctionInfo,
    /// Dynamic trace info (if available)
    pub trace_info: Option<FunctionTraceInfo>,
    /// File name
    pub file_name: String,
}

impl CombinedAnalysis {
    pub fn new(static_info: FunctionInfo, file_name: String) -> Self {
        Self {
            static_info,
            trace_info: None,
            file_name,
        }
    }

    pub fn with_trace(mut self, trace: &TraceData) -> Self {
        let trace_info = analyze_function_trace(&self.static_info, trace, &self.file_name);
        self.trace_info = Some(trace_info);
        self
    }

    /// Get live rate if available
    pub fn live_rate(&self) -> Option<f64> {
        self.trace_info.as_ref().map(|t| t.live_rate)
    }

    /// Get dead lines if available
    pub fn dead_lines(&self) -> Option<&[usize]> {
        self.trace_info.as_ref().map(|t| t.dead_lines.as_slice())
    }
}

/// Generate a dead code report
pub fn generate_dead_code_report(analyses: &[CombinedAnalysis]) -> String {
    let mut report = String::new();
    report.push_str("\nDead Code Report:\n");
    report.push_str("=================\n\n");

    let mut has_dead_code = false;

    for analysis in analyses {
        if let Some(ref trace_info) = analysis.trace_info {
            if !trace_info.dead_lines.is_empty() && trace_info.live_rate < 100.0 {
                has_dead_code = true;
                report.push_str(&format!(
                    "  {} ({}:{}-{})\n",
                    trace_info.name, analysis.file_name, trace_info.start_line, trace_info.end_line
                ));
                report.push_str(&format!(
                    "    LiveRate: {:.1}% ({}/{} lines executed)\n",
                    trace_info.live_rate, trace_info.executed_lines, trace_info.total_lines
                ));

                // Group consecutive dead lines
                let ranges = group_consecutive_lines(&trace_info.dead_lines);
                for (start, end) in ranges {
                    if start == end {
                        report.push_str(&format!("    - Line {}: Never executed\n", start));
                    } else {
                        report
                            .push_str(&format!("    - Lines {}-{}: Never executed\n", start, end));
                    }
                }
                report.push('\n');
            }
        }
    }

    if !has_dead_code {
        report.push_str("  No dead code detected! All analyzed code was executed.\n");
    }

    report
}

/// Group consecutive line numbers into ranges
fn group_consecutive_lines(lines: &[usize]) -> Vec<(usize, usize)> {
    if lines.is_empty() {
        return vec![];
    }

    let mut sorted = lines.to_vec();
    sorted.sort_unstable();

    let mut ranges = Vec::new();
    let mut start = sorted[0];
    let mut end = sorted[0];

    for &line in &sorted[1..] {
        if line == end + 1 {
            end = line;
        } else {
            ranges.push((start, end));
            start = line;
            end = line;
        }
    }
    ranges.push((start, end));

    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_group_consecutive_lines() {
        let lines = vec![1, 2, 3, 5, 6, 10];
        let ranges = group_consecutive_lines(&lines);
        assert_eq!(ranges, vec![(1, 3), (5, 6), (10, 10)]);
    }

    #[test]
    fn test_group_empty() {
        let lines: Vec<usize> = vec![];
        let ranges = group_consecutive_lines(&lines);
        assert!(ranges.is_empty());
    }

    #[test]
    fn test_group_single() {
        let lines = vec![5];
        let ranges = group_consecutive_lines(&lines);
        assert_eq!(ranges, vec![(5, 5)]);
    }
}
