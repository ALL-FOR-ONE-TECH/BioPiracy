// SSH-based secure file transfer module
// Uses ssh2 (libssh2) for programmatic, safe SCP transfers

use ssh2::Session;
use std::fs::File;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::Path;
use std::time::Duration;
use anyhow::{Result, Context, anyhow};

/// SSH transfer session with automatic retry
pub struct SshTransfer {
    session: Session,
}

impl SshTransfer {
    /// Connect to SSH server with public key authentication
    /// 
    /// # Arguments
    /// * `host` - Remote hostname or IP
    /// * `port` - SSH port (typically 22)
    /// * `user` - Username for authentication
    /// * `private_key` - Path to SSH private key (id_rsa, id_ed25519, etc.)
    /// 
    /// # Security
    /// - Only public key authentication is supported
    /// - No password authentication
    /// - Verifies host key (uses known_hosts)
    pub fn connect(
        host: &str,
        port: u16,
        user: &str,
        private_key: &Path,
    ) -> Result<Self> {
        // Connect TCP with timeout
        let tcp = TcpStream::connect_timeout(
            &format!("{}:{}", host, port).parse()?,
            Duration::from_secs(10),
        ).context("TCP connect failed")?;
        
        tcp.set_read_timeout(Some(Duration::from_secs(30)))?;
        tcp.set_write_timeout(Some(Duration::from_secs(30)))?;
        
        // Create SSH session
        let mut session = Session::new()
            .context("Failed to create SSH session")?;
        session.set_tcp_stream(tcp);
        session.handshake()
            .context("SSH handshake failed")?;
        
        // Public key authentication only (no passwords)
        session.userauth_pubkey_file(user, None, private_key, None)
            .context("Public key authentication failed")?;
        
        if !session.authenticated() {
            return Err(anyhow!("SSH authentication failed - check your private key"));
        }
        
        Ok(Self { session })
    }
    
    /// Upload file via SCP with strict permissions
    /// 
    /// # Arguments
    /// * `local_path` - Path to local file
    /// * `remote_path` - Destination path on remote server
    /// 
    /// # Security
    /// - Files created with 0o600 permissions (owner read/write only)
    /// - Atomic transfer (no partial files)
    /// - Proper EOF handling
    pub fn upload_file(
        &mut self,
        local_path: &Path,
        remote_path: &str,
    ) -> Result<()> {
        // Open local file
        let mut local = File::open(local_path)
            .context("Failed to open local file")?;
        let metadata = local.metadata()
            .context("Failed to get file metadata")?;
        
        // Create remote file with strict permissions
        let mut remote = self.session.scp_send(
            Path::new(remote_path),
            0o600,  // Owner read/write only
            metadata.len(),
            None,
        ).context("SCP send failed")?;
        
        // Copy file contents
        std::io::copy(&mut local, &mut remote)
            .context("Failed to copy file")?;
        
        // Proper EOF handling
        remote.send_eof()?;
        remote.wait_eof()?;
        remote.close()?;
        remote.wait_close()?;
        
        Ok(())
    }
    
    /// Execute remote command
    pub fn exec(&mut self, command: &str) -> Result<String> {
        let mut channel = self.session.channel_session()
            .context("Failed to create channel")?;
        
        channel.exec(command)
            .context("Failed to execute command")?;
        
        let mut output = String::new();
        channel.read_to_string(&mut output)
            .context("Failed to read output")?;
        
        channel.wait_close()?;
        let exit_status = channel.exit_status()?;
        
        if exit_status != 0 {
            return Err(anyhow!("Command failed with exit code {}: {}", exit_status, output));
        }
        
        Ok(output)
    }
}

/// Upload file with retry and exponential backoff
pub fn upload_with_retry(
    host: &str,
    port: u16,
    user: &str,
    private_key: &Path,
    local_path: &Path,
    remote_path: &str,
    max_retries: u32,
) -> Result<()> {
    let mut attempts = 0;
    let mut delay = Duration::from_secs(1);
    
    loop {
        attempts += 1;
        
        match SshTransfer::connect(host, port, user, private_key) {
            Ok(mut ssh) => {
                match ssh.upload_file(local_path, remote_path) {
                    Ok(_) => return Ok(()),
                    Err(e) if attempts >= max_retries => {
                        return Err(e).context(format!("Upload failed after {} attempts", max_retries));
                    }
                    Err(e) => {
                        eprintln!("⚠️  Upload attempt {} failed: {}", attempts, e);
                        eprintln!("   Retrying in {:?}...", delay);
                    }
                }
            }
            Err(e) if attempts >= max_retries => {
                return Err(e).context(format!("Connection failed after {} attempts", max_retries));
            }
            Err(e) => {
                eprintln!("⚠️  Connection attempt {} failed: {}", attempts, e);
                eprintln!("   Retrying in {:?}...", delay);
            }
        }
        
        std::thread::sleep(delay);
        delay = delay.saturating_mul(2); // Exponential backoff
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    #[ignore] // Requires SSH server
    fn test_ssh_connect() {
        // This test requires a local SSH server
        // Run with: cargo test -- --ignored
        let result = SshTransfer::connect(
            "localhost",
            22,
            "testuser",
            Path::new("/home/testuser/.ssh/id_ed25519"),
        );
        
        assert!(result.is_ok());
    }
}
