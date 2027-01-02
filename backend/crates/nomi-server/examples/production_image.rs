//! Builds the starter of one stack exactly as a publish does, with a container in place of the
//! remote sandbox, and pushes its image to a registry. Prints the image's reference.
//! `scripts/check-production-images.sh` runs it for every stack and starts what it made.
//!
//! `cargo run -p nomi-server --example production_image -- <stack> <registry host> <container>`

use std::collections::BTreeMap;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use nomi_agent_coding::scaffolds::{default_scaffold, render_file_content};
use nomi_sandbox::{CreateSpec, ExecOutput, PreviewUrl, ProcessHandle, ProcessStatus, ResumeSpec, SandboxError, SandboxId, SandboxInfo, SandboxProvider, SandboxState, Size};
use nomi_server::build_runner::{AppBuildRunner, BoatBuildRunner, BuildRequest, RoutingBuildRunner};
use nomi_settings::config::BuildRunnerKind;
use nomi_server::oci_build::{publish_image, ImageRequest, RegistryTarget};
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

/// A running container, used as the build's sandbox.
struct Container(String);

impl Container {
    async fn run(&self, command: &str, input: Option<Vec<u8>>) -> Result<ExecOutput, SandboxError> {
        let failed = |e: std::io::Error| SandboxError::Other(e.to_string());
        let mut child = tokio::process::Command::new("docker")
            .args(["exec", "-i", &self.0, "sh", "-c", command])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(failed)?;
        let mut stdin = child.stdin.take().expect("piped");
        stdin.write_all(&input.unwrap_or_default()).await.map_err(failed)?;
        drop(stdin);
        let done = child.wait_with_output().await.map_err(failed)?;
        Ok(ExecOutput { stdout: String::from_utf8_lossy(&done.stdout).into(), stderr: String::from_utf8_lossy(&done.stderr).into(), exit_code: done.status.code() })
    }
}

fn unused<T>() -> Result<T, SandboxError> {
    Err(SandboxError::Other("a build doesn't use this".into()))
}

#[async_trait]
impl SandboxProvider for Container {
    async fn create(&self, _: CreateSpec) -> Result<SandboxInfo, SandboxError> {
        self.get(&SandboxId(self.0.clone())).await
    }
    async fn get(&self, id: &SandboxId) -> Result<SandboxInfo, SandboxError> {
        Ok(SandboxInfo { id: id.clone(), state: SandboxState::Running, labels: BTreeMap::new() })
    }
    async fn resume(&self, id: &SandboxId, _: ResumeSpec) -> Result<SandboxInfo, SandboxError> {
        self.get(id).await
    }
    async fn stop(&self, _: &SandboxId, _: bool) -> Result<(), SandboxError> {
        Ok(())
    }
    async fn delete(&self, _: &SandboxId) -> Result<(), SandboxError> {
        Ok(())
    }
    async fn list(&self) -> Result<Vec<SandboxInfo>, SandboxError> {
        Ok(Vec::new())
    }
    async fn exec(&self, _: &SandboxId, command: &str, timeout: Duration) -> Result<ExecOutput, SandboxError> {
        tokio::time::timeout(timeout, self.run(command, None)).await.map_err(|_| SandboxError::Other("the command took too long".into()))?
    }
    async fn upload_archive(&self, _: &SandboxId, dest: &str, tar_gz: Vec<u8>) -> Result<(), SandboxError> {
        self.run(&format!("mkdir -p {dest} && tar -xzf - -C {dest}"), Some(tar_gz)).await.map(drop)
    }
    async fn exec_detached(&self, _: &SandboxId, _: &str) -> Result<ProcessHandle, SandboxError> {
        unused()
    }
    async fn process_status(&self, _: &SandboxId, _: &ProcessHandle, _: u64, _: u64) -> Result<ProcessStatus, SandboxError> {
        unused()
    }
    async fn kill_process(&self, _: &SandboxId, _: &ProcessHandle) -> Result<(), SandboxError> {
        unused()
    }
    async fn write_file(&self, _: &SandboxId, _: &str, _: &[u8]) -> Result<(), SandboxError> {
        unused()
    }
    async fn delete_file(&self, _: &SandboxId, _: &str) -> Result<(), SandboxError> {
        unused()
    }
    async fn expose_port(&self, _: &SandboxId, _: u16) -> Result<PreviewUrl, SandboxError> {
        unused()
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [stack, registry, container] = args.as_slice() else { panic!("usage: production_image <stack> <registry host> <container>") };
    let files: Vec<(String, Vec<u8>)> = match default_scaffold(stack) {
        Some(starter) => starter.files.into_iter().map(|f| (f.path.clone(), render_file_content(&f.path, &f.content, "App", None).into_bytes())).collect(),
        None => vec![("index.html".into(), b"<!doctype html><title>static</title><h1>Hello</h1>".to_vec())],
    };
    let snapshot = nomi_server::source_snapshot::build(Uuid::nil(), 1, &files).expect("a snapshot of the starter");
    let request = BuildRequest { project_id: Uuid::nil(), stack: stack.clone(), files: snapshot.files, public_env: Vec::new(), timeout: Duration::from_secs(600) };
    let runner = BoatBuildRunner::with_provider(Arc::new(Container(container.clone())), Size::Default);
    let artifact = RoutingBuildRunner::with_runners(vec![Arc::new(runner) as Arc<dyn AppBuildRunner>], vec![BuildRunnerKind::Boat]).build_node_project(&request).await.expect("the starter builds");
    let target = RegistryTarget::new(registry, &format!("starters/{stack}"), "unused-by-a-local-registry").expect("a registry");
    let image = ImageRequest { base_image: nomi_cloudrun::DEFAULT_RUNTIME_IMAGE.into(), project_id: Uuid::nil(), publish_id: Uuid::nil(), source_digest: hex::encode(Sha256::digest(&snapshot.archive)), artifact: &artifact, secrets: &[] };
    println!("{}", publish_image(&target, image).await.expect("the image is pushed").reference);
}
