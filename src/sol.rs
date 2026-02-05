use anyhow::{Context, Result};
use std::process::Command;

pub struct SolClient {
    sol_path: String,
}

impl SolClient {
    pub fn new(sol_path: Option<String>) -> Self {
        Self {
            sol_path: sol_path.unwrap_or_else(|| "sol".to_string()),
        }
    }

    pub fn fetch(&self, url: &str) -> Result<String> {
        let output = Command::new(&self.sol_path)
            .args([
                "fetch",
                url,
                "--wait-for",
                "5000", // Wait 5 seconds for JS rendering
            ])
            .output()
            .with_context(|| {
                format!(
                    "Failed to execute sol command at '{}'. Is sol installed?",
                    self.sol_path
                )
            })?;

        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            anyhow::bail!("sol command failed: {}", stderr);
        }

        let stdout = String::from_utf8(output.stdout).context("sol output is not valid UTF-8")?;

        Ok(stdout)
    }
}
