use std::time::Duration;

use nomi_sandbox::{SandboxError, SandboxId, SandboxProvider};

const FOLDER: &str = "/home/user/.nomi/canvas";
const FOLDER_TIMEOUT: Duration = Duration::from_secs(15);
const FILES: [(&str, &str); 2] = [("inside.js", include_str!("assets/canvas/inside.js")), ("preload.cjs", include_str!("assets/canvas/preload.cjs"))];

pub(crate) const NODE_OPTIONS: &str = "--require=/home/user/.nomi/canvas/preload.cjs";

async fn put_files(provider: &dyn SandboxProvider, sandbox: &SandboxId) -> Result<(), SandboxError> {
    let made = provider.exec(sandbox, &format!("mkdir -p {FOLDER}"), FOLDER_TIMEOUT).await?;
    if made.exit_code != Some(0) {
        return Err(SandboxError::Other(format!("couldn't make {FOLDER}")));
    }
    for (name, content) in FILES {
        provider.write_file(sandbox, &format!("{FOLDER}/{name}"), content.as_bytes()).await?;
    }
    Ok(())
}

pub(crate) async fn place(provider: &dyn SandboxProvider, sandbox: &SandboxId) -> bool {
    match put_files(provider, sandbox).await {
        Ok(()) => true,
        Err(e) => {
            tracing::warn!(error = %e, "the app is shown without clicking in it");
            false
        }
    }
}
