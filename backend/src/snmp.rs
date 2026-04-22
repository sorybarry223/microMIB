//! Blocking subprocess calls to `snmptranslate` and `snmpwalk`.

use std::process::Command;
use std::time::Instant;

use crate::tree::MibNode;
use crate::tree;

/// Result of running `snmpwalk`.
#[derive(Debug, serde::Serialize)]
pub struct CommandResult {
    pub stdout: String,
    pub stderr: String,
    pub success: bool,
    pub duration_ms: u64,
    pub line_count: usize,
}

/// Run `snmptranslate -Tp` and parse the tree, or return stderr.
pub fn load_mib_tree(mib_dir: &str, mib_name: &str) -> std::io::Result<std::result::Result<Vec<MibNode>, String>> {
    let out = Command::new("snmptranslate")
        .arg("-Tp")
        .arg(format!("-M+{}", mib_dir.trim()))
        .arg(format!("-m+{}", mib_name.trim()))
        .output()?;

    if out.status.success() {
        let stdout = String::from_utf8_lossy(&out.stdout).to_string();
        let tree = tree::parse_tree(&stdout);
        Ok(Ok(tree))
    } else {
        let stderr = String::from_utf8_lossy(&out.stderr).to_string();
        Ok(Err(stderr))
    }
}

/// Run `snmpwalk` (v2c) — same as LightMIB.
pub fn snmp_walk(
    ip: &str,
    community: &str,
    mib_dir: &str,
    mib_name: &str,
    oid: &str,
) -> std::io::Result<CommandResult> {
    let start = Instant::now();
    let out = Command::new("snmpwalk")
        .arg("-v2c")
        .arg("-c")
        .arg(community.trim())
        .arg(format!("-M+{}", mib_dir.trim()))
        .arg(format!("-m+{}", mib_name.trim()))
        .arg(ip.trim())
        .arg(oid.trim())
        .output()?;

    let duration_ms = start.elapsed().as_millis() as u64;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    let success = out.status.success();
    let line_count = stdout.lines().count();

    Ok(CommandResult {
        stdout,
        stderr,
        success,
        duration_ms,
        line_count,
    })
}
