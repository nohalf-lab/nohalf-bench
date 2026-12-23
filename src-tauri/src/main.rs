#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod crypto;
mod netguard;
mod preflight;
mod runner;

use config::{
    load_or_migrate_settings, resolve_checkpoint_path, resolve_settings_path,
    save_settings_atomic, UserSettings,
};
use preflight::{check_vram_preflight, PreflightStatus};
use runner::{
    clear_checkpoint, execute_and_seal_resumable, infer_openai_sse_with_scratch, load_checkpoint,
    shared_http_agent, verify_receipt, CheckpointSummary, PublicReceipt, RunRequest, SseScratch,
};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

static MEASURE_QUIET: AtomicBool = AtomicBool::new(false);
static MEASURE_CANCEL: AtomicBool = AtomicBool::new(false);

/// Configures the embedded WebView for near-zero GPU/VRAM and minimal RAM footprint
/// before any UI or GPU context is initialized. Respects explicit user env overrides.
fn configure_low_gpu_runtime() {
    #[cfg(target_os = "linux")]
    {
        if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
            std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
        }
        if std::env::var_os("WEBKIT_DISABLE_COMPOSITING_MODE").is_none() {
            std::env::set_var("WEBKIT_DISABLE_COMPOSITING_MODE", "1");
        }
    }
    #[cfg(target_os = "windows")]
    {
        if std::env::var_os("WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS").is_none() {
            std::env::set_var(
                "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS",
                "--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64",
            );
        }
    }
}

#[derive(Debug, Serialize)]
struct HfModelInfo {
    repo_id: String,
    downloads: u64,
    likes: u64,
    license: Option<String>,
    pipeline_tag: Option<String>,
}

#[derive(Deserialize)]
struct EndpointModelsResp {
    #[serde(default)]
    data: Vec<EndpointModelItem>,
}

#[derive(Deserialize)]
struct EndpointModelItem {
    id: String,
}

#[derive(Deserialize)]
struct HfApiResp {
    #[serde(default)]
    downloads: u64,
    #[serde(default)]
    likes: u64,
    #[serde(rename = "cardData")]
    card_data: Option<HfCardData>,
    pipeline_tag: Option<String>,
}

#[derive(Deserialize)]
struct HfCardData {
    license: Option<String>,
}

#[tauri::command]
fn cmd_load_settings() -> UserSettings {
    load_or_migrate_settings(&resolve_settings_path(None))
}

#[tauri::command]
fn cmd_save_settings(settings: UserSettings) -> Result<(), String> {
    if MEASURE_QUIET.load(Ordering::Relaxed) {
        // Never silently drop a save: the UI keeps the value in localStorage and re-saves when the run ends.
        return Err(
            "Settings save deferred: measurement quiet mode is active — retry after the run finishes"
                .into(),
        );
    }
    save_settings_atomic(&resolve_settings_path(None), &settings)
        .map_err(|e| format!("Failed to save settings: {e}"))
}

/// Zero-interference benchmark guard: suppresses background disk writes during active measurement.
#[tauri::command]
fn cmd_set_measure_quiet(active: bool) -> Result<(), String> {
    MEASURE_QUIET.store(active, Ordering::Release);
    Ok(())
}

/// Signals the active benchmark worker to pause/cancel cleanly and preserve its checkpoint.
#[tauri::command]
fn cmd_cancel_run() -> Result<(), String> {
    MEASURE_CANCEL.store(true, Ordering::Release);
    Ok(())
}

/// Returns summary of any unfinished benchmark checkpoint so the user can resume seamlessly.
#[tauri::command]
fn cmd_get_checkpoint() -> Option<CheckpointSummary> {
    let path = resolve_checkpoint_path(None);
    load_checkpoint(&path).as_ref().map(CheckpointSummary::from)
}

/// Discards any saved partial benchmark checkpoint.
#[tauri::command]
fn cmd_clear_checkpoint() -> Result<(), String> {
    clear_checkpoint(&resolve_checkpoint_path(None));
    Ok(())
}

#[tauri::command]
async fn cmd_preflight(estimated_need_gb: f64) -> Result<PreflightStatus, String> {
    tauri::async_runtime::spawn_blocking(move || check_vram_preflight(estimated_need_gb))
        .await
        .map_err(|e| format!("Preflight task failed: {e}"))
}

#[tauri::command]
async fn cmd_run_and_seal(req: RunRequest) -> Result<PublicReceipt, String> {
    tauri::async_runtime::spawn_blocking(move || {
        netguard::guard_bearer_transport(&req.endpoint_url, req.api_key.as_deref())?;
        let mut scratch = SseScratch::new(&req.endpoint_url, req.api_key.as_deref());
        let model = req.model_name.clone();
        let cp_path = resolve_checkpoint_path(None);
        MEASURE_CANCEL.store(false, Ordering::Release);
        MEASURE_QUIET.store(true, Ordering::Release);
        let res = execute_and_seal_resumable(req, Some(&cp_path), Some(&MEASURE_CANCEL), |prompt| {
            infer_openai_sse_with_scratch(&mut scratch, &model, prompt, Some(&MEASURE_CANCEL))
        });
        MEASURE_QUIET.store(false, Ordering::Release);
        res
    })
    .await
    .map_err(|e| format!("Benchmark worker failed: {e}"))?
}

#[derive(Debug, Serialize)]
struct DiscoveredEndpoint {
    engine: &'static str,
    endpoint_url: &'static str,
    models: Vec<String>,
}

#[derive(Deserialize)]
struct OllamaTagsResp {
    #[serde(default)]
    models: Vec<OllamaTagItem>,
}

#[derive(Deserialize)]
struct OllamaTagItem {
    name: String,
}

fn fetch_models_with_agent(
    agent: &ureq::Agent,
    base_url: &str,
    api_key: Option<&str>,
) -> Result<Vec<String>, String> {
    netguard::guard_bearer_transport(base_url, api_key)?;
    let clean = base_url.trim_end_matches('/');
    let url = format!("{clean}/models");
    let mut req = agent.get(&url);
    if let Some(k) = api_key.map(str::trim).filter(|k| !k.is_empty()) {
        req = req.set("Authorization", &format!("Bearer {k}"));
    }
    if let Ok(resp) = req.call() {
        if let Ok(parsed) = serde_json::from_reader::<_, EndpointModelsResp>(resp.into_reader()) {
            return Ok(parsed.data.into_iter().map(|m| m.id).collect());
        }
    }
    // Fallback for native Ollama /api/tags when /v1/models is disabled or omitted
    let root_base = clean.strip_suffix("/v1").unwrap_or(clean);
    let tags_url = format!("{root_base}/api/tags");
    if let Ok(resp) = agent.get(&tags_url).call() {
        if let Ok(parsed) = serde_json::from_reader::<_, OllamaTagsResp>(resp.into_reader()) {
            return Ok(parsed.models.into_iter().map(|m| m.name).collect());
        }
    }
    Err(format!("Failed to list models from {clean}"))
}

/// Parallel 6-port local inference scanner with 120ms raw TCP pre-probe (zero HTTP overhead on closed ports).
#[tauri::command]
async fn cmd_scan_local_endpoints() -> Result<Vec<DiscoveredEndpoint>, String> {
    tauri::async_runtime::spawn_blocking(|| {
        const PROBES: [(&str, u16, &str); 6] = [
            ("Ollama", 11434, "http://127.0.0.1:11434/v1"),
            ("LM Studio", 1234, "http://127.0.0.1:1234/v1"),
            ("llama.cpp / MLX", 8080, "http://127.0.0.1:8080/v1"),
            ("vLLM / SGLang", 8000, "http://127.0.0.1:8000/v1"),
            ("Tabby / WebUI", 5000, "http://127.0.0.1:5000/v1"),
            ("KoboldCpp", 5001, "http://127.0.0.1:5001/v1"),
        ];
        let probe_agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_millis(250))
            .timeout_read(Duration::from_millis(500))
            .build();
        std::thread::scope(|s| {
            let handles: Vec<_> = PROBES
                .iter()
                .map(|&(engine, port, base)| {
                    let agent = &probe_agent;
                    s.spawn(move || {
                        let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
                        if TcpStream::connect_timeout(&addr, Duration::from_millis(120)).is_err() {
                            return None;
                        }
                        fetch_models_with_agent(agent, base, None).ok().map(|models| {
                            DiscoveredEndpoint {
                                engine,
                                endpoint_url: base,
                                models,
                            }
                        })
                    })
                })
                .collect();
            handles.into_iter().filter_map(|h| h.join().ok().flatten()).collect()
        })
    })
    .await
    .map_err(|e| format!("Local scan failed: {e}"))
}

#[tauri::command]
async fn cmd_list_endpoint_models(
    endpoint_url: String,
    api_key: Option<String>,
) -> Result<Vec<String>, String> {
    tauri::async_runtime::spawn_blocking(move || {
        fetch_models_with_agent(shared_http_agent(), &endpoint_url, api_key.as_deref())
    })
    .await
    .map_err(|e| format!("Model listing failed: {e}"))?
}

#[tauri::command]
async fn cmd_fetch_hf_model(repo_id: String) -> Result<HfModelInfo, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // Strict org/model charset: blocks ?, #, extra '/', '..' and other URL injection.
        let clean = netguard::validate_hf_repo_id(&repo_id)?;
        let url = format!("https://huggingface.co/api/models/{clean}");
        let resp = shared_http_agent()
            .get(&url)
            .call()
            .map_err(|e| format!("HF API fetch failed: {e}"))?;
        let val: HfApiResp = serde_json::from_reader(resp.into_reader())
            .map_err(|e| format!("Invalid HF JSON: {e}"))?;
        Ok(HfModelInfo {
            repo_id: clean,
            downloads: val.downloads,
            likes: val.likes,
            license: val.card_data.and_then(|c| c.license),
            pipeline_tag: val.pipeline_tag,
        })
    })
    .await
    .map_err(|e| format!("HF fetch worker failed: {e}"))?
}

#[tauri::command]
async fn cmd_verify_receipt(
    target: PublicReceipt,
    lora_path: Option<String>,
) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || {
        verify_receipt(&target, lora_path.as_deref().map(Path::new))
    })
    .await
    .map_err(|e| format!("Verify worker failed: {e}"))?
}

#[tauri::command]
async fn cmd_fetch_remote_json(url: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || {
        // Redirects are not followed automatically: every hop is re-validated against the
        // same https allow-list, so an open redirect on an allowed host cannot pivot elsewhere.
        let agent = ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(30))
            .redirects(0)
            .build();
        let mut current = url;
        for _hop in 0..4 {
            netguard::validate_remote_json_url(&current)?;
            let resp = agent
                .get(&current)
                .call()
                .map_err(|e| format!("Network fetch failed: {e}"))?;
            let status = resp.status();
            if (300..400).contains(&status) {
                let loc = resp
                    .header("location")
                    .ok_or_else(|| format!("Redirect ({status}) without Location header"))?;
                netguard::validate_remote_json_url(loc)
                    .map_err(|e| format!("Redirect target rejected: {e}"))?;
                current = loc.to_string();
                continue;
            }
            return resp
                .into_string()
                .map_err(|e| format!("Invalid UTF-8 body: {e}"));
        }
        Err("Too many redirects (max 3)".into())
    })
    .await
    .map_err(|e| format!("Remote fetch worker failed: {e}"))?
}

fn main() {
    configure_low_gpu_runtime();
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            cmd_load_settings,
            cmd_save_settings,
            cmd_set_measure_quiet,
            cmd_cancel_run,
            cmd_get_checkpoint,
            cmd_clear_checkpoint,
            cmd_preflight,
            cmd_run_and_seal,
            cmd_list_endpoint_models,
            cmd_scan_local_endpoints,
            cmd_fetch_hf_model,
            cmd_verify_receipt,
            cmd_fetch_remote_json
        ])
        .run(tauri::generate_context!())
        .expect("error while running NOHALF BENCH");
}
