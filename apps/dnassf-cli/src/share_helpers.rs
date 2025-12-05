// Helper functions for SSH file sharing

use std::path::{Path, PathBuf};
use anyhow::{Result, Context, anyhow};
use rusqlite::Connection;

/// Find file in databank by name or path
pub fn find_file_in_databank(conn: &Connection, file: &str) -> Result<PathBuf> {
    // Check if it's a direct path
    let path = PathBuf::from(file);
    if path.exists() {
        return Ok(path);
    }
    
    // Search in databank
    let mut stmt = conn.prepare(
        "SELECT path FROM files WHERE file_id LIKE ?1 OR path LIKE ?1 ORDER BY created_at DESC LIMIT 1"
    )?;
    
    let search_pattern = format!("%{}%", file);
    let result: Result<String, _> = stmt.query_row([&search_pattern], |row| row.get(0));
    
    match result {
        Ok(db_path) => Ok(PathBuf::from(db_path)),
        Err(_) => Err(anyhow!("File not found in databank: {}", file)),
    }
}

/// Parse SSH recipient (user@host)
pub fn parse_ssh_recipient(recipient: &str) -> Result<(String, String)> {
    let parts: Vec<&str> = recipient.split('@').collect();
    if parts.len() != 2 {
        return Err(anyhow!("Invalid recipient format. Use: user@host"));
    }
    Ok((parts[0].to_string(), parts[1].to_string()))
}

/// Expand tilde in path
pub fn expand_tilde(path: &Path) -> PathBuf {
    if let Some(path_str) = path.to_str() {
        if path_str.starts_with("~/") {
            if let Some(home) = dirs::home_dir() {
                return home.join(&path_str[2..]);
            }
        }
    }
    path.to_path_buf()
}
