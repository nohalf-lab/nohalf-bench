# NOHALF BENCH

**Ultra-lightweight, zero-interference, cryptographically verifiable local LLM benchmark scorecard.**  
Built with **Rust (Tauri v2)** and a **single self-contained HTML/Canvas UI** — zero Python, zero Node.js, zero Electron, zero telemetry.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

Created and maintained by **[NoHalf Lab](https://github.com/nohalf-lab)** · [minepick.kr](https://minepick.kr) · [MIT License](./LICENSE)

[![CI](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml)
[![Screenshots](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)
![UI Languages](https://img.shields.io/badge/UI-5%20full%20%2B%205%20core%20languages-blueviolet.svg)
![Version](https://img.shields.io/badge/version-v0.1.0-lightgrey.svg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust + Tauri v2](https://img.shields.io/badge/Stack-Rust%20%2B%20Tauri%20v2-orange.svg)](./src-tauri/Cargo.toml)
[![Offline First](https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Zero%20Telemetry-brightgreen.svg)](./SECURITY.md)

![NOHALF BENCH — stage screen](docs/assets/01-stage-ko.png)

---

## Screenshots & Demo

Real pixel captures of `ui/index.html` are produced by GitHub Actions (`ubuntu-latest`, headless Chromium via Playwright) in [`.github/workflows/screenshots.yml`](./.github/workflows/screenshots.yml), uploaded as the `nohalf-bench-screenshots` artifact, and stored in [`docs/assets/`](./docs/assets/) (auto-committed by the workflow). No synthetic or composite images are stored in this repository.

| File | Shows |
| :--- | :--- |
| `docs/assets/01-stage-ko.png` | Landing stage screen (Korean) — import a local model file or connect an inference server |
| `docs/assets/01-stage-en.png` | Landing stage screen (English) |
| `docs/assets/02-baselines-scatter.png` | 34-model AA v5.1 baseline catalog — Value (scatter) view |
| `docs/assets/03-baselines-bar.png` | 34-model baseline catalog — Bar view |
| `docs/assets/04-baselines-rank.png` | 34-model baseline catalog — Rank view |
| `docs/assets/05-verify-modal.png` | Verify Receipt Hash dialog (SHA-256 receipt integrity check) |
| `docs/assets/demo.gif` | Smooth walkthrough recorded from the same real browser session (via `ffmpeg`) |

![Stage screen (Korean)](docs/assets/01-stage-ko.png)
![Stage screen (English)](docs/assets/01-stage-en.png)
![34-model AA v5.1 baselines — scatter (Value) view](docs/assets/02-baselines-scatter.png)
![34-model AA v5.1 baselines — bar view](docs/assets/03-baselines-bar.png)
![34-model AA v5.1 baselines — rank view](docs/assets/04-baselines-rank.png)
![Verify Receipt Hash dialog](docs/assets/05-verify-modal.png)

**Demo (real browser recording → GIF):**

![NOHALF BENCH demo GIF](docs/assets/demo.gif)

---

## Why NOHALF BENCH?

Running local LLM benchmarks today usually means installing gigabytes of Python/PyTorch dependencies, fighting noisy background UI overhead that skews tok/s, and sharing unverified screenshots nobody trusts.

**NOHALF BENCH** fixes all three in one tiny native app:

| Feature | Traditional Python Eval (`lm-eval` etc.) | Web Leaderboards | **NOHALF BENCH** |
| :--- | :---: | :---: | :---: |
| **Runtime Footprint** | Multi-GB Python / Conda / CUDA stack | Cloud-only | **Single Rust binary + single-file HTML UI (~333 KiB)** |
| **Measurement Interference** | Manual terminal scripts | N/A | **Zero-Interference Quiet Mode** (freezes CSS animations, skips canvas redraws, suppresses settings writes during a run) |
| **Proof of Real Run** | Plain text logs (easy to edit) | Closed APIs | **SHA-256 Merkle Receipt** (canonical `PublicReceipt`, verifiable offline) |
| **Local Server Support** | Manual CLI flags per engine | None | **6 Engine Presets + Parallel Local Port Scan + Custom Model ID / API Key** |
| **Instant Context** | Raw numbers only | No local models | **34-Model Baseline Catalog — 30 scored / 34 cataloged** (17 Cloud + 17 Open; 4 local models unscored) |
| **Shareable Output** | Terminal screenshots | Web links | **1x / 2x / 3x Verified PNG Card + HuggingFace Markdown** |

---

## Quick Usage (3 Steps)

**Step 1 — Run it.** Desktop app (Rust): `cargo tauri build` in `src-tauri` on Windows (WebView2), macOS (WKWebView, Apple Silicon + Intel) or Linux (WebKitGTK 4.1). Release builds for all three OSes are produced by [`.github/workflows/release.yml`](./.github/workflows/release.yml) on `v*` tags (draft releases until published). Zero-install option: open `ui/index.html` directly in any modern browser (Chrome / Edge / Firefox / Safari).

**Step 2 — Add a model.** Drag & drop a `.gguf` file (also `.safetensors`, `.onnx`, `.bin`) onto the stage screen, or pick one of the 6 local server presets (Ollama `:11434`, LM Studio `:1234`, llama.cpp/MLX `:8080`, vLLM/SGLang `:8000`, Tabby/WebUI `:5000`, KoboldCpp `:5001`) and press **Connect** — or enter any OpenAI-compatible endpoint with an optional Bearer API key.

**Step 3 — Measure & verify.** Press **Start measuring now** → the app runs the bundled `NOHALF Sample Eval · 10 prompts` set (SHA-256 pinned `data/sample_eval.json`) → you get a score, tok/s and a SHA-256 Merkle receipt. Open the sidebar → **Verify Receipt Hash** to check a `PublicReceipt` JSON offline, or **Save Receipt JSON** to export it for `community-runs/`. Unmeasured values stay `null` — nothing is ever fabricated.

---

## Verification Status

Executed locally on the Linux build container for this v0.1.0 snapshot (2026-12-23). GitHub Actions jobs defined in `.github/workflows/` run the same gates on every push.

| Check | How it was run | Result |
| :--- | :--- | :--- |
| Rust compile | `cargo check --offline` (`src-tauri`, Tauri v2) | **PASS — 0 warnings** |
| Rust unit tests | `cargo test` on a Tauri-free harness (`config` / `crypto` / `netguard` / `preflight` / `runner` modules) | **18 / 18 PASS** |
| UI script syntax | `<script>` extracted from `ui/index.html` → `node --check` (Node v26.15.1) | **SYNTAX OK** |
| HTML structure | tag-balance + duplicate-id scan | **0 errors · 167 unique ids** |
| Adversarial jsdom re-audit | full desktop (Tauri-stub) + browser-mode flow + v2 regressions (123 assertions: malicious Import JSON XSS, receipt v2, WCAG contrast, mobile topbar, i18n) | **123 / 123 PASS**, 0 runtime errors |
| Multilang UI check (jsdom) | language switch ko/en/ja/zh/es/fr/de — titles, placeholders, chart title, modals | **76 / 76 PASS** |
| CI data / Zero-Lie invariants | the two Python blocks of `.github/workflows/check.yml` run verbatim | **PASS** (34 = 17 + 17 baselines; datasets ↔ UI sync; catalog ↔ baselines; Zero-Lie guards; 0 community receipts) |
| Sensitive-information scan | 60+ patterns (name, handle, e-mail, phone, local paths, internal names, secrets) | **0 hits in the working tree**; git history still has 2 earlier commits authored with a personal Gmail address — history rewrite planned before public release |
| Full `cargo test` including Tauri link | needs WebKitGTK/GTK system libraries | Runs in CI `rust-check` on ubuntu-latest / macos-latest / windows-latest |
| Cross-browser smoke (Chromium / Firefox / WebKit) | `scripts/browser-smoke.mjs` | CI job `browser-smoke` — see the Actions tab |
| Real screenshots + demo GIF | `.github/workflows/screenshots.yml` | CI artifact `nohalf-bench-screenshots` |

> Only the rows actually executed are claimed as verified. Rows marked "CI job" are checked by GitHub Actions on each push — open the **Actions** tab for the latest run of `check.yml` and `screenshots.yml`.

---

## Core Highlights

- **Zero-Interference Quiet Mode**: When a benchmark starts, NOHALF BENCH disables CSS transitions/animations, stops canvas redraws, caps live DPR at 1.5, and makes the `cmd_save_settings` IPC a no-op (`AtomicBool`) so background settings writes do not compete with your local engine (`llama.cpp`, `Ollama`, `LM Studio`, `vLLM`).
- **Honest 34-Model Baseline Catalog (`data/baselines.json` v2.1.1)**:
  - **17 Cloud + 17 Open-Weight/Local models** grounded in **Artificial Analysis Intelligence Index v5.1** (2026-12-18~21 snapshot) and the **Hugging Face Public API** (2026-12-22 snapshot).
  - **Zero-Lie Policy**: Unmeasured local models stay explicitly `null` (`미측정` / `Unmeasured`). No fabricated scores, no fake TPS/TTFT, no fake hashes. Dropping a `.gguf` file registers its name, size, quantization and a file-size-based VRAM **estimate** (labelled `추정` / `est.`) — never a score.
  - **AA v5.1 is browse-only**: `AA Intelligence Index v5.1` is an official reference board you can view, not a benchmark this app can run. The only runnable dataset is **`sample_eval`** — a bundled 10-prompt offline sanity set (`data/sample_eval.json`, SHA-256 pinned). Starting a run always switches the active dataset to `sample_eval`, so the displayed dataset name always equals the measured dataset. An AA score is never displayed under another dataset's name.
  - **4-Group Auto-Comparison + All 34**: One-click views for `Similar Tier`, `One Tier Up`, `Top Open`, `Top Cloud`, and `All 34`.
- **Connect Anything Local or Remote**:
  - **File Import**: Drag & drop `.gguf` / `.safetensors` / `.onnx` / `.bin` files to register them (filename, size, quant — the webview does not expose absolute paths, so file bytes are not hashed from the UI; `model_sha256` stays `null` unless the Rust runner is given a path).
  - **6 Local Server Presets + Auto-Scan**: `Ollama (:11434)`, `LM Studio (:1234)`, `llama.cpp / MLX (:8080)`, `vLLM / SGLang (:8000)`, `Tabby / WebUI (:5000)`, `KoboldCpp (:5001)`. Scan runs a 120 ms raw TCP pre-probe per port, then lists models via `/v1/models` with an Ollama `/api/tags` fallback (250 ms connect timeout).
  - **Custom & Remote Endpoints**: Manual model ID override and optional Bearer API key for LAN desktops, Docker containers, or internal GPU servers.
  - **Preflight**: When the desktop app has an estimated VRAM figure, it calls `cmd_preflight` and shows free RAM / GPU VRAM / verdict (`OK` · `HYBRID` · `OOM_RISK`) on the stage screen.
- **Measurement Semantics (explicit)**:
  - **Desktop (Rust runner, SSE streaming)**: `TTFT` = time to the first content delta; `tok/s` = number of SSE content chunks divided by `(total − TTFT)` — chunk count approximates tokens and depends on the server's streaming granularity. Receipts are sealed with `metric_mode: "sse_decode"`.
  - **Browser standalone mode**: uses non-streaming `chat/completions`, so TTFT cannot be separated. `tok/s` is **end-to-end** (`usage.completion_tokens / total elapsed`, prompt processing included) and `TTFT` is stored as **unmeasured (`null`)** — never as total latency. Receipts are sealed with `metric_mode: "browser_e2e"` and `avg_ttft_ms: null`.
  - **Answer scoring**: token-boundary normalization (exact token or numeric match, Yes/No must be the leading token). `W` does not match `Wrong`, `Yes` does not match `Yesterday`, `12` does not match `120`, `3` does not match `3.14`.
- **Cryptographic Integrity (`src-tauri/src/runner.rs` & `crypto.rs`)**:
  - Streaming SHA-256 file hasher with a **64 KiB** `BufReader` window for multi-GB weights (`sha256_file_zero_copy`), used when a run request carries `model_file_path` / `lora_file_path`.
  - Per-prompt **Binary Merkle Root** + canonical `PublicReceipt` SHA-256 (`v2|` + 12 length-prefixed UTF-8 fields `<byte_len>:<value>|` (`receipt_version: 2`; `|` inside a field can no longer shift boundaries; unmeasured tps/ttft encode as `-`; Merkle leaves/nodes domain-separated with `0x00`/`0x01`)) verifiable offline via the in-app **Verify Receipt** dialog (`cmd_verify_receipt`) or the standalone JSON-schema check in the UI.
  - **Receipt JSON**: after a run the complete `PublicReceipt` JSON is kept in state and can be exported with **Save Receipt JSON** for `community-runs/` submission.
- **Crafted Minimalist UI**:
  - White & Black themes, sliding `Simple ↔ Edit` toggle, Excel-style full-height vertical column resizers, and a 1x/2x/3x PNG Certification Card Studio.
  - **5-language fully translated UI + 5 core-label languages** (10 selectable languages in Settings): `ko`, `en`, `ja`, `zh`, `es` are fully translated — every label, toast, tooltip, placeholder and modal string; `fr`, `de`, `pt`, `ru`, `vi` translate core labels only and fall back to English for detailed/newer strings. README is available in 5 languages: English, 한국어, 日本語, 简体中文, Español.
  - The landing stage screen has a **"View 34-model baselines first"** link (localized per language) so the 34-model chart/table is always one click away; the workspace has a **"← Import model · Measure"** button to return.
- **Not in v0.1.0 (planned)**: **Private LoRA Hash Split** — the Rust runner has a salted LoRA commitment path (`lora_commitment`) and `cmd_verify_receipt` accepts an optional `lora_path`, but the UI has no LoRA file picker yet. The settings switch is disabled and marked **Coming Soon**. The **Trend** view shows an explicit "not supported" panel because AA v5.1 publishes no per-domain time series and the app bundles none — no estimated curves are drawn.

---

## Platform & Browser Support

| Target | Engine | Status |
| :--- | :--- | :--- |
| Windows 10/11 | WebView2 (desktop) | Supported — `rust-check` CI runs on `windows-latest`; release build defined in `release.yml` |
| macOS (Apple Silicon + Intel) | WKWebView (desktop) | Supported — universal build (`aarch64-apple-darwin` + `x86_64-apple-darwin`) defined in `release.yml`; `rust-check` runs on `macos-latest` |
| Linux (Wayland & X11) | WebKitGTK 4.1 (desktop) | Supported — CI installs `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf` |
| Chrome / Edge / Firefox / Safari (modern) | Standalone `ui/index.html` | Supported — `browser-smoke` CI loads the page in Chromium, Firefox and WebKit on every push |

Cross-browser notes (all have a standard fallback — no engine-specific lock-in):

- **WebCrypto (`crypto.subtle`)**: required only to seal/verify receipts in standalone browser mode. Modern browsers expose it in secure contexts (`https://` or `localhost`); Chromium and Firefox also treat `file://` as trustworthy. If it is unavailable (for example some `file://` WebKit contexts), the UI reports "This environment cannot compute hashes (WebCrypto unavailable)" and never invents a hash — the desktop app hashes in Rust instead.
- **Folder picker**: Chrome/Edge use `showDirectoryPicker`; Firefox/Safari fall back to the standard `<input webkitdirectory>` folder input.
- **Clipboard image copy**: needs `https://` or `localhost` (`navigator.clipboard`); otherwise the app falls back to downloading the PNG.
- **CSS**: `color-mix()` and `100dvh` carry `var(--bg)` / `100vh` fallbacks, and the range slider has a `::-moz-range-thumb` rule for Firefox.
- **Storage**: `localStorage` reads/writes are wrapped in `try/catch`, so `file://` WebKit contexts (where storage may be blocked) still boot with defaults.

---

## Zero-GPU & Cross-Platform Footprint (Linux · Windows · macOS)

NOHALF BENCH is engineered to stay out of the way of your local LLM:

- **Linux (WebKitGTK — Wayland & X11)**: Automatically sets `WEBKIT_DISABLE_DMABUF_RENDERER=1` and `WEBKIT_DISABLE_COMPOSITING_MODE=1` at startup (avoids NVIDIA Wayland/X11 WebKitGTK black-screen issues). Reads available RAM from `/proc/meminfo` (2 KiB stack buffer) and AMD VRAM from `/sys/class/drm` with zero subprocesses. Config stored in `$XDG_CONFIG_HOME/nohalf-bench`.
- **Windows (WebView2)**: Automatically passes `--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64` to the WebView2 runtime. Reads RAM via `GlobalMemoryStatusEx` (1 syscall).
- **macOS (WKWebView — Apple Silicon & Intel)**: Automatically accounts for Apple Silicon unified memory (~75% usable) in the VRAM preflight and stores config in `~/Library/Application Support/nohalf-bench`.
- **Resumable Checkpoints & Schema Compatibility**: Long local runs save atomic per-prompt checkpoints (`run_checkpoint.json`) between prompts with a SHA-256 `(model + dataset + weights)` fingerprint. Pausing, cancelling, or recovering from a server restart resumes from the exact next prompt and seals an **identical cryptographic Merkle root**. All persisted files use `#[serde(default)]` + `schema_version` for non-breaking upgrades.
- **Automatic Canvas Memory Release**: Minimizing the window or starting a benchmark shrinks canvas backing stores to `1x1` and freezes CSS transitions/animations.

---

## Quick Start

### 1. Run Locally (Desktop App)

Prerequisites: Rust stable toolchain (`rustup`), and the Tauri v2 CLI. On Linux also install `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`.

```bash
git clone https://github.com/nohalf-lab/nohalf-bench.git
cd nohalf-bench
cargo install tauri-cli --version "^2"   # provides `cargo tauri`
cd src-tauri
cargo test
cargo tauri dev
```

> Without the Tauri CLI you can still run `cargo test` / `cargo check` inside `src-tauri`, or open `ui/index.html` directly in a browser.

### 2. Build Optimized Release Binary

```bash
cd src-tauri
cargo tauri build
```

> Release profile uses `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`, and 5 direct crates only: `tauri`, `serde`, `serde_json`, `sha2`, `ureq` (no direct `reqwest` / `chrono` / `hex` / `sysinfo`; `tauri` itself pulls `tokio` transitively).

### 3. Preview Standalone UI in Any Browser

Open `ui/index.html` directly — zero build step, zero bundler, 100% offline. In browser mode the 34-model baseline catalog, chart/table, PNG card studio and local-endpoint measurement (end-to-end tok/s) work; Tauri-only IPC (checkpoint files, preflight, port scan, HF lookup API) is stubbed or hidden.

---

## Project Architecture

```text
nohalf-bench/
├── ui/index.html                 # Self-contained minimalist Canvas/HTML UI (single file, zero external deps)
├── data/
│   ├── baselines.json            # 34-model catalog — 30 scored / 34 cataloged (v2.1.1: 17 Cloud + 17 Open)
│   ├── datasets.json             # Dataset manifest (aa_v51 browse-only + sample_eval runnable)
│   └── sample_eval.json          # 10-prompt offline local sanity benchmark (id: sample_eval)
├── src-tauri/src/
│   ├── main.rs                   # Tauri v2 IPC commands, parallel 6-port local server scanner, Quiet guard
│   ├── runner.rs                 # Keep-alive HTTP pool, zero-tree SSE parser, token-boundary scoring, Merkle sealer
│   ├── crypto.rs                 # 64 KiB streaming SHA-256 hasher, Merkle tree, pure-std UTC ISO-8601
│   ├── preflight.rs              # Lightweight RAM / NVIDIA / AMD VRAM preflight check
│   └── config.rs                 # Atomic settings persistence & non-destructive baseline merge
├── community-runs/               # Submit verified PublicReceipt JSON runs via PR (CI-validated)
└── .github/workflows/
    ├── check.yml                 # Data/UI sync + canonical receipt validation + Rust cargo test/check
    ├── release.yml               # Multi-OS (Windows/macOS/Linux) Tauri release pipeline + SHA256SUMS.txt
    └── screenshots.yml           # Real-browser screenshots + demo GIF (auto-committed to docs/assets/)
```

- IPC commands exposed to the UI: `cmd_save_settings`, `cmd_set_measure_quiet`, `cmd_cancel_run`, `cmd_get_checkpoint`, `cmd_clear_checkpoint`, `cmd_preflight`, `cmd_run_and_seal`, `cmd_list_endpoint_models`, `cmd_scan_local_endpoints`, `cmd_fetch_hf_model`, `cmd_verify_receipt`.  
  `cmd_load_settings` and `cmd_fetch_remote_json` exist in the backend but are not called by the v0.1.0 UI (settings persist in `localStorage` and mirror to the config file on save).

---

## Community Runs

Sealed `PublicReceipt` JSON files exported from the Verify dialog can be submitted under `community-runs/<your-handle>/<name>.json` via Pull Request. CI validates every receipt's canonical SHA-256 (`receipt_hash`) and required fields offline in `.github/workflows/check.yml`. See [`community-runs/README.md`](./community-runs/README.md).

---

## Roadmap (v0.2.0)

- **Official open benchmarks from Hugging Face**: automatic download + SHA-256-sealed loader for `MMLU-Pro`, `GPQA-Diamond`, `LiveCodeBench` and `IFEval`, so local models can be measured on the same exam sets as cloud models and compared directly. Not bundled in v0.1.0 — none of these datasets are selectable yet, and no preview or placeholder scores are shown.
- **Private LoRA Hash Split** — UI file picker for the existing salted `lora_commitment` backend path.

---

## Data Attribution & Licensing

- **Code**: [MIT](./LICENSE).
- **`data/baselines.json`** aggregates public benchmark figures from the **Artificial Analysis Intelligence Index v5.1** (attributed in `sources`, snapshot 2026-12-18~21) and **Hugging Face Public API** statistics (snapshot 2026-12-22). These are reference snapshots — please respect each source's terms of use; Artificial Analysis and Hugging Face are not affiliated with this project.
- **`data/sample_eval.json`** is original to NOHALF LAB (MIT). Its SHA-256 is pinned in `data/datasets.json` and `ui/index.html`.

---

## Contributing & Support

- Found a bug or want to add a verified baseline? Open an [Issue](https://github.com/nohalf-lab/nohalf-bench/issues/new) or read [CONTRIBUTING.md](./CONTRIBUTING.md).
- Like zero-bloat local AI tools? **Star this repository** or support development via [GitHub Sponsors](https://github.com/sponsors/nohalf-lab).
- License: [MIT](./LICENSE)
