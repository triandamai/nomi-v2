//! Minimal native Chrome DevTools Protocol (CDP) client over `tokio-tungstenite`.
//!
//! Launches headless Chromium as a short-lived subprocess with an empty environment (`env_clear`),
//! outbound network blocked (`--proxy-server=127.0.0.1:9 --proxy-bypass-list=<-loopback>`), and
//! `kill_on_drop(true)` so idle RAM is 0 MB and no secrets or processes leak.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::{Child, Command};
use tokio_tungstenite::{connect_async, MaybeTlsStream, WebSocketStream};
use tokio_tungstenite::tungstenite::Message;

use crate::RenderError;

const START_TIMEOUT: Duration = Duration::from_secs(45);
const CMD_TIMEOUT: Duration = Duration::from_secs(30);

/// Resolves the Chromium / Chrome executable path from `override_path`, `CHROMIUM_PATH`, or `PATH`.
pub fn find_chromium(override_path: Option<&Path>) -> Option<PathBuf> {
    if let Some(p) = override_path {
        if p.is_file() {
            return Some(p.to_path_buf());
        }
    }
    if let Ok(env_path) = std::env::var("CHROMIUM_PATH") {
        let p = PathBuf::from(env_path.trim());
        if p.is_file() {
            return Some(p);
        }
    }
    for candidate in [
        "/usr/bin/chromium",
        "/usr/bin/chromium-browser",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ] {
        let p = PathBuf::from(candidate);
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

/// Network egress policy for a headless Chromium instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CdpNetworkPolicy {
    /// Blocks all non-loopback network requests via `--proxy-server=127.0.0.1:9 --proxy-bypass-list=<-loopback>`.
    Offline,
    /// Omits the offline proxy and gates every request through CDP `Fetch.requestPaused` and a [`UrlGuard`].
    PublicOnly,
}

/// Async per-request validator invoked for every `Fetch.requestPaused` event when using [`CdpNetworkPolicy::PublicOnly`].
pub type UrlGuard = Arc<dyn Fn(&str) -> Pin<Box<dyn Future<Output = Result<(), String>> + Send>> + Send + Sync>;

/// A live headless Chromium instance + CDP WebSocket session attached to a single page target.
pub struct CdpPage {
    child: Child,
    ws: WebSocketStream<MaybeTlsStream<TcpStream>>,
    session_id: String,
    next_id: u64,
    url_guard: Option<UrlGuard>,
}

impl CdpPage {
    /// Launches headless Chromium in `work_dir` with [`CdpNetworkPolicy::Offline`] at `(width, height)`.
    pub async fn launch(
        chromium: &Path,
        work_dir: &Path,
        width: u32,
        height: u32,
        reduced_motion: bool,
    ) -> Result<Self, RenderError> {
        Self::launch_with_policy(
            chromium,
            work_dir,
            width,
            height,
            reduced_motion,
            CdpNetworkPolicy::Offline,
            None,
        )
        .await
    }

    /// Launches headless Chromium in `work_dir` with an explicit network policy and optional [`UrlGuard`].
    pub async fn launch_with_policy(
        chromium: &Path,
        work_dir: &Path,
        width: u32,
        height: u32,
        reduced_motion: bool,
        policy: CdpNetworkPolicy,
        url_guard: Option<UrlGuard>,
    ) -> Result<Self, RenderError> {
        if policy == CdpNetworkPolicy::PublicOnly && url_guard.is_none() {
            return Err(RenderError::InvalidInput(
                "CdpNetworkPolicy::PublicOnly requires a url_guard".into(),
            ));
        }

        let profile_dir = work_dir.join(".chromium");
        let mut cmd = Command::new(chromium);
        cmd.env_clear()
            .env("HOME", work_dir)
            .env("TMPDIR", work_dir)
            .env("XDG_CONFIG_HOME", work_dir)
            .env("XDG_CACHE_HOME", work_dir)
            .arg("--headless=new")
            .arg("--remote-debugging-port=0")
            .arg(format!("--user-data-dir={}", profile_dir.display()))
            .arg("--no-first-run")
            .arg("--no-default-browser-check")
            .arg("--no-sandbox")
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--disable-extensions")
            .arg("--disable-breakpad")
            .arg("--disable-crash-reporter")
            .arg("--disable-background-timer-throttling")
            .arg("--disable-renderer-backgrounding")
            .arg("--hide-scrollbars")
            .arg("--font-render-hinting=none")
            .arg("--disable-background-networking")
            .arg("--disable-component-update")
            .arg("--disable-sync")
            .arg("--use-mock-keychain")
            .arg("--password-store=basic");

        if policy == CdpNetworkPolicy::Offline {
            cmd.arg("--proxy-server=127.0.0.1:9")
                .arg("--proxy-bypass-list=<-loopback>");
        }

        cmd.arg(format!("--window-size={width},{height}"))
            .arg("about:blank")
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .kill_on_drop(true);

        let mut child = {
            let mut attempts = 0u8;
            loop {
                match cmd.spawn() {
                    Ok(child) => break child,
                    Err(e) if e.kind() == std::io::ErrorKind::ExecutableFileBusy && attempts < 8 => {
                        attempts += 1;
                        tokio::time::sleep(Duration::from_millis(25)).await;
                    }
                    Err(e) => {
                        return Err(RenderError::Unavailable(format!(
                            "failed to start chromium ({}): {e}",
                            chromium.display()
                        )));
                    }
                }
            }
        };

        let stderr = child
            .stderr
            .take()
            .ok_or_else(|| RenderError::Internal("chromium stderr unavailable".into()))?;
        let endpoint = read_devtools_endpoint(stderr).await?;

        let (ws, _) = tokio::time::timeout(START_TIMEOUT, connect_async(&endpoint))
            .await
            .map_err(|_| RenderError::Timeout("timed out connecting to Chromium DevTools".into()))?
            .map_err(|e| RenderError::Internal(format!("CDP WebSocket connect failed: {e}")))?;

        let mut page = Self {
            child,
            ws,
            session_id: String::new(),
            next_id: 1,
            url_guard: if policy == CdpNetworkPolicy::PublicOnly { url_guard } else { None },
        };

        let created = page
            .send_browser("Target.createTarget", json!({ "url": "about:blank" }))
            .await?;
        let target_id = created
            .get("targetId")
            .and_then(Value::as_str)
            .ok_or_else(|| RenderError::Internal("CDP Target.createTarget returned no targetId".into()))?
            .to_string();

        let attached = page
            .send_browser("Target.attachToTarget", json!({ "targetId": target_id, "flatten": true }))
            .await?;
        page.session_id = attached
            .get("sessionId")
            .and_then(Value::as_str)
            .ok_or_else(|| RenderError::Internal("CDP Target.attachToTarget returned no sessionId".into()))?
            .to_string();

        page.send("Page.enable", json!({})).await?;
        if policy == CdpNetworkPolicy::PublicOnly {
            page.send(
                "Fetch.enable",
                json!({ "patterns": [{ "urlPattern": "*" }] }),
            )
            .await?;
        }
        page.send(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width": width,
                "height": height,
                "deviceScaleFactor": 1,
                "mobile": false
            }),
        )
        .await?;

        if reduced_motion {
            page.send(
                "Emulation.setEmulatedMedia",
                json!({ "features": [{ "name": "prefers-reduced-motion", "value": "reduce" }] }),
            )
            .await?;
        }

        Ok(page)
    }

    /// Navigates the page to `url` and waits for `Page.loadEventFired`.
    pub async fn navigate(&mut self, url: &str) -> Result<(), RenderError> {
        self.navigate_with_timeout(url, CMD_TIMEOUT).await
    }

    /// Navigates the page to `url` and waits up to `timeout` for `Page.loadEventFired`.
    pub async fn navigate_with_timeout(&mut self, url: &str, timeout: Duration) -> Result<(), RenderError> {
        let nav = self.send("Page.navigate", json!({ "url": url })).await?;
        if let Some(err) = nav.get("errorText").and_then(Value::as_str) {
            return Err(RenderError::Failed(format!("page navigation failed: {err}")));
        }
        self.wait_for_event("Page.loadEventFired", timeout).await
    }

    /// Evaluates an async JS expression and returns its JSON value.
    pub async fn eval_json(&mut self, expression: &str) -> Result<Value, RenderError> {
        let res = self
            .send(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "awaitPromise": true,
                    "returnByValue": true
                }),
            )
            .await?;
        if let Some(exc) = res.get("exceptionDetails") {
            let msg = exc
                .pointer("/exception/description")
                .or_else(|| exc.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("JS evaluation error");
            return Err(RenderError::Failed(msg.to_string()));
        }
        Ok(res.pointer("/result/value").cloned().unwrap_or(Value::Null))
    }

    pub async fn run_before_every_page(&mut self, script: &str) -> Result<(), RenderError> {
        self.send("Page.addScriptToEvaluateOnNewDocument", json!({ "source": script })).await.map(|_| ())
    }

    /// Emulates a CSS media type (e.g. `"print"` or `"screen"`).
    pub async fn emulate_media(&mut self, media: &str) -> Result<(), RenderError> {
        self.send("Emulation.setEmulatedMedia", json!({ "media": media })).await?;
        Ok(())
    }

    /// Resizes the emulated viewport without relaunching Chromium.
    pub async fn set_viewport(&mut self, width: u32, height: u32) -> Result<(), RenderError> {
        self.set_viewport_with_mobile(width, height, false).await
    }

    /// Resizes the emulated viewport with explicit mobile emulation flag.
    pub async fn set_viewport_with_mobile(&mut self, width: u32, height: u32, mobile: bool) -> Result<(), RenderError> {
        self.send(
            "Emulation.setDeviceMetricsOverride",
            json!({
                "width": width,
                "height": height,
                "deviceScaleFactor": 1,
                "mobile": mobile
            }),
        )
        .await?;
        Ok(())
    }

    /// Prints the current page to PDF bytes at `(width_px, height_px)` with zero margins.
    pub async fn print_to_pdf(&mut self, width_px: u32, height_px: u32) -> Result<Vec<u8>, RenderError> {
        use base64::Engine as _;
        let res = self
            .send(
                "Page.printToPDF",
                json!({
                    "paperWidth": f64::from(width_px) / 96.0,
                    "paperHeight": f64::from(height_px) / 96.0,
                    "marginTop": 0.0,
                    "marginBottom": 0.0,
                    "marginLeft": 0.0,
                    "marginRight": 0.0,
                    "printBackground": true,
                    "preferCSSPageSize": false
                }),
            )
            .await?;
        let data = res
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| RenderError::Internal("CDP Page.printToPDF returned no data".into()))?;
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| RenderError::Internal(format!("invalid PDF base64: {e}")))
    }

    /// Captures a PNG screenshot of the viewport `(0, 0, width, height)`.
    pub async fn screenshot_png(&mut self, width: u32, height: u32) -> Result<Vec<u8>, RenderError> {
        self.screenshot_png_scaled(width, height, 1.0).await
    }

    /// Captures a PNG screenshot of `(0, 0, width, height)` scaled by `scale`.
    pub async fn screenshot_png_scaled(&mut self, width: u32, height: u32, scale: f64) -> Result<Vec<u8>, RenderError> {
        use base64::Engine as _;
        let res = self
            .send(
                "Page.captureScreenshot",
                json!({
                    "format": "png",
                    "clip": { "x": 0, "y": 0, "width": width, "height": height, "scale": scale }
                }),
            )
            .await?;
        let data = res
            .get("data")
            .and_then(Value::as_str)
            .ok_or_else(|| RenderError::Internal("CDP Page.captureScreenshot returned no data".into()))?;
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| RenderError::Internal(format!("invalid PNG base64: {e}")))
    }

    /// Cleanly terminates Chromium.
    pub async fn close(mut self) {
        let _ = self.ws.close(None).await;
        let _ = self.child.kill().await;
    }

    async fn send_browser(&mut self, method: &str, params: Value) -> Result<Value, RenderError> {
        self.send_raw(None, method, params).await
    }

    async fn send(&mut self, method: &str, params: Value) -> Result<Value, RenderError> {
        let sid = self.session_id.clone();
        self.send_raw(Some(&sid), method, params).await
    }

    async fn send_raw(&mut self, session_id: Option<&str>, method: &str, params: Value) -> Result<Value, RenderError> {
        let id = self.next_id;
        self.next_id += 1;
        let mut msg = json!({ "id": id, "method": method, "params": params });
        if let Some(sid) = session_id {
            msg["sessionId"] = Value::String(sid.to_string());
        }
        self.ws
            .send(Message::Text(msg.to_string().into()))
            .await
            .map_err(|e| RenderError::Internal(format!("CDP send {method} failed: {e}")))?;

        let deadline = tokio::time::Instant::now() + CMD_TIMEOUT;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return Err(RenderError::Timeout(format!("CDP {method} timed out")));
            }
            let frame = tokio::time::timeout(remaining, self.ws.next())
                .await
                .map_err(|_| RenderError::Timeout(format!("CDP {method} timed out")))?;
            let Some(Ok(Message::Text(text))) = frame else {
                if frame.is_none() {
                    return Err(RenderError::Internal("CDP WebSocket closed unexpectedly".into()));
                }
                continue;
            };
            let parsed: Value = serde_json::from_str(&text)
                .map_err(|e| RenderError::Internal(format!("invalid CDP JSON: {e}")))?;
            if self.maybe_handle_fetch_paused(&parsed).await? {
                continue;
            }
            if parsed.get("id").and_then(Value::as_u64) == Some(id) {
                if let Some(err) = parsed.get("error") {
                    let msg = err.get("message").and_then(Value::as_str).unwrap_or("CDP error");
                    return Err(RenderError::Failed(format!("{method}: {msg}")));
                }
                return Ok(parsed.get("result").cloned().unwrap_or(Value::Null));
            }
        }
    }

    async fn wait_for_event(&mut self, event_name: &str, timeout: Duration) -> Result<(), RenderError> {
        let deadline = tokio::time::Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                return Err(RenderError::Timeout(format!("timed out waiting for {event_name}")));
            }
            let frame = tokio::time::timeout(remaining, self.ws.next())
                .await
                .map_err(|_| RenderError::Timeout(format!("timed out waiting for {event_name}")))?;
            let Some(Ok(Message::Text(text))) = frame else {
                if frame.is_none() {
                    return Err(RenderError::Internal("CDP WebSocket closed while waiting for event".into()));
                }
                continue;
            };
            if let Ok(parsed) = serde_json::from_str::<Value>(&text) {
                if self.maybe_handle_fetch_paused(&parsed).await? {
                    continue;
                }
                if parsed.get("method").and_then(Value::as_str) == Some(event_name) {
                    return Ok(());
                }
            }
        }
    }

    async fn maybe_handle_fetch_paused(&mut self, parsed: &Value) -> Result<bool, RenderError> {
        if parsed.get("method").and_then(Value::as_str) != Some("Fetch.requestPaused") {
            return Ok(false);
        }
        let Some(request_id) = parsed.pointer("/params/requestId").and_then(Value::as_str) else {
            return Ok(true);
        };
        let req_url = parsed
            .pointer("/params/request/url")
            .and_then(Value::as_str)
            .unwrap_or("");
        let allowed = match self.url_guard.as_ref() {
            Some(guard) if !req_url.is_empty() => guard(req_url).await.is_ok(),
            _ => false,
        };
        let id = self.next_id;
        self.next_id += 1;
        let reply = if allowed {
            json!({
                "id": id,
                "sessionId": self.session_id,
                "method": "Fetch.continueRequest",
                "params": { "requestId": request_id }
            })
        } else {
            json!({
                "id": id,
                "sessionId": self.session_id,
                "method": "Fetch.failRequest",
                "params": { "requestId": request_id, "errorReason": "AccessDenied" }
            })
        };
        self.ws
            .send(Message::Text(reply.to_string().into()))
            .await
            .map_err(|e| RenderError::Internal(format!("CDP Fetch reply failed: {e}")))?;
        Ok(true)
    }
}

async fn read_devtools_endpoint(stderr: tokio::process::ChildStderr) -> Result<String, RenderError> {
    let mut lines = BufReader::new(stderr).lines();
    let mut log = String::new();
    let fut = async {
        while let Ok(Some(line)) = lines.next_line().await {
            if let Some(at) = line.find("DevTools listening on ") {
                let url = line[at + "DevTools listening on ".len()..].trim().to_string();
                if url.starts_with("ws://") {
                    return Ok(url);
                }
            }
            if log.len() < 2048 {
                log.push_str(&line);
                log.push('\n');
            }
        }
        Err(RenderError::Failed(format!("Chromium exited before DevTools was ready: {log}")))
    };
    tokio::time::timeout(START_TIMEOUT, fut)
        .await
        .map_err(|_| RenderError::Timeout(format!("Chromium did not start in time: {log}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_chromium_prefers_existing_override() {
        let tmp = tempfile::tempdir().unwrap();
        let fake = tmp.path().join("chromium");
        std::fs::write(&fake, b"").unwrap();
        assert_eq!(find_chromium(Some(&fake)), Some(fake));
    }

    #[cfg(unix)]
    async fn fake_chromium_script(dir: &Path, name: &str, body: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let path = dir.join(name);
        tokio::fs::write(&path, format!("#!/bin/sh\n{body}\n")).await.unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        path
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn launch_reports_spawn_and_early_exit_errors() {
        let tmp = tempfile::tempdir().unwrap();
        let err = CdpPage::launch(&tmp.path().join("no-such-bin"), tmp.path(), 800, 600, false)
            .await
            .err()
            .unwrap();
        assert!(matches!(err, RenderError::Unavailable(_)));

        let quitter = fake_chromium_script(tmp.path(), "quit.sh", "echo 'crash' >&2\nexit 1").await;
        let err = CdpPage::launch(&quitter, tmp.path(), 800, 600, false)
            .await
            .err()
            .unwrap();
        assert!(matches!(err, RenderError::Failed(_)));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn cdp_page_handles_commands_and_protocol_errors_over_mock_ws() {
        use base64::Engine as _;

        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let ws_url = format!("ws://{addr}/devtools/browser/test");

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let mut eval_calls = 0usize;
            let mut pdf_calls = 0usize;
            let mut shot_calls = 0usize;
            let mut nav_calls = 0usize;
            while let Some(Ok(Message::Text(text))) = ws.next().await {
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req["id"].as_u64().unwrap();
                let method = req["method"].as_str().unwrap();
                match method {
                    "Target.createTarget" => {
                        let resp = json!({ "id": id, "result": { "targetId": "t1" } });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Target.attachToTarget" => {
                        let resp = json!({ "id": id, "result": { "sessionId": "s1" } });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.enable" | "Emulation.setDeviceMetricsOverride" | "Emulation.setEmulatedMedia" => {
                        let resp = json!({ "id": id, "result": {} });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.navigate" => {
                        nav_calls += 1;
                        if nav_calls == 1 {
                            let resp = json!({ "id": id, "result": { "frameId": "f1" } });
                            ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                            let ev = json!({ "method": "Page.loadEventFired", "params": { "timestamp": 1 } });
                            ws.send(Message::Text(ev.to_string().into())).await.unwrap();
                        } else {
                            let resp = json!({ "id": id, "result": { "errorText": "net::ERR_FAILED" } });
                            ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                        }
                    }
                    "Runtime.evaluate" => {
                        eval_calls += 1;
                        let resp = match eval_calls {
                            1 => json!({ "id": id, "result": { "result": { "value": { "ok": true } } } }),
                            2 => json!({ "id": id, "result": { "exceptionDetails": { "text": "Uncaught Error" } } }),
                            _ => json!({ "id": id, "error": { "code": -32000, "message": "boom" } }),
                        };
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.printToPDF" => {
                        pdf_calls += 1;
                        let resp = match pdf_calls {
                            1 => {
                                let b64 = base64::engine::general_purpose::STANDARD.encode(b"%PDF-1.4");
                                json!({ "id": id, "result": { "data": b64 } })
                            }
                            2 => json!({ "id": id, "result": {} }),
                            _ => json!({ "id": id, "result": { "data": "!!!not-base64!!!" } }),
                        };
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.captureScreenshot" => {
                        shot_calls += 1;
                        let resp = match shot_calls {
                            1 => {
                                let b64 = base64::engine::general_purpose::STANDARD.encode(b"\x89PNG");
                                json!({ "id": id, "result": { "data": b64 } })
                            }
                            2 => json!({ "id": id, "result": {} }),
                            _ => json!({ "id": id, "result": { "data": "!!!not-base64!!!" } }),
                        };
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    _ => break,
                }
            }
        });

        let tmp = tempfile::tempdir().unwrap();
        let fake_chrome = fake_chromium_script(
            tmp.path(),
            "chrome.sh",
            &format!("echo 'DevTools listening on {ws_url}' >&2\nsleep 10"),
        )
        .await;

        let mut page = CdpPage::launch(&fake_chrome, tmp.path(), 1280, 720, true).await.unwrap();
        page.set_viewport(640, 360).await.unwrap();
        page.emulate_media("print").await.unwrap();

        page.navigate("file:///index.html").await.unwrap();
        assert!(matches!(page.navigate("file:///bad").await, Err(RenderError::Failed(_))));

        assert_eq!(page.eval_json("1").await.unwrap(), json!({ "ok": true }));
        assert!(matches!(page.eval_json("throw 1").await, Err(RenderError::Failed(_))));
        assert!(matches!(page.eval_json("boom").await, Err(RenderError::Failed(_))));

        assert_eq!(page.print_to_pdf(1920, 1080).await.unwrap(), b"%PDF-1.4");
        assert!(matches!(page.print_to_pdf(1920, 1080).await, Err(RenderError::Internal(_))));
        assert!(matches!(page.print_to_pdf(1920, 1080).await, Err(RenderError::Internal(_))));

        assert_eq!(page.screenshot_png(640, 360).await.unwrap(), b"\x89PNG");
        assert!(matches!(page.screenshot_png(640, 360).await, Err(RenderError::Internal(_))));
        assert!(matches!(page.screenshot_png(640, 360).await, Err(RenderError::Internal(_))));

        page.close().await;
        let _ = server.await;
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn public_only_policy_allows_public_https_and_denies_private_ips_via_fetch() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let ws_url = format!("ws://{addr}/devtools/browser/fetch-test");

        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(stream).await.unwrap();
            let mut fetch_enabled = false;
            let mut decisions: Vec<(String, String, Option<String>)> = Vec::new();
            while let Some(Ok(Message::Text(text))) = ws.next().await {
                let req: Value = serde_json::from_str(&text).unwrap();
                let id = req.get("id").and_then(Value::as_u64);
                let method = req.get("method").and_then(Value::as_str).unwrap_or("");
                match method {
                    "Target.createTarget" => {
                        let resp = json!({ "id": id.unwrap(), "result": { "targetId": "t1" } });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Target.attachToTarget" => {
                        let resp = json!({ "id": id.unwrap(), "result": { "sessionId": "s1" } });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.enable" | "Emulation.setDeviceMetricsOverride" | "Emulation.setEmulatedMedia" => {
                        let resp = json!({ "id": id.unwrap(), "result": {} });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Fetch.enable" => {
                        fetch_enabled = true;
                        let resp = json!({ "id": id.unwrap(), "result": {} });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                    }
                    "Page.navigate" => {
                        let ev1 = json!({
                            "method": "Fetch.requestPaused",
                            "params": { "requestId": "req-pub", "request": { "url": "https://example.com/app.css" } }
                        });
                        let ev2 = json!({
                            "method": "Fetch.requestPaused",
                            "params": { "requestId": "req-loop", "request": { "url": "http://127.0.0.1:8080/secret" } }
                        });
                        let ev3 = json!({
                            "method": "Fetch.requestPaused",
                            "params": { "requestId": "req-meta", "request": { "url": "http://169.254.169.254/latest/meta-data" } }
                        });
                        ws.send(Message::Text(ev1.to_string().into())).await.unwrap();
                        ws.send(Message::Text(ev2.to_string().into())).await.unwrap();
                        ws.send(Message::Text(ev3.to_string().into())).await.unwrap();
                        let resp = json!({ "id": id.unwrap(), "result": { "frameId": "f1" } });
                        ws.send(Message::Text(resp.to_string().into())).await.unwrap();
                        let loaded = json!({ "method": "Page.loadEventFired", "params": { "timestamp": 2 } });
                        ws.send(Message::Text(loaded.to_string().into())).await.unwrap();
                    }
                    "Fetch.continueRequest" | "Fetch.failRequest" => {
                        let rid = req.pointer("/params/requestId").and_then(Value::as_str).unwrap_or("").to_string();
                        let reason = req.pointer("/params/errorReason").and_then(Value::as_str).map(str::to_string);
                        decisions.push((rid, method.to_string(), reason));
                    }
                    _ => break,
                }
            }
            (fetch_enabled, decisions)
        });

        let tmp = tempfile::tempdir().unwrap();
        let fake_chrome = fake_chromium_script(
            tmp.path(),
            "chrome-fetch.sh",
            &format!("echo 'args:' \"$@\" > {}/args.txt\necho 'DevTools listening on {ws_url}' >&2\nsleep 10", tmp.path().display()),
        )
        .await;

        let guard: UrlGuard = Arc::new(|url: &str| {
            let url = url.to_string();
            Box::pin(async move {
                if url.starts_with("https://example.com/") {
                    Ok(())
                } else {
                    Err("blocked private host".to_string())
                }
            })
        });

        let mut page = CdpPage::launch_with_policy(
            &fake_chrome,
            tmp.path(),
            1280,
            800,
            true,
            CdpNetworkPolicy::PublicOnly,
            Some(guard),
        )
        .await
        .unwrap();

        let args = std::fs::read_to_string(tmp.path().join("args.txt")).unwrap();
        assert!(!args.contains("--proxy-server=127.0.0.1:9"), "PublicOnly must omit offline proxy: {args}");

        page.navigate("https://example.com/").await.unwrap();
        page.close().await;

        let (fetch_enabled, decisions) = server.await.unwrap();
        assert!(fetch_enabled, "Fetch.enable must be called in PublicOnly mode");
        assert!(decisions.contains(&("req-pub".into(), "Fetch.continueRequest".into(), None)), "got {decisions:?}");
        assert!(decisions.contains(&("req-loop".into(), "Fetch.failRequest".into(), Some("AccessDenied".into()))), "got {decisions:?}");
        assert!(decisions.contains(&("req-meta".into(), "Fetch.failRequest".into(), Some("AccessDenied".into()))), "got {decisions:?}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn public_only_policy_requires_url_guard() {
        let tmp = tempfile::tempdir().unwrap();
        let fake_chrome = fake_chromium_script(tmp.path(), "unused.sh", "exit 1").await;
        let err = CdpPage::launch_with_policy(
            &fake_chrome,
            tmp.path(),
            1280,
            800,
            true,
            CdpNetworkPolicy::PublicOnly,
            None,
        )
        .await
        .err()
        .unwrap();
        assert!(matches!(err, RenderError::InvalidInput(_)));
    }
}

