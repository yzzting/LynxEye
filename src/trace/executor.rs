//! Code Executor
//!
//! This module handles executing instrumented code and collecting trace data.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::TraceData;

/// Executor for running instrumented JavaScript/TypeScript code
pub struct JsExecutor {
    /// Path to Node.js executable
    node_path: String,
    /// Path to TypeScript executor (tsx, ts-node, or npx ts-node)
    ts_executor: Option<TsExecutor>,
    /// Temporary directory for instrumented files
    temp_dir: PathBuf,
}

/// TypeScript executor configuration
#[derive(Debug, Clone)]
pub struct TsExecutor {
    /// Command to run (e.g., "tsx", "ts-node")
    pub command: String,
    /// Additional args (e.g., for "npx ts-node")
    pub args: Vec<String>,
}

impl JsExecutor {
    pub fn new() -> Result<Self, String> {
        // Find Node.js
        let node_path = Self::find_node()?;

        // Try to find TypeScript executor (optional)
        let ts_executor = Self::find_ts_executor();

        // Create temp directory
        let temp_dir = std::env::temp_dir().join("lynx_eye_trace");
        fs::create_dir_all(&temp_dir)
            .map_err(|e| format!("Failed to create temp directory: {}", e))?;

        Ok(Self {
            node_path,
            ts_executor,
            temp_dir,
        })
    }

    /// Check if TypeScript execution is available
    pub fn has_ts_support(&self) -> bool {
        self.ts_executor.is_some()
    }

    /// Get TypeScript executor info for display
    pub fn ts_executor_name(&self) -> Option<&str> {
        self.ts_executor.as_ref().map(|e| e.command.as_str())
    }

    /// Find Node.js executable
    fn find_node() -> Result<String, String> {
        // Try common paths
        let candidates = ["node", "/usr/local/bin/node", "/usr/bin/node"];

        for candidate in candidates {
            if let Ok(output) = Command::new(candidate).arg("--version").output() {
                if output.status.success() {
                    return Ok(candidate.to_string());
                }
            }
        }

        // Try using `which` command
        if let Ok(output) = Command::new("which").arg("node").output() {
            if output.status.success() {
                let path = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !path.is_empty() {
                    return Ok(path);
                }
            }
        }

        Err("Node.js not found. Please install Node.js (v14+) to use dynamic analysis.".to_string())
    }

    /// Find TypeScript executor (tsx, ts-node, or npx ts-node)
    fn find_ts_executor() -> Option<TsExecutor> {
        // Priority 1: tsx (fastest)
        if Self::command_exists("tsx") {
            return Some(TsExecutor {
                command: "tsx".to_string(),
                args: vec![],
            });
        }

        // Priority 2: ts-node
        if Self::command_exists("ts-node") {
            return Some(TsExecutor {
                command: "ts-node".to_string(),
                args: vec![],
            });
        }

        // Priority 3: npx ts-node (slower but commonly available)
        if Self::command_exists("npx") {
            // Verify ts-node is available via npx
            if let Ok(output) = Command::new("npx").args(["ts-node", "--version"]).output() {
                if output.status.success() {
                    return Some(TsExecutor {
                        command: "npx".to_string(),
                        args: vec!["ts-node".to_string()],
                    });
                }
            }
        }

        None
    }

    /// Check if a command exists
    fn command_exists(cmd: &str) -> bool {
        Command::new(cmd)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    }

    /// Get the temp directory path
    pub fn temp_dir(&self) -> &Path {
        &self.temp_dir
    }

    /// Write the runtime collector to temp directory
    pub fn setup_runtime(&self) -> Result<PathBuf, String> {
        let runtime_content = include_str!("runtime/js_runtime.js");
        let runtime_path = self.temp_dir.join("__lynx_runtime.js");

        fs::write(&runtime_path, runtime_content)
            .map_err(|e| format!("Failed to write runtime: {}", e))?;

        Ok(runtime_path)
    }

    /// Write instrumented code to temp directory
    pub fn write_instrumented(&self, code: &str, original_name: &str) -> Result<PathBuf, String> {
        let file_path = self.temp_dir.join(original_name);

        // Create parent directories if needed
        if let Some(parent) = file_path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
        }

        fs::write(&file_path, code)
            .map_err(|e| format!("Failed to write instrumented code: {}", e))?;

        Ok(file_path)
    }

    /// Execute the instrumented code (JavaScript)
    pub fn execute(&self, entry_file: &Path) -> Result<TraceData, String> {
        self.execute_with_node(entry_file)
    }

    /// Execute JavaScript with Node.js
    fn execute_with_node(&self, entry_file: &Path) -> Result<TraceData, String> {
        let trace_output = self.temp_dir.join("__lynx_trace.json");

        let output = Command::new(&self.node_path)
            .current_dir(&self.temp_dir)
            .env("LYNX_TRACE_OUTPUT", &trace_output)
            .arg(entry_file)
            .output()
            .map_err(|e| format!("Failed to execute Node.js: {}", e))?;

        self.handle_output(&output, &trace_output)
    }

    /// Execute TypeScript with tsx/ts-node
    pub fn execute_typescript(&self, entry_file: &Path) -> Result<TraceData, String> {
        let ts_exec = self.ts_executor.as_ref().ok_or_else(|| {
            "TypeScript executor not found. Please install tsx (recommended) or ts-node:\n  \
             npm install -g tsx\n  \
             # or\n  \
             npm install -g ts-node typescript"
                .to_string()
        })?;

        let trace_output = self.temp_dir.join("__lynx_trace.json");

        let mut cmd = Command::new(&ts_exec.command);
        cmd.current_dir(&self.temp_dir)
            .env("LYNX_TRACE_OUTPUT", &trace_output);

        // Add any additional args (e.g., for npx ts-node)
        for arg in &ts_exec.args {
            cmd.arg(arg);
        }

        cmd.arg(entry_file);

        let output = cmd
            .output()
            .map_err(|e| format!("Failed to execute TypeScript: {}", e))?;

        self.handle_output(&output, &trace_output)
    }

    /// Handle command output and load trace data
    fn handle_output(
        &self,
        output: &std::process::Output,
        trace_output: &Path,
    ) -> Result<TraceData, String> {
        // Print stdout/stderr for debugging
        if !output.stdout.is_empty() {
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }

        // Check if trace file was created
        if !trace_output.exists() {
            return Err(
                "Trace file was not created. The code may have crashed before exit.".to_string(),
            );
        }

        // Load trace data
        TraceData::from_json_file(trace_output)
    }

    /// Execute a test command (e.g., "npm test")
    pub fn execute_test_command(&self, command: &str) -> Result<TraceData, String> {
        let trace_output = self.temp_dir.join("__lynx_trace.json");

        // Parse command
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Err("Empty test command".to_string());
        }

        let (cmd, args) = (parts[0], &parts[1..]);

        // Run the test command
        let output = Command::new(cmd)
            .args(args)
            .current_dir(&self.temp_dir)
            .env("LYNX_TRACE_OUTPUT", &trace_output)
            .env("NODE_PATH", &self.temp_dir)
            .output()
            .map_err(|e| format!("Failed to execute test command: {}", e))?;

        if !output.stdout.is_empty() {
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }

        if !trace_output.exists() {
            return Err("Trace file was not created.".to_string());
        }

        TraceData::from_json_file(&trace_output)
    }

    /// Clean up temp directory
    pub fn cleanup(&self) -> Result<(), String> {
        fs::remove_dir_all(&self.temp_dir).map_err(|e| format!("Failed to cleanup: {}", e))
    }
}

impl Default for JsExecutor {
    fn default() -> Self {
        Self::new().expect("Failed to create executor")
    }
}

impl Drop for JsExecutor {
    fn drop(&mut self) {
        // Optionally clean up on drop
        // let _ = self.cleanup();
    }
}
