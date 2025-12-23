/**
 * LynxEye Runtime Collector
 * 
 * This module collects execution trace data during runtime.
 * It tracks which lines of code are executed and how many times.
 */

const fs = require('fs');
const path = require('path');

// Storage for hit data
const hits = new Map();

// Output file path (can be overridden via environment variable)
const outputPath = process.env.LYNX_TRACE_OUTPUT || '__lynx_trace.json';

/**
 * Record a hit for a specific file and line
 * @param {string} file - Source file name
 * @param {number} line - Line number (1-based)
 */
function hit(file, line) {
  const key = `${file}:${line}`;
  hits.set(key, (hits.get(key) || 0) + 1);
}

/**
 * Get the current trace report
 * @returns {Object} Map of "file:line" -> execution count
 */
function getReport() {
  return Object.fromEntries(hits);
}

/**
 * Reset all collected data
 */
function reset() {
  hits.clear();
}

/**
 * Save the trace report to a file
 * @param {string} [filePath] - Optional custom output path
 */
function saveReport(filePath) {
  const output = filePath || outputPath;
  const report = getReport();
  fs.writeFileSync(output, JSON.stringify(report, null, 2));
  return output;
}

// Automatically save report on process exit
process.on('exit', () => {
  try {
    if (hits.size > 0) {
      saveReport();
      // Write to stderr so it doesn't interfere with stdout
      console.error(`[LynxEye] Trace saved to: ${outputPath}`);
    }
  } catch (e) {
    console.error(`[LynxEye] Failed to save trace: ${e.message}`);
  }
});

// Handle uncaught exceptions - still save the trace
process.on('uncaughtException', (err) => {
  try {
    saveReport();
  } catch (e) {
    // Ignore save errors
  }
  console.error('Uncaught Exception:', err);
  process.exit(1);
});

// Handle unhandled promise rejections
process.on('unhandledRejection', (reason, promise) => {
  try {
    saveReport();
  } catch (e) {
    // Ignore save errors
  }
  console.error('Unhandled Rejection at:', promise, 'reason:', reason);
  process.exit(1);
});

module.exports = {
  hit,
  getReport,
  reset,
  saveReport
};

