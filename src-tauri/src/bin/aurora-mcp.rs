//! Aurora's MCP server as its own program, so that a connected AI session does
//! not look like an Aurora window that failed to close.

// Without this, clients that have no console would open one for the server.
#![cfg_attr(
    all(not(debug_assertions), target_os = "windows"),
    windows_subsystem = "windows"
)]

fn main() {
    std::process::exit(aurora_lib::run_mcp_server());
}
