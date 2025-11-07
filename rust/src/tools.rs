/**
 * Tool implementations.
 *
 * SRP (Single Responsibility Principle):
 * - Each tool struct has one job and one reason to change
 * - PingTool only handles ping functionality
 *
 * OCP (Open/Closed Principle):
 * - Easy to add new tools by creating new structs
 * - No need to modify existing tool code
 */

use crate::protocols::Tool;
use async_trait::async_trait;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio::process::Command;

/**
 * SRP: Handles ONLY ping functionality
 */
pub struct PingTool;

#[async_trait]
impl Tool for PingTool {
    fn name(&self) -> &str {
        "ping"
    }

    fn description(&self) -> &str {
        "Ping a host on the internet to check connectivity"
    }

    fn parameters(&self) -> Value {
        json!({
            "type": "object",
            "properties": {
                "host": {
                    "type": "string",
                    "description": "Hostname or IP address to ping"
                }
            },
            "required": ["host"]
        })
    }

    async fn execute(&self, args: HashMap<String, Value>) -> anyhow::Result<String> {
        let host = args
            .get("host")
            .and_then(|v| v.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing 'host' argument"))?;

        // Determine ping command based on OS
        let output = if cfg!(target_os = "windows") {
            Command::new("ping")
                .args(["-n", "5", host])
                .output()
                .await?
        } else {
            Command::new("ping")
                .args(["-c", "5", host])
                .output()
                .await?
        };

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            Ok(format!(
                "error: {}",
                String::from_utf8_lossy(&output.stderr)
            ))
        }
    }
}
