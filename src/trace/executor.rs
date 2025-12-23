//! Code Executor
//!
//! This module handles executing instrumented code and collecting trace data.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::fs;

use super::TraceData;

/// Executor for running instrumented JavaScript code
pub struct JsExecutor {
    /// Path to Node.js executable
    node_path: String,
    /// Temporary directory for instrumented files
    temp_dir: PathBuf,
}

impl JsExecutor {
    pub fn new() -> Result<Self, String> {
        // Find Node.js
        let node_path = Self::find_node()?;
        
        // Create temp directory
        let temp_dir = std::env::temp_dir().join("lynx_eye_trace");
        fs::create_dir_all(&temp_dir)
            .map_err(|e| format!("Failed to create temp directory: {}", e))?;
        
        Ok(Self {
            node_path,
            temp_dir,
        })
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
            fs::create_dir_all(parent)
                .map_err(|e| format!("Failed to create directory: {}", e))?;
        }
        
        fs::write(&file_path, code)
            .map_err(|e| format!("Failed to write instrumented code: {}", e))?;
        
        Ok(file_path)
    }

    /// Execute the instrumented code
    pub fn execute(&self, entry_file: &Path) -> Result<TraceData, String> {
        // Set up environment
        let trace_output = self.temp_dir.join("__lynx_trace.json");
        
        // Run Node.js
        let output = Command::new(&self.node_path)
            .current_dir(&self.temp_dir)
            .env("LYNX_TRACE_OUTPUT", &trace_output)
            .arg(entry_file)
            .output()
            .map_err(|e| format!("Failed to execute Node.js: {}", e))?;
        
        // Print stdout/stderr for debugging
        if !output.stdout.is_empty() {
            println!("{}", String::from_utf8_lossy(&output.stdout));
        }
        if !output.stderr.is_empty() {
            eprintln!("{}", String::from_utf8_lossy(&output.stderr));
        }
        
        // Check if trace file was created
        if !trace_output.exists() {
            return Err("Trace file was not created. The code may have crashed before exit.".to_string());
        }
        
        // Load trace data
        TraceData::from_json_file(&trace_output)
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
        fs::remove_dir_all(&self.temp_dir)
            .map_err(|e| format!("Failed to cleanup: {}", e))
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

