use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

#[test]
fn binary_prints_prompt_and_errors_without_args() {
    let bin = env!("CARGO_BIN_EXE_sora-lab");
    let root = workspace_root();

    let ok = Command::new(bin)
        .args(["prompt", "--worktree", root.to_str().unwrap(), "--stage", "core"])
        .output()
        .unwrap();
    assert!(ok.status.success(), "stderr: {}", String::from_utf8_lossy(&ok.stderr));
    assert!(!ok.stdout.is_empty());

    let err = Command::new(bin).output().unwrap();
    assert!(!err.status.success());
    let stderr = String::from_utf8_lossy(&err.stderr);
    assert!(stderr.contains("error: usage: sora-lab"));
}

#[test]
fn binary_serves_mcp_ping_over_stdio() {
    let bin = env!("CARGO_BIN_EXE_sora-lab");
    let root = workspace_root();

    let mut child = Command::new(bin)
        .args(["mcp", "--worktree", root.to_str().unwrap()])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();

    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin
            .write_all(b"{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"ping\"}\n")
            .unwrap();
    }

    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "stderr: {}", String::from_utf8_lossy(&output.stderr));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("\"id\":1"), "unexpected stdout: {stdout}");
}
