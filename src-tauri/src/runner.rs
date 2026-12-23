use crate::crypto::{compute_merkle_root, hex_encode_32, sha256_bytes, sha256_file_zero_copy, utc_iso8601_now};
use crate::netguard;
use serde::de::{IgnoredAny, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use std::borrow::Cow;
use std::fmt;
use std::fs;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

/// Global keep-alive HTTP client pool (zero repeated TLS/TCP setup across benchmark prompts).
#[inline]
pub fn shared_http_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| {
        ureq::AgentBuilder::new()
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(120))
            .max_idle_connections(4)
            .max_idle_connections_per_host(2)
            .build()
    })
}

/// Reusable scratch buffers hoisted across prompts to eliminate per-prompt heap churn.
pub struct SseScratch {
    pub url: String,
    pub auth_header: Option<String>,
    pub body_buf: Vec<u8>,
    pub line_buf: String,
}

impl SseScratch {
    pub fn new(endpoint_url: &str, api_key: Option<&str>) -> Self {
        let base = endpoint_url.trim_end_matches('/');
        let mut url = String::with_capacity(base.len() + 17);
        url.push_str(base);
        url.push_str("/chat/completions");
        let auth_header = api_key
            .map(str::trim)
            .filter(|k| !k.is_empty())
            .map(|k| format!("Bearer {k}"));
        Self {
            url,
            auth_header,
            body_buf: Vec::with_capacity(512),
            line_buf: String::with_capacity(512),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalPrompt {
    pub id: String,
    pub prompt: String,
    pub expected: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunRequest {
    pub endpoint_url: String,
    pub api_key: Option<String>,
    pub model_name: String,
    pub dataset_id: String,
    pub dataset_sha256: String,
    pub model_file_path: Option<String>,
    pub lora_file_path: Option<String>,
    pub prompts: Vec<EvalPrompt>,
    /// When true, resumes from a matching on-disk checkpoint if model/dataset/weights match.
    #[serde(default)]
    pub resume: bool,
}

/// A decode rate needs at least this many content chunks and this much decode time to be
/// measurable; anything shorter is reported as unmeasured (`None` → JSON `null`) instead of
/// producing a fabricated spike (e.g. 1 chunk in 1 ms → "1000.0 tok/s").
pub const MIN_DECODE_CHUNKS: usize = 2;
pub const MIN_DECODE_WINDOW_MS: f64 = 5.0;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SseMetrics {
    pub content: String,
    pub ttft_ms: f64,
    pub total_ms: f64,
    pub token_chunks: usize,
    /// Decode tok/s, or `None` when the stream was too short to measure a decode interval.
    pub tps: Option<f64>,
}

/// Pure decode-rate calculation: prefers the server-reported `usage.completion_tokens` over the
/// SSE chunk count, and returns `None` when the sample is too short to be a real decode rate.
pub fn compute_decode_tps(chunks: usize, gen_ms: f64, usage_completion_tokens: Option<u64>) -> Option<f64> {
    if chunks < MIN_DECODE_CHUNKS || gen_ms < MIN_DECODE_WINDOW_MS {
        return None;
    }
    let tokens = usage_completion_tokens
        .filter(|&n| n > 0)
        .map(|n| n as f64)
        .unwrap_or(chunks as f64);
    if tokens <= 0.0 {
        return None;
    }
    Some(tokens / (gen_ms / 1000.0))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PublicReceipt {
    pub receipt_version: u32,
    pub timestamp_utc: String,
    pub model_name: String,
    pub dataset_id: String,
    pub dataset_sha256: String,
    pub model_sha256: Option<String>,
    pub lora_commitment: Option<String>,
    pub merkle_root: String,
    pub score_pct: f64,
    /// `None` (serialized `null`) when no prompt had a measurable decode interval (all single-chunk
    /// answers or < 5 ms decode window), or in browser end-to-end mode when unmeasurable.
    pub avg_tps: Option<f64>,
    /// `None` (serialized `null`) when the transport cannot measure TTFT (browser end-to-end mode).
    pub avg_ttft_ms: Option<f64>,
    pub sample_count: usize,
    /// "sse_decode" (desktop SSE streaming: decode tok/s + TTFT) or "browser_e2e" (end-to-end tok/s, TTFT unmeasured).
    #[serde(default = "default_metric_mode")]
    pub metric_mode: String,
    pub receipt_hash: String,
}

fn default_metric_mode() -> String {
    "sse_decode".to_string()
}

/// Compact per-prompt checkpoint record (stores leaf digest & metrics without raw text bloat).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct CompletedPrompt {
    pub id: String,
    pub leaf_digest: [u8; 32],
    pub hit: bool,
    pub tps: Option<f64>,
    pub ttft_ms: f64,
}

/// Schema-tolerant resumable benchmark checkpoint persisted atomically between prompts.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct RunCheckpoint {
    pub schema_version: u32,
    pub run_key: String,
    pub model_name: String,
    pub dataset_id: String,
    pub dataset_sha256: String,
    pub total_prompts: usize,
    pub updated_utc: String,
    pub completed: Vec<CompletedPrompt>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointSummary {
    pub run_key: String,
    pub model_name: String,
    pub dataset_id: String,
    pub completed_count: usize,
    pub total_prompts: usize,
    pub updated_utc: String,
}

impl From<&RunCheckpoint> for CheckpointSummary {
    fn from(cp: &RunCheckpoint) -> Self {
        Self {
            run_key: cp.run_key.clone(),
            model_name: cp.model_name.clone(),
            dataset_id: cp.dataset_id.clone(),
            completed_count: cp.completed.len(),
            total_prompts: cp.total_prompts,
            updated_utc: cp.updated_utc.clone(),
        }
    }
}

pub fn load_checkpoint(path: &Path) -> Option<RunCheckpoint> {
    let raw = fs::read_to_string(path).ok()?;
    let cp: RunCheckpoint = serde_json::from_str(&raw).ok()?;
    if cp.run_key.is_empty() || cp.completed.is_empty() || cp.completed.len() >= cp.total_prompts {
        return None;
    }
    Some(cp)
}

pub fn save_checkpoint_atomic(path: &Path, cp: &RunCheckpoint) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let tmp = path.with_extension("json.tmp");
    if let Ok(body) = serde_json::to_vec(cp) {
        if fs::write(&tmp, body).is_ok() {
            let _ = fs::rename(&tmp, path);
        }
    }
}

pub fn clear_checkpoint(path: &Path) {
    let _ = fs::remove_file(path);
}

fn compute_run_key(
    req: &RunRequest,
    model_sha: Option<&str>,
    lora_commit: Option<&str>,
) -> String {
    let mut key_buf = String::with_capacity(256);
    key_buf.push_str(&req.model_name);
    key_buf.push('|');
    key_buf.push_str(&req.dataset_id);
    key_buf.push('|');
    key_buf.push_str(&req.dataset_sha256);
    key_buf.push('|');
    key_buf.push_str(model_sha.unwrap_or("-"));
    key_buf.push('|');
    key_buf.push_str(lora_commit.unwrap_or("-"));
    key_buf.push('|');
    for p in &req.prompts {
        key_buf.push_str(&p.id);
        key_buf.push(',');
    }
    hex_encode_32(&sha256_bytes(key_buf.as_bytes()))
}

/// Zero-Vec SSE chunk deserializer: extracts `choices[0].delta.content` with ZERO heap Vec allocation per token.
#[derive(Deserialize)]
struct SseChunk<'a> {
    /// `#[serde(default)]`: usage/finish chunks without `choices` parse as `None` instead of failing.
    #[serde(default, borrow, deserialize_with = "deserialize_first_choice")]
    choices: Option<SseChoice<'a>>,
}

#[derive(Deserialize)]
struct SseUsageEvent {
    usage: Option<SseUsage>,
}

#[derive(Deserialize)]
struct SseUsage {
    completion_tokens: Option<u64>,
}

/// Extracts `usage.completion_tokens` from the final SSE chunk when the server reports it
/// (requested via `stream_options.include_usage`). Fast-path skips lines without `"usage"`.
#[inline]
pub fn parse_sse_completion_tokens(line: &str) -> Option<u64> {
    let payload = line.trim().strip_prefix("data:")?.trim();
    if payload.is_empty() || payload == "[DONE]" || !payload.contains("\"usage\"") {
        return None;
    }
    let ev: SseUsageEvent = serde_json::from_str(payload).ok()?;
    ev.usage.and_then(|u| u.completion_tokens)
}

#[derive(Deserialize)]
struct SseChoice<'a> {
    #[serde(borrow)]
    delta: SseDelta<'a>,
}

#[derive(Deserialize)]
struct SseDelta<'a> {
    #[serde(borrow)]
    content: Option<Cow<'a, str>>,
}

fn deserialize_first_choice<'de, D>(deserializer: D) -> Result<Option<SseChoice<'de>>, D::Error>
where
    D: Deserializer<'de>,
{
    struct FirstChoiceVisitor;
    impl<'de> Visitor<'de> for FirstChoiceVisitor {
        type Value = Option<SseChoice<'de>>;

        fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
            formatter.write_str("a sequence of SSE choices")
        }

        fn visit_seq<A>(self, mut seq: A) -> Result<Self::Value, A::Error>
        where
            A: SeqAccess<'de>,
        {
            let first = seq.next_element::<SseChoice<'de>>()?;
            while seq.next_element::<IgnoredAny>()?.is_some() {}
            Ok(first)
        }
    }
    deserializer.deserialize_seq(FirstChoiceVisitor)
}

#[derive(Serialize)]
struct ChatReq<'a> {
    model: &'a str,
    stream: bool,
    stream_options: StreamOptions,
    temperature: f32,
    max_tokens: u32,
    messages: [ChatMsg<'a>; 1],
}

#[derive(Serialize)]
struct StreamOptions {
    include_usage: bool,
}

#[derive(Serialize)]
struct ChatMsg<'a> {
    role: &'static str,
    content: &'a str,
}

/// Parse a single SSE `data: {...}` line with zero Value tree and zero Vec allocation.
#[inline]
pub fn parse_sse_delta<'a>(line: &'a str) -> Option<Cow<'a, str>> {
    let payload = line.trim().strip_prefix("data:")?.trim();
    if payload.is_empty() || payload == "[DONE]" {
        return None;
    }
    let chunk: SseChunk<'a> = serde_json::from_str(payload).ok()?;
    chunk.choices?.delta.content
}

/// Zero-Value, reusable-buffer, cancellable OpenAI-compatible SSE streaming measurer.
pub fn infer_openai_sse_with_scratch(
    scratch: &mut SseScratch,
    model_name: &str,
    prompt: &str,
    cancel_flag: Option<&AtomicBool>,
) -> Result<SseMetrics, String> {
    if cancel_flag.map_or(false, |f| f.load(Ordering::Acquire)) {
        return Err("RUN_CANCELLED".into());
    }
    // Defense in depth: never put a Bearer token on plaintext http:// to a non-loopback host.
    if scratch.auth_header.is_some() && netguard::is_insecure_remote_http(&scratch.url) {
        return Err("Refusing to send an API key over insecure http:// to a non-loopback host — use https://".into());
    }
    let body = ChatReq {
        model: model_name,
        stream: true,
        stream_options: StreamOptions { include_usage: true },
        temperature: 0.0,
        max_tokens: 128,
        messages: [ChatMsg {
            role: "user",
            content: prompt,
        }],
    };

    scratch.body_buf.clear();
    serde_json::to_writer(&mut scratch.body_buf, &body).map_err(|e| e.to_string())?;

    let start = Instant::now();
    let mut req = shared_http_agent()
        .post(&scratch.url)
        .set("Content-Type", "application/json");
    if let Some(ref auth) = scratch.auth_header {
        req = req.set("Authorization", auth);
    }

    let resp = req
        .send_bytes(&scratch.body_buf)
        .map_err(|e| format!("SSE request failed ({}): {e}", scratch.url))?;

    let mut reader = BufReader::with_capacity(8 * 1024, resp.into_reader());
    let mut content = String::with_capacity(256);
    let mut ttft_ms: Option<f64> = None;
    let mut chunks: usize = 0;
    let mut usage_completion_tokens: Option<u64> = None;

    loop {
        if cancel_flag.map_or(false, |f| f.load(Ordering::Acquire)) {
            return Err("RUN_CANCELLED".into());
        }
        scratch.line_buf.clear();
        let n = reader
            .read_line(&mut scratch.line_buf)
            .map_err(|e| format!("SSE stream read error: {e}"))?;
        if n == 0 {
            break;
        }
        if let Some(delta) = parse_sse_delta(&scratch.line_buf) {
            if ttft_ms.is_none() {
                ttft_ms = Some(start.elapsed().as_secs_f64() * 1000.0);
            }
            content.push_str(&delta);
            chunks += 1;
        }
        if let Some(ct) = parse_sse_completion_tokens(&scratch.line_buf) {
            usage_completion_tokens = Some(ct);
        }
    }

    let total_ms = start.elapsed().as_secs_f64() * 1000.0;
    let ttft = ttft_ms.unwrap_or(total_ms);
    let gen_ms = total_ms - ttft;
    // Server-reported completion_tokens is preferred over the chunk count; a stream with fewer
    // than 2 chunks or a < 5 ms decode window is reported as unmeasured (None), never as 1000 tok/s.
    let tps = compute_decode_tps(chunks, gen_ms, usage_completion_tokens);

    Ok(SseMetrics {
        content,
        ttft_ms: ttft,
        total_ms,
        token_chunks: chunks,
        tps,
    })
}

/// Convenience wrapper for single-shot SSE inference.
#[allow(dead_code)]
pub fn infer_openai_sse(
    endpoint_url: &str,
    api_key: Option<&str>,
    model_name: &str,
    prompt: &str,
) -> Result<SseMetrics, String> {
    let mut scratch = SseScratch::new(endpoint_url, api_key);
    infer_openai_sse_with_scratch(&mut scratch, model_name, prompt, None)
}

/// Stack-allocated salted LoRA commitment (zero heap concat).
#[inline]
fn commit_lora_digest(digest: &[u8; 32]) -> String {
    const PREFIX: &[u8; 15] = b"nohalf-lora-v1:";
    let mut buf = [0u8; 47];
    buf[..15].copy_from_slice(PREFIX);
    buf[15..].copy_from_slice(digest);
    hex_encode_32(&sha256_bytes(&buf))
}

/// Normalizes an answer down to a comparable token stream (lowercase, punctuation-trimmed tokens).
fn normalize_answer(s: &str) -> String {
    s.trim()
        .trim_matches(|c: char| matches!(c, '"' | '\'' | '`' | '*' | '.' | ',' | ':' | ';' | '!' | '?' | ' ' | '\n' | '\r' | '\t'))
        .to_lowercase()
}

/// Splits an answer into tokens. Word characters plus in-word `.`, `-`, `_` stay together so
/// "3.14" and "X-Content-Type-Options" remain single tokens; leading/trailing punctuation is trimmed.
fn tokenize_answer(s: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut cur = String::new();
    for ch in s.chars() {
        if ch.is_alphanumeric() || ch == '.' || ch == '-' || ch == '_' {
            cur.push(ch);
        } else if !cur.is_empty() {
            tokens.push(cur.clone());
            cur.clear();
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    tokens
        .into_iter()
        .map(|t| t.trim_matches(|c: char| c == '.' || c == '-').to_lowercase())
        .filter(|t| !t.is_empty())
        .collect()
}

/// English/Korean negation cues used to reject an expected token that the answer negates
/// (e.g. "not 410, it is 0" or "기역이 아니라 니은입니다").
const NEGATION_TOKENS: &[&str] = &[
    "not", "no", "never", "isnt", "arent", "wasnt", "werent", "doesnt", "dont", "cant",
    "cannot", "couldnt", "wouldnt", "shouldnt", "wrong", "incorrect", "instead", "rather",
];

fn is_negation_token(tok: &str) -> bool {
    NEGATION_TOKENS.contains(&tok)
        || tok.starts_with("아니")
        || tok.starts_with("않")
        || tok.starts_with("틀리")
        || tok.starts_with("틀린")
        || tok.starts_with("말고")
        || tok.starts_with("대신")
}

/// True when the token span `[start, end)` is negated by nearby context.
fn context_negates(tokens: &[String], start: usize, end: usize) -> bool {
    // Look back up to 2 tokens: "not X", "is not X", "not the X".
    let look_back = start.min(2);
    for k in 1..=look_back {
        let t = &tokens[start - k];
        if is_negation_token(t) {
            return true;
        }
    }
    // Contraction tail: "isn 't' X" tokenizes to [.., "isn", "t", X].
    if start >= 2 && tokens[start - 1] == "t" {
        if matches!(tokens[start - 2].as_str(), "isn" | "aren" | "wasn" | "weren" | "don" | "doesn" | "didn" | "can" | "couldn" | "wouldn" | "shouldn") {
            return true;
        }
    }
    // Look after the match: "X is not/wrong", "기역이 아니라", "기역 이 아니라".
    if end < tokens.len() {
        let next = &tokens[end];
        if next.starts_with("아니") || next.starts_with("않") {
            return true;
        }
        if end + 1 < tokens.len() {
            let after = &tokens[end + 1];
            let copula = matches!(next.as_str(), "is" | "are" | "was" | "were" | "be")
                || next.ends_with("입니다")
                || next == "이다";
            if copula && is_negation_token(after) {
                return true;
            }
            let ko_particle = matches!(next.as_str(), "이" | "가" | "은" | "는");
            if ko_particle && (after.starts_with("아니") || after.starts_with("않")) {
                return true;
            }
            // Self-correction: "410? No, it is 999." (but not "410, no doubt").
            if next == "no" && matches!(after.as_str(), "it" | "that" | "this" | "the") {
                return true;
            }
        }
    }
    false
}

/// Token-boundary answer matcher (replaces naive substring search).
/// - "W" matches "The symbol is W." but NOT "Wrong" / "answer".
/// - "Yes" matches "Yes, ..." (first token or exact) but NOT "Yesterday" / "No. Yes is wrong.".
/// - "12" matches "12" but NOT "120"; "3" does NOT match "3.14".
/// - "X-Content-Type-Options", "pwd", "기역" match as whole tokens.
/// - An empty expected answer never matches (it used to return `true` for everything).
/// - Negated mentions are rejected: "not 410, it is 0" / "기역이 아니라 니은입니다" do not count.
pub fn score_answer(content: &str, expected: &str) -> bool {
    let exp = normalize_answer(expected);
    if exp.is_empty() {
        return false;
    }
    let c_norm = normalize_answer(content);
    if c_norm.is_empty() {
        return false;
    }
    if c_norm == exp {
        return true;
    }
    let tokens = tokenize_answer(content);
    if tokens.is_empty() {
        return false;
    }
    // Yes/No must be the leading token to avoid "No. Yes is wrong." false positives.
    if exp == "yes" || exp == "no" {
        return tokens[0] == exp;
    }
    let exp_num = exp.parse::<f64>().ok();
    let exp_tokens = tokenize_answer(expected);

    // Whole-token (and numeric-equivalent) candidates must not be negated.
    for (i, tok) in tokens.iter().enumerate() {
        let whole = tok == &exp;
        let numeric = exp_num
            .and_then(|e| tok.parse::<f64>().ok().map(|v| (v - e).abs() < 1e-9))
            .unwrap_or(false);
        if (whole || numeric) && !context_negates(&tokens, i, i + 1) {
            return true;
        }
    }
    // Multi-token expected answers (e.g. "X-Content-Type-Options" stays one token, phrases span several).
    if exp_tokens.len() > 1 && tokens.len() >= exp_tokens.len() {
        for i in 0..=tokens.len() - exp_tokens.len() {
            if tokens[i..i + exp_tokens.len()] == exp_tokens[..]
                && !context_negates(&tokens, i, i + exp_tokens.len())
            {
                return true;
            }
        }
    }
    // Agglutinative non-ASCII answers (Korean particles: "기역입니다" starts with "기역"):
    // allow a token that *starts with* the expected word unless the token or its context negates it.
    if !exp.is_ascii() {
        let exp_chars = exp.chars().count();
        for (i, tok) in tokens.iter().enumerate() {
            if tok.starts_with(&exp) {
                let rest: String = tok.chars().skip(exp_chars).collect();
                if rest.starts_with("아니") || rest.starts_with("않") || rest.starts_with("틀리") || rest.starts_with("말고") {
                    continue;
                }
                if !context_negates(&tokens, i, i + 1) {
                    return true;
                }
            }
        }
    }
    false
}

/// Builds the canonical receipt string hashed into `receipt_hash` (seal & verify share this).
///
/// Format v2: `v2|` followed by 12 length-prefixed UTF-8 fields `<byte_len>:<value>|`.
/// The old `v1` pipe-joined form was ambiguous: a `|` inside `model_name` could shift field
/// boundaries (`model="a|b", dataset="c"` collided with `model="a", dataset="b|c"`).
/// Length prefixes make the encoding injective. `ui/index.html` → `canonicalReceiptString()`
/// and `.github/workflows/check.yml` implement the identical rule.
#[allow(clippy::too_many_arguments)]
fn canonical_receipt_string(
    timestamp_utc: &str,
    model_name: &str,
    dataset_id: &str,
    dataset_sha256: &str,
    model_sha: Option<&str>,
    lora_commit: Option<&str>,
    merkle_root: &str,
    score_pct: f64,
    avg_tps: Option<f64>,
    avg_ttft_ms: Option<f64>,
    sample_count: usize,
    metric_mode: &str,
) -> String {
    let ttft = match avg_ttft_ms {
        Some(v) => format!("{:.1}", v),
        None => "-".to_string(),
    };
    let tps = match avg_tps {
        Some(v) => format!("{:.1}", v),
        None => "-".to_string(),
    };
    let score = format!("{:.1}", score_pct);
    let count = sample_count.to_string();
    let mode = if metric_mode.trim().is_empty() { "sse_decode" } else { metric_mode };
    let fields: [&str; 12] = [
        timestamp_utc,
        model_name,
        dataset_id,
        dataset_sha256,
        model_sha.unwrap_or("-"),
        lora_commit.unwrap_or("-"),
        merkle_root,
        &score,
        &tps,
        &ttft,
        &count,
        mode,
    ];
    let mut out = String::with_capacity(256);
    out.push_str("v2|");
    for f in fields {
        out.push_str(&f.len().to_string());
        out.push(':');
        out.push_str(f);
        out.push('|');
    }
    out
}

/// Executes prompts with optional atomic checkpointing and resume support.
/// Resumed runs produce the exact same cryptographic Merkle root as uninterrupted runs.
pub fn execute_and_seal_resumable<F>(
    req: RunRequest,
    checkpoint_path: Option<&Path>,
    cancel_flag: Option<&AtomicBool>,
    mut infer_fn: F,
) -> Result<PublicReceipt, String>
where
    F: FnMut(&str) -> Result<SseMetrics, String>,
{
    if req.prompts.is_empty() {
        return Err("Prompt list is empty".into());
    }

    let model_sha = match req.model_file_path.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() => {
            let digest = sha256_file_zero_copy(p).map_err(|e| format!("Model hash failed: {e}"))?;
            Some(hex_encode_32(&digest))
        }
        _ => None,
    };

    let lora_commitment = match req.lora_file_path.as_deref().map(str::trim) {
        Some(p) if !p.is_empty() => {
            let digest = sha256_file_zero_copy(p).map_err(|e| format!("LoRA hash failed: {e}"))?;
            Some(commit_lora_digest(&digest))
        }
        _ => None,
    };

    let run_key = compute_run_key(&req, model_sha.as_deref(), lora_commitment.as_deref());
    let mut completed: Vec<CompletedPrompt> = Vec::with_capacity(req.prompts.len());

    // Restore matching checkpoint only if resume=true and exact model/dataset/weight fingerprint matches
    if req.resume {
        if let Some(cp_path) = checkpoint_path {
            if let Some(existing) = load_checkpoint(cp_path) {
                if existing.run_key == run_key && existing.total_prompts == req.prompts.len() {
                    let valid_prefix = existing
                        .completed
                        .iter()
                        .zip(req.prompts.iter())
                        .all(|(c, p)| c.id == p.id);
                    if valid_prefix {
                        completed = existing.completed;
                    }
                }
            }
        }
    }

    let mut leaf_buf = String::with_capacity(256);
    let start_idx = completed.len();

    for item in &req.prompts[start_idx..] {
        if cancel_flag.map_or(false, |f| f.load(Ordering::Acquire)) {
            if let (Some(cp_path), false) = (checkpoint_path, completed.is_empty()) {
                save_checkpoint_atomic(
                    cp_path,
                    &RunCheckpoint {
                        schema_version: 1,
                        run_key: run_key.clone(),
                        model_name: req.model_name.clone(),
                        dataset_id: req.dataset_id.clone(),
                        dataset_sha256: req.dataset_sha256.clone(),
                        total_prompts: req.prompts.len(),
                        updated_utc: utc_iso8601_now(),
                        completed,
                    },
                );
            }
            return Err("RUN_CANCELLED".into());
        }

        let m = match infer_fn(&item.prompt) {
            Ok(v) => v,
            Err(e) => {
                if let (Some(cp_path), false) = (checkpoint_path, completed.is_empty()) {
                    save_checkpoint_atomic(
                        cp_path,
                        &RunCheckpoint {
                            schema_version: 1,
                            run_key: run_key.clone(),
                            model_name: req.model_name.clone(),
                            dataset_id: req.dataset_id.clone(),
                            dataset_sha256: req.dataset_sha256.clone(),
                            total_prompts: req.prompts.len(),
                            updated_utc: utc_iso8601_now(),
                            completed,
                        },
                    );
                }
                return Err(e);
            }
        };

        let hit = score_answer(&m.content, &item.expected);
        leaf_buf.clear();
        leaf_buf.push_str(&item.id);
        leaf_buf.push('|');
        leaf_buf.push_str(&m.content);
        let leaf_digest = sha256_bytes(leaf_buf.as_bytes());

        completed.push(CompletedPrompt {
            id: item.id.clone(),
            leaf_digest,
            hit,
            tps: m.tps,
            ttft_ms: m.ttft_ms,
        });

        // Persist lightweight checkpoint between prompts (never while streaming tokens)
        if let Some(cp_path) = checkpoint_path {
            if completed.len() < req.prompts.len() {
                save_checkpoint_atomic(
                    cp_path,
                    &RunCheckpoint {
                        schema_version: 1,
                        run_key: run_key.clone(),
                        model_name: req.model_name.clone(),
                        dataset_id: req.dataset_id.clone(),
                        dataset_sha256: req.dataset_sha256.clone(),
                        total_prompts: req.prompts.len(),
                        updated_utc: utc_iso8601_now(),
                        completed: completed.clone(),
                    },
                );
            }
        }
    }

    if let Some(cp_path) = checkpoint_path {
        clear_checkpoint(cp_path);
    }

    let mut leaves: Vec<[u8; 32]> = Vec::with_capacity(completed.len());
    let mut hits = 0usize;
    let mut sum_tps = 0.0f64;
    let mut tps_samples = 0usize;
    let mut sum_ttft = 0.0f64;
    for c in &completed {
        if c.hit {
            hits += 1;
        }
        // Only prompts with a measurable decode interval contribute to the average rate.
        if let Some(v) = c.tps {
            sum_tps += v;
            tps_samples += 1;
        }
        sum_ttft += c.ttft_ms;
        leaves.push(c.leaf_digest);
    }

    let n = req.prompts.len() as f64;
    let score_pct = ((hits as f64) / n * 1000.0).round() / 10.0;
    let avg_tps = if tps_samples > 0 {
        Some((sum_tps / tps_samples as f64 * 10.0).round() / 10.0)
    } else {
        None
    };
    let avg_ttft_ms = Some((sum_ttft / n * 10.0).round() / 10.0);
    let merkle_root = hex_encode_32(&compute_merkle_root(&leaves));
    let timestamp_utc = utc_iso8601_now();
    let metric_mode = "sse_decode";

    let canonical = canonical_receipt_string(
        &timestamp_utc,
        &req.model_name,
        &req.dataset_id,
        &req.dataset_sha256,
        model_sha.as_deref(),
        lora_commitment.as_deref(),
        &merkle_root,
        score_pct,
        avg_tps,
        avg_ttft_ms,
        req.prompts.len(),
        metric_mode,
    );
    let receipt_hash = hex_encode_32(&sha256_bytes(canonical.as_bytes()));

    Ok(PublicReceipt {
        receipt_version: 2,
        timestamp_utc,
        model_name: req.model_name,
        dataset_id: req.dataset_id,
        dataset_sha256: req.dataset_sha256,
        model_sha256: model_sha,
        lora_commitment,
        merkle_root,
        score_pct,
        avg_tps,
        avg_ttft_ms,
        sample_count: req.prompts.len(),
        metric_mode: metric_mode.to_string(),
        receipt_hash,
    })
}

#[allow(dead_code)]
pub fn execute_and_seal<F>(req: RunRequest, infer_fn: F) -> Result<PublicReceipt, String>
where
    F: FnMut(&str) -> Result<SseMetrics, String>,
{
    execute_and_seal_resumable(req, None, None, infer_fn)
}

pub fn verify_receipt(target: &PublicReceipt, lora_path: Option<&Path>) -> Result<bool, String> {
    if let (Some(expected_commit), Some(path)) = (target.lora_commitment.as_deref(), lora_path) {
        let digest = sha256_file_zero_copy(path).map_err(|e| format!("LoRA verify failed: {e}"))?;
        if commit_lora_digest(&digest) != expected_commit {
            return Ok(false);
        }
    }
    let canonical = canonical_receipt_string(
        &target.timestamp_utc,
        &target.model_name,
        &target.dataset_id,
        &target.dataset_sha256,
        target.model_sha256.as_deref(),
        target.lora_commitment.as_deref(),
        &target.merkle_root,
        target.score_pct,
        target.avg_tps,
        target.avg_ttft_ms,
        target.sample_count,
        &target.metric_mode,
    );
    Ok(hex_encode_32(&sha256_bytes(canonical.as_bytes())) == target.receipt_hash)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_sse_delta() {
        let line = r#"data: {"choices":[{"delta":{"content":"42"}}]}"#;
        assert_eq!(parse_sse_delta(line).as_deref(), Some("42"));
        let multi = r#"data: {"choices":[{"delta":{"content":"ok"}},{"delta":{"content":"ignored"}}]}"#;
        assert_eq!(parse_sse_delta(multi).as_deref(), Some("ok"));
        assert_eq!(parse_sse_delta("data: [DONE]"), None);
        assert_eq!(parse_sse_delta(": keep-alive"), None);
        // usage-only chunk (no choices) and empty choices array must parse without error and yield None
        assert_eq!(parse_sse_delta(r#"data: {"usage":{"prompt_tokens":3,"completion_tokens":2}}"#), None);
        assert_eq!(parse_sse_delta(r#"data: {"choices":[]}"#), None);
        // usage.completion_tokens extraction
        assert_eq!(parse_sse_completion_tokens(r#"data: {"usage":{"prompt_tokens":3,"completion_tokens":2}}"#), Some(2));
        assert_eq!(parse_sse_completion_tokens(line), None);
        assert_eq!(parse_sse_completion_tokens("data: [DONE]"), None);
    }

    #[test]
    fn test_decode_tps_single_chunk_returns_none() {
        // Regression: a one-chunk answer used to divide 1 by a 1 ms floor → 1000.0 tok/s.
        assert_eq!(compute_decode_tps(1, 0.0, None), None);
        assert_eq!(compute_decode_tps(1, 0.0, Some(1)), None);
        assert_eq!(compute_decode_tps(3, 1.0, Some(10)), None);
        assert_eq!(compute_decode_tps(2, 4.9, None), None);
        // Measurable decode windows:
        assert_eq!(compute_decode_tps(5, 100.0, None), Some(50.0));
        // server usage.completion_tokens is preferred over the chunk count
        assert_eq!(compute_decode_tps(3, 100.0, Some(10)), Some(100.0));
        assert_eq!(compute_decode_tps(2, 5.0, Some(2)), Some(400.0));
    }

    #[test]
    fn test_score_answer_word_boundaries() {
        // Short symbol answers must not match substrings of unrelated words.
        assert!(!score_answer("Wrong", "W"));
        assert!(!score_answer("answer", "W"));
        assert!(score_answer("W", "W"));
        assert!(score_answer("The chemical symbol for Tungsten is W.", "W"));
        assert!(!score_answer("Yesterday", "Yes"));
        assert!(score_answer("Yes, all Bloops are Lazzies.", "Yes"));
        assert!(!score_answer("No. Yes is wrong.", "Yes"));
        assert!(!score_answer("120", "12"));
        assert!(score_answer("12", "12"));
        assert!(score_answer("12.0", "12"));
        assert!(!score_answer("3.14", "3"));
        assert!(score_answer("3", "3"));
        assert!(score_answer("410", "410"));
        assert!(!score_answer("4100", "410"));
        assert!(score_answer("The command is `pwd`.", "pwd"));
        assert!(score_answer("The header is X-Content-Type-Options.", "X-Content-Type-Options"));
        assert!(score_answer("기역", "기역"));
        assert!(!score_answer("니은", "기역"));
        assert!(!score_answer("Ohms", "Ohm"));
        assert!(score_answer("ohm", "Ohm"));
        // Agglutinative Korean answers still match when not negated.
        assert!(score_answer("정답은 기역입니다.", "기역"));
        assert!(score_answer("기역이 정답입니다", "기역"));
    }

    #[test]
    fn test_score_answer_rejects_empty_and_negated_answers() {
        // Empty expected value must never pass every answer.
        assert!(!score_answer("anything", ""));
        assert!(!score_answer("", ""));
        assert!(!score_answer("", "410"));
        // Negated mentions of the expected value are not correct answers.
        assert!(!score_answer("not 410, it is 0", "410"));
        assert!(!score_answer("It is not 410, the answer is 999", "410"));
        assert!(!score_answer("410 is not the answer", "410"));
        assert!(!score_answer("The answer isn't 410", "410"));
        assert!(!score_answer("It is 410? No, it is 999", "410"));
        assert!(!score_answer("기역이 아니라 니은입니다", "기역"));
        assert!(!score_answer("기역 이 아니라 니은입니다", "기역"));
        assert!(!score_answer("아니요, 기역이 아닙니다", "기역"));
        // Correct answers that also mention a rejected alternative still pass.
        assert!(score_answer("The answer is 410, not 999.", "410"));
        assert!(score_answer("410 is correct", "410"));
        assert!(score_answer("정답은 기역입니다, 니은이 아닙니다.", "기역"));
    }

    #[test]
    fn test_canonical_receipt_string_length_prefix_prevents_pipe_collision() {
        let merkle = "a".repeat(64);
        let a = canonical_receipt_string(
            "2026-12-23T04:00:00Z", "a|b", "c", "abc123", None, None, &merkle,
            80.0, Some(123.4), Some(55.5), 10, "sse_decode",
        );
        let b = canonical_receipt_string(
            "2026-12-23T04:00:00Z", "a", "b|c", "abc123", None, None, &merkle,
            80.0, Some(123.4), Some(55.5), 10, "sse_decode",
        );
        assert_ne!(a, b, "pipe inside a field must not shift field boundaries");
        assert!(a.starts_with("v2|"));
        // Length prefixes use UTF-8 byte length ("모델" = 6 bytes, not 2 chars).
        let c = canonical_receipt_string(
            "2026-12-23T04:00:00Z", "모델|a", "sample_eval", "abc123", None, None, &merkle,
            80.0, None, None, 10, "sse_decode",
        );
        assert!(c.contains("|8:모델|a|"), "{}", c);
        assert!(c.contains("|1:-|1:-|"), "unmeasured tps/ttft encode as '-'");
    }

    #[test]
    fn test_tampered_receipt_fails_verify() {
        let req = RunRequest {
            endpoint_url: "http://127.0.0.1:8080/v1".into(),
            api_key: None,
            model_name: "local-test".into(),
            dataset_id: "sample_eval".into(),
            dataset_sha256: "abc123".into(),
            model_file_path: None,
            lora_file_path: None,
            prompts: vec![EvalPrompt { id: "q1".into(), prompt: "2+2?".into(), expected: "4".into() }],
            resume: false,
        };
        let mut receipt = execute_and_seal(req, |_| {
            Ok(SseMetrics { content: "4".into(), ttft_ms: 25.0, total_ms: 50.0, token_chunks: 2, tps: Some(80.0) })
        })
        .unwrap();
        assert_eq!(receipt.receipt_version, 2);
        assert_eq!(receipt.metric_mode, "sse_decode");
        assert_eq!(receipt.avg_ttft_ms, Some(25.0));
        assert_eq!(receipt.avg_tps, Some(80.0));
        assert!(verify_receipt(&receipt, None).unwrap());
        receipt.score_pct = 0.0;
        assert!(!verify_receipt(&receipt, None).unwrap());
    }

    #[test]
    fn test_unmeasured_tps_serializes_null_and_verifies() {
        let req = RunRequest {
            endpoint_url: "http://127.0.0.1:8080/v1".into(),
            api_key: None,
            model_name: "local-test".into(),
            dataset_id: "sample_eval".into(),
            dataset_sha256: "abc123".into(),
            model_file_path: None,
            lora_file_path: None,
            prompts: vec![EvalPrompt { id: "q1".into(), prompt: "2+2?".into(), expected: "4".into() }],
            resume: false,
        };
        let receipt = execute_and_seal(req, |_| {
            Ok(SseMetrics { content: "4".into(), ttft_ms: 12.0, total_ms: 12.0, token_chunks: 1, tps: None })
        })
        .unwrap();
        assert_eq!(receipt.avg_tps, None);
        let json = serde_json::to_string(&receipt).unwrap();
        assert!(json.contains("\"avg_tps\":null"), "{json}");
        assert!(verify_receipt(&receipt, None).unwrap());
    }

    #[test]
    fn test_execute_and_verify_receipt() {
        let req = RunRequest {
            endpoint_url: "http://127.0.0.1:8080/v1".into(),
            api_key: None,
            model_name: "local-test".into(),
            dataset_id: "sample_eval".into(),
            dataset_sha256: "abc123".into(),
            model_file_path: None,
            lora_file_path: None,
            prompts: vec![EvalPrompt {
                id: "q1".into(),
                prompt: "2+2?".into(),
                expected: "4".into(),
            }],
            resume: false,
        };
        let receipt = execute_and_seal(req, |_| {
            Ok(SseMetrics {
                content: "4".into(),
                ttft_ms: 25.0,
                total_ms: 50.0,
                token_chunks: 2,
                tps: Some(80.0),
            })
        })
        .unwrap();
        assert_eq!(receipt.score_pct, 100.0);
        assert!(verify_receipt(&receipt, None).unwrap());
    }

    #[test]
    fn test_checkpoint_pause_and_resume_identical_merkle() {
        let cp_path = std::env::temp_dir().join("nohalf_bench_test_cp.json");
        clear_checkpoint(&cp_path);

        let prompts = vec![
            EvalPrompt { id: "q1".into(), prompt: "2+2?".into(), expected: "4".into() },
            EvalPrompt { id: "q2".into(), prompt: "3+3?".into(), expected: "6".into() },
        ];
        let base_req = RunRequest {
            endpoint_url: "http://127.0.0.1:8080/v1".into(),
            api_key: None,
            model_name: "local-test".into(),
            dataset_id: "sample_eval".into(),
            dataset_sha256: "abc123".into(),
            model_file_path: None,
            lora_file_path: None,
            prompts: prompts.clone(),
            resume: false,
        };

        // Uninterrupted baseline run
        let full = execute_and_seal(base_req.clone(), |p| {
            let ans = if p.contains("2+2") { "4" } else { "6" };
            Ok(SseMetrics { content: ans.into(), ttft_ms: 20.0, total_ms: 40.0, token_chunks: 2, tps: Some(100.0) })
        }).unwrap();

        // Interrupted after prompt 1
        let cancel = AtomicBool::new(false);
        let mut calls = 0usize;
        let err = execute_and_seal_resumable(base_req.clone(), Some(&cp_path), Some(&cancel), |p| {
            calls += 1;
            if calls == 1 {
                cancel.store(true, Ordering::Release);
            }
            let ans = if p.contains("2+2") { "4" } else { "6" };
            Ok(SseMetrics { content: ans.into(), ttft_ms: 20.0, total_ms: 40.0, token_chunks: 2, tps: Some(100.0) })
        }).unwrap_err();
        assert_eq!(err, "RUN_CANCELLED");
        let saved = load_checkpoint(&cp_path).expect("checkpoint should exist");
        assert_eq!(saved.completed.len(), 1);

        // Resume from prompt 2
        let mut resume_req = base_req;
        resume_req.resume = true;
        cancel.store(false, Ordering::Release);
        let mut resumed_calls = 0usize;
        let resumed = execute_and_seal_resumable(resume_req, Some(&cp_path), Some(&cancel), |p| {
            resumed_calls += 1;
            let ans = if p.contains("2+2") { "4" } else { "6" };
            Ok(SseMetrics { content: ans.into(), ttft_ms: 20.0, total_ms: 40.0, token_chunks: 2, tps: Some(100.0) })
        }).unwrap();

        assert_eq!(resumed_calls, 1, "should only run remaining prompt");
        assert_eq!(resumed.merkle_root, full.merkle_root, "resumed Merkle root must match full run");
        assert!(verify_receipt(&resumed, None).unwrap());
        assert!(load_checkpoint(&cp_path).is_none(), "checkpoint should clear after completion");
    }
}
