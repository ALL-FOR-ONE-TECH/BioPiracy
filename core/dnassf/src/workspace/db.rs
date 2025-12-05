use anyhow::{anyhow, Result};
use rusqlite::{Connection, params};
use std::path::Path;

/// Initialize workspace database schema
pub fn init_db(conn: &Connection) -> Result<()> {
    // Enable WAL mode for better concurrency
    conn.pragma_update(None, "journal_mode", "WAL")?;
    conn.pragma_update(None, "synchronous", "NORMAL")?;
    conn.pragma_update(None, "temp_store", "FILE")?;

    // Workspace info table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS workspace_info (
            id INTEGER PRIMARY KEY CHECK(id = 1),
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL,
            owner TEXT NOT NULL,
            workspace_name TEXT NOT NULL,
            version TEXT NOT NULL
        )",
        [],
    )?;

    // Sequences table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS sequences (
            id TEXT PRIMARY KEY,
            label TEXT NOT NULL,
            format TEXT NOT NULL,
            data BLOB NOT NULL,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
        [],
    )?;

    // Create index for performance
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_sequences_created ON sequences(created_at)",
        [],
    )?;

    // Attachments table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS attachments (
            id TEXT PRIMARY KEY,
            filename TEXT NOT NULL,
            mime TEXT NOT NULL,
            data BLOB NOT NULL,
            created_at TEXT NOT NULL
        )",
        [],
    )?;

    // Revision history table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS revision_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            timestamp TEXT NOT NULL,
            user TEXT NOT NULL,
            action TEXT NOT NULL,
            details TEXT
        )",
        [],
    )?;

    // Create index for performance
    conn.execute(
        "CREATE INDEX IF NOT EXISTS idx_revision_timestamp ON revision_history(timestamp)",
        [],
    )?;

    // Config table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS config (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;

    Ok(())
}

/// Initialize workspace_info table with metadata
pub fn init_workspace_info(
    conn: &Connection,
    owner: &str,
    workspace_name: &str,
    version: &str,
) -> Result<()> {
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Iso8601::DEFAULT)
        .unwrap_or_else(|_| String::from("unknown"));

    conn.execute(
        "INSERT INTO workspace_info (id, created_at, updated_at, owner, workspace_name, version)
         VALUES (1, ?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(id) DO UPDATE SET
            updated_at = ?2,
            owner = ?3,
            workspace_name = ?4,
            version = ?5",
        params![now, now, owner, workspace_name, version],
    )?;

    Ok(())
}

/// Sequence info for listing
#[derive(Debug, Clone)]
pub struct SequenceInfo {
    pub id: String,
    pub label: String,
    pub format: String,
    pub size_bytes: usize,
    pub created_at: String,
    pub updated_at: String,
}

/// Add a sequence to the database
pub fn add_sequence(
    conn: &Connection,
    label: &str,
    format: &str,
    data: &[u8],
) -> Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Iso8601::DEFAULT)
        .unwrap_or_else(|_| String::from("unknown"));

    conn.execute(
        "INSERT INTO sequences (id, label, format, data, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![id, label, format, data, now, now],
    )?;

    // Add revision entry
    add_revision(conn, &whoami::username(), "add_seq", &format!("Added sequence: {}", label))?;

    Ok(id)
}

/// List all sequences in the database
pub fn list_sequences(conn: &Connection) -> Result<Vec<SequenceInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, label, format, length(data), created_at, updated_at FROM sequences ORDER BY created_at DESC"
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(SequenceInfo {
            id: row.get(0)?,
            label: row.get(1)?,
            format: row.get(2)?,
            size_bytes: row.get(3)?,
            created_at: row.get(4)?,
            updated_at: row.get(5)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| anyhow!("ERR_DB_QUERY: {}", e))
}

/// Get a specific sequence by ID
pub fn get_sequence(conn: &Connection, id: &str) -> Result<(String, String, Vec<u8>)> {
    let mut stmt = conn.prepare("SELECT label, format, data FROM sequences WHERE id = ?1")?;
    let mut rows = stmt.query([id])?;

    if let Some(row) = rows.next()? {
        Ok((row.get(0)?, row.get(1)?, row.get(2)?))
    } else {
        Err(anyhow!("ERR_SEQUENCE_NOT_FOUND: {}", id))
    }
}

/// Attachment info for listing
#[derive(Debug, Clone)]
pub struct AttachmentInfo {
    pub id: String,
    pub filename: String,
    pub mime: String,
    pub size_bytes: usize,
    pub created_at: String,
}

/// Add an attachment to the database
pub fn add_attachment(
    conn: &Connection,
    filename: &str,
    mime: &str,
    data: &[u8],
) -> Result<String> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Iso8601::DEFAULT)
        .unwrap_or_else(|_| String::from("unknown"));

    conn.execute(
        "INSERT INTO attachments (id, filename, mime, data, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![id, filename, mime, data, now],
    )?;

    // Add revision entry
    add_revision(conn, &whoami::username(), "add_attachment", &format!("Added attachment: {}", filename))?;

    Ok(id)
}

/// List all attachments in the database
pub fn list_attachments(conn: &Connection) -> Result<Vec<AttachmentInfo>> {
    let mut stmt = conn.prepare(
        "SELECT id, filename, mime, length(data), created_at FROM attachments ORDER BY created_at DESC"
    )?;

    let rows = stmt.query_map([], |row| {
        Ok(AttachmentInfo {
            id: row.get(0)?,
            filename: row.get(1)?,
            mime: row.get(2)?,
            size_bytes: row.get(3)?,
            created_at: row.get(4)?,
        })
    })?;

    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|e| anyhow!("ERR_DB_QUERY: {}", e))
}

/// Add a revision entry to the history
pub fn add_revision(
    conn: &Connection,
    user: &str,
    action: &str,
    details: &str,
) -> Result<()> {
    let now = time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Iso8601::DEFAULT)
        .unwrap_or_else(|_| String::from("unknown"));

    conn.execute(
        "INSERT INTO revision_history (timestamp, user, action, details)
         VALUES (?1, ?2, ?3, ?4)",
        params![now, user, action, details],
    )?;

    Ok(())
}

/// Serialize database to bytes (for encryption)
pub fn serialize_db_to_bytes(db_path: &Path) -> Result<Vec<u8>> {
    std::fs::read(db_path)
        .map_err(|e| anyhow!("ERR_DB_READ: {}", e))
}

/// Deserialize database from bytes (after decryption)
pub fn deserialize_db_from_bytes(data: &[u8], output_path: &Path) -> Result<()> {
    std::fs::write(output_path, data)
        .map_err(|e| anyhow!("ERR_DB_WRITE: {}", e))?;

    // Set restrictive permissions on Unix
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let permissions = std::fs::Permissions::from_mode(0o600);
        std::fs::set_permissions(output_path, permissions)
            .map_err(|e| anyhow!("ERR_SET_PERMISSIONS: {}", e))?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_init_db() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        
        // Verify tables exist
        let tables: Vec<String> = conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")
            .unwrap()
            .query_map([], |row| row.get(0))
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        assert!(tables.contains(&"workspace_info".to_string()));
        assert!(tables.contains(&"sequences".to_string()));
        assert!(tables.contains(&"attachments".to_string()));
        assert!(tables.contains(&"revision_history".to_string()));
        assert!(tables.contains(&"config".to_string()));
    }

    #[test]
    fn test_add_and_list_sequences() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let seq_id = add_sequence(&conn, "test_seq", "fasta", b"ACGTACGT").unwrap();
        let sequences = list_sequences(&conn).unwrap();

        assert_eq!(sequences.len(), 1);
        assert_eq!(sequences[0].id, seq_id);
        assert_eq!(sequences[0].label, "test_seq");
        assert_eq!(sequences[0].format, "fasta");
        assert_eq!(sequences[0].size_bytes, 8);
    }

    #[test]
    fn test_add_and_list_attachments() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let att_id = add_attachment(&conn, "test.pdf", "application/pdf", b"PDF content").unwrap();
        let attachments = list_attachments(&conn).unwrap();

        assert_eq!(attachments.len(), 1);
        assert_eq!(attachments[0].id, att_id);
        assert_eq!(attachments[0].filename, "test.pdf");
        assert_eq!(attachments[0].mime, "application/pdf");
        assert_eq!(attachments[0].size_bytes, 11);
    }
}
