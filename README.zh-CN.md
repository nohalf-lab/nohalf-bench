# NOHALF BENCH

**超轻量、零干扰、可密码学验证的本地 LLM 基准评分卡。**  
使用 **Rust (Tauri v2)** 和 **单文件自包含 HTML/Canvas UI** 构建 — 无 Python、无 Node.js、无 Electron、无遥测。

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

制作与维护：**[NoHalf Lab](https://github.com/nohalf-lab)** · [minepick.kr](https://minepick.kr) · [MIT 许可证](./LICENSE)

[![CI](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml)
[![Screenshots](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)
![UI Languages](https://img.shields.io/badge/UI-5%20full%20%2B%205%20core%20languages-blueviolet.svg)
![Version](https://img.shields.io/badge/version-v0.1.0-lightgrey.svg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust + Tauri v2](https://img.shields.io/badge/Stack-Rust%20%2B%20Tauri%20v2-orange.svg)](./src-tauri/Cargo.toml)
[![Offline First](https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Zero%20Telemetry-brightgreen.svg)](./SECURITY.md)

![NOHALF BENCH — 阶段界面](docs/assets/01-stage-ko.png)

---

## 截图与演示

`ui/index.html` 的真实像素截图由 GitHub Actions（`ubuntu-latest`，Playwright 无头 Chromium）在 [`.github/workflows/screenshots.yml`](./.github/workflows/screenshots.yml) 中生成，作为 `nohalf-bench-screenshots` 工件上传，并保存在 [`docs/assets/`](./docs/assets/)（由工作流自动提交）。本仓库不存放任何合成或拼凑的图片。

| 文件 | 内容 |
| :--- | :--- |
| `docs/assets/01-stage-ko.png` | 首页阶段界面（韩语）— 加载本地模型文件或连接推理服务器 |
| `docs/assets/01-stage-en.png` | 首页阶段界面（English） |
| `docs/assets/02-baselines-scatter.png` | 34 款 AA v5.1 基准表 — 性价比（散点）视图 |
| `docs/assets/03-baselines-bar.png` | 34 款基准表 — 竖柱视图 |
| `docs/assets/04-baselines-rank.png` | 34 款基准表 — 排名视图 |
| `docs/assets/05-verify-modal.png` | 验证回执哈希对话框（SHA-256 完整性校验） |
| `docs/assets/demo.gif` | 用 `ffmpeg` 把同一真实浏览器会话平滑拼接而成的演示 GIF |

![阶段界面（韩语）](docs/assets/01-stage-ko.png)
![阶段界面（English）](docs/assets/01-stage-en.png)
![34 款 AA v5.1 基准表 — 散点（性价比）视图](docs/assets/02-baselines-scatter.png)
![34 款 AA v5.1 基准表 — 竖柱视图](docs/assets/03-baselines-bar.png)
![34 款 AA v5.1 基准表 — 排名视图](docs/assets/04-baselines-rank.png)
![验证回执哈希对话框](docs/assets/05-verify-modal.png)

**演示（真实浏览器录制 → GIF）：**

![NOHALF BENCH 演示 GIF](docs/assets/demo.gif)

---

## 为什么是 NOHALF BENCH？

如今运行本地 LLM 基准测试，通常意味着要安装数 GB 的 Python/PyTorch 依赖、与会干扰 tok/s 的嘈杂后台 UI 开销搏斗，还要分享没人愿意相信的未验证截图。

**NOHALF BENCH** 用一个微小的原生应用解决这三个问题：

| 功能 | 传统 Python 评测（`lm-eval` 等） | 网页排行榜 | **NOHALF BENCH** |
| :--- | :---: | :---: | :---: |
| **运行占用** | 数 GB 的 Python / Conda / CUDA 环境 | 仅云端 | **单个 Rust 二进制 + 单文件 HTML UI（约 333 KiB）** |
| **测量干扰** | 手动终端脚本 | 不适用 | **零干扰安静模式**（运行中冻结 CSS 动画、跳过画布重绘、抑制设置写入） |
| **真实运行证明** | 纯文本日志（容易编辑） | 封闭 API | **SHA-256 默克尔回执**（标准 `PublicReceipt`，可离线验证） |
| **本地服务器支持** | 每个引擎手敲 CLI 参数 | 无 | **6 种引擎预设 + 并行本地端口扫描 + 自定义模型 ID / API 密钥** |
| **即时参考** | 只有原始数字 | 没有本地模型 | **34 款模型基准表 — 30 款有评分 / 34 款收录**（云端 17 + 开源 17，4 款本地模型未评分） |
| **可分享输出** | 终端截图 | 网页链接 | **1x / 2x / 3x 验证 PNG 卡片 + HuggingFace Markdown** |

---

## 简单用法（3 步）

**第 1 步 — 运行。** 桌面应用（Rust）：在 `src-tauri` 中执行 `cargo tauri build` — 支持 Windows（WebView2）、macOS（WKWebView，Apple Silicon + Intel）与 Linux（WebKitGTK 4.1）。三个系统的发布包由 [`.github/workflows/release.yml`](./.github/workflows/release.yml) 在推送 `v*` 标签时构建（发布前为草稿）。免安装方式：直接用任意现代浏览器（Chrome / Edge / Firefox / Safari）打开 `ui/index.html`。

**第 2 步 — 放入模型。** 把 `.gguf` 文件（以及 `.safetensors`、`.onnx`、`.bin`）拖到阶段界面，或选择 6 种本地服务器预设（Ollama `:11434`、LM Studio `:1234`、llama.cpp/MLX `:8080`、vLLM/SGLang `:8000`、Tabby/WebUI `:5000`、KoboldCpp `:5001`）并点击**连接**，也可以手动填写 OpenAI 兼容端点并可附加 Bearer API 密钥。

**第 3 步 — 测量并验证。** 点击**立即开始测量** → 运行内置的 `NOHALF Sample Eval · 10 题`（SHA-256 固定的 `data/sample_eval.json`）→ 得到分数、tok/s 与 SHA-256 默克尔回执。打开侧栏 → **验证回执哈希** 可离线校验 `PublicReceipt` JSON，或用**保存回执 JSON**导出后提交到 `community-runs/`。未测量的值始终保持 `null`，绝不显示编造的数据。

---

## 验证状态

以下结果为此 v0.1.0 快照在 Linux 构建容器中实际执行所得（2026-12-23）。定义在 `.github/workflows/` 的 GitHub Actions 作业会在每次推送时运行同样的关卡。

| 检查 | 执行方式 | 结果 |
| :--- | :--- | :--- |
| Rust 编译 | `cargo check --offline`（`src-tauri`，Tauri v2） | **PASS — 0 警告** |
| Rust 单元测试 | 不链接 Tauri 的测试夹具（`config` / `crypto` / `netguard` / `preflight` / `runner`）运行 `cargo test` | **18 / 18 PASS** |
| UI 脚本语法 | 从 `ui/index.html` 提取 `<script>` → `node --check`（Node v26.15.1） | **SYNTAX OK** |
| HTML 结构 | 标签配对 + 重复 id 扫描 | **0 错误 · 167 个唯一 id** |
| 对抗性 jsdom 复审 | 桌面（Tauri 桩）+ 浏览器模式完整流程 + v2 回归（123 条断言：恶意 Import JSON XSS、回执 v2、WCAG 对比度、移动端顶栏、i18n） | **123 / 123 PASS**，0 运行时错误 |
| 多语言 UI 检查（jsdom） | 切换 ko/en/ja/zh/es/fr/de — 标题、占位符、图表标题、弹窗 | **76 / 76 PASS** |
| CI 数据 / Zero-Lie 不变量 | 原样运行 `.github/workflows/check.yml` 的两个 Python 块 | **PASS**（基准 34 = 17 + 17、datasets ↔ UI 同步、catalog ↔ baselines、Zero-Lie 守卫、社区回执 0 条） |
| 敏感信息扫描 | 60+ 种模式（姓名、账号、邮箱、电话、本地路径、内部名称、密钥） | **工作区 0 命中**；提交历史也已整理为单个 `Initial release v0.1.0` 提交（不再保留任何个人邮箱） |
| 含 Tauri 链接的完整 `cargo test` | 需要 WebKitGTK/GTK 系统库 | 在 CI `rust-check`（ubuntu-latest / macos-15-intel / windows-latest）中运行 |
| 跨浏览器冒烟（Chromium / Firefox / WebKit） | `scripts/browser-smoke.mjs` | CI 作业 `browser-smoke` — 见 Actions 标签页 |
| 真实截图 + 演示 GIF | `.github/workflows/screenshots.yml` | CI 工件 `nohalf-bench-screenshots` |

> 只把实际执行过的项目标记为已验证。标注“CI 作业”的行由 GitHub Actions 在每次推送时检查，最新结果见仓库的 **Actions** 标签页（`check.yml`、`screenshots.yml`）。

---

## 核心亮点

- **零干扰安静模式**：基准测试开始时，NOHALF BENCH 禁用 CSS 过渡与动画、停止画布重绘、将实时 DPR 限制在 1.5，并把 `cmd_save_settings` IPC 变为空操作（`AtomicBool`），使后台设置写入不会与本地引擎（`llama.cpp`、`Ollama`、`LM Studio`、`vLLM`）竞争。
- **诚实的 34 款模型基准表（`data/baselines.json` v2.1.1）**:
  - **17 款云端 + 17 款开放权重/本地模型**，依据 **Artificial Analysis Intelligence Index v5.1**（2026-12-18~21 快照）和 **Hugging Face Public API**（2026-12-22 快照）。
  - **零谎言政策**：未测量的本地模型明确保持 `null`（`미측정` / `Unmeasured`）。没有编造的分数，没有虚假的 TPS/TTFT，没有虚假哈希。拖入 `.gguf` 文件只会登记名称、大小、量化方式以及基于文件大小的显存**预估**（标注为 `추정` / `est.`）—— 绝不会登记分数。
  - **AA v5.1 仅限浏览**：`AA Intelligence Index v5.1` 是可供查看的官方参考表，而不是本应用能运行的基准。唯一可运行的集是 **`sample_eval`**—— 内置的 10 题离线实测集（`data/sample_eval.json`，SHA-256 已固定）。开始测量时总会把活动集切换为 `sample_eval`，因此显示的集名始终等于实测的集。AA 分数绝不会显示在其它集名之下。
  - **4 组自动对比 + 全部 34 款**：一键查看 `同级对比`、`高一档`、`开源最强`、`云端第一`、`全部34款`。
- **本地与远程，什么都能连**:
  - **文件加载**：拖放 `.gguf` / `.safetensors` / `.onnx` / `.bin` 文件即可登记（文件名、大小、量化 —— webview 不暴露绝对路径，所以 UI 不会对文件字节做哈希；除非把路径交给 Rust runner，否则 `model_sha256` 保持 `null`）。
  - **6 种本地服务器预设 + 自动扫描**：`Ollama (:11434)`、`LM Studio (:1234)`、`llama.cpp / MLX (:8080)`、`vLLM / SGLang (:8000)`、`Tabby / WebUI (:5000)`、`KoboldCpp (:5001)`。扫描对每个端口先做 120 ms 原始 TCP 预探测，再通过 `/v1/models` 列出模型，并以 Ollama `/api/tags` 作为回退（250 ms 连接超时）。
  - **自定义与远程端点**：可手动指定模型 ID 并选填 Bearer API 密钥，用于局域网台式机、Docker 容器或内网 GPU 服务器。
  - **预检（Preflight）**：当桌面应用有预估显存值时，会调用 `cmd_preflight` 并在阶段界面显示可用内存 / GPU 显存 / 判定（`OK` · `HYBRID` · `OOM_RISK`）。
- **测量语义（明示）**:
  - **桌面（Rust runner，SSE 流式）**：`TTFT` = 到首个内容增量所需时间；`tok/s` = SSE 内容块数 ÷ `(总耗时 − TTFT)` —— 块数是 token 的近似值，取决于服务器的流式粒度。回执以 `metric_mode: "sse_decode"` 封存。
  - **浏览器独立模式**：使用非流式的 `chat/completions`，因此无法分出 TTFT。`tok/s` 是**端到端**（`usage.completion_tokens / 总耗时`，包含提示词处理），`TTFT` 存为**未测（`null`）**—— 绝不会把总延迟当作 TTFT。回执以 `metric_mode: "browser_e2e"`、`avg_ttft_ms: null` 封存。
  - **答案评分**：token 边界归一化（精确 token 或数字匹配，Yes/No 必须是首个 token）。`W` 不匹配 `Wrong`，`Yes` 不匹配 `Yesterday`，`12` 不匹配 `120`，`3` 不匹配 `3.14`。
- **密码学完整性（`src-tauri/src/runner.rs` & `crypto.rs`）**:
  - 带 **64 KiB** `BufReader` 窗口的流式 SHA-256 文件哈希器（`sha256_file_zero_copy`），用于数 GB 权重，仅在运行请求带 `model_file_path` / `lora_file_path` 时使用。
  - 每题 **二叉默克尔根** + 标准 `PublicReceipt` SHA-256（`v2|<字节长度>:<值>|…`（12 个 UTF-8 长度前缀字段，`receipt_version: 2`；字段内的 `|` 不再造成边界错位；未测 tps/ttft 记为 `-`；默克尔叶/节点以 `0x00`/`0x01` 域分离）），可通过应用内**验证回执哈希**对话框（`cmd_verify_receipt`）或 UI 中的独立 JSON 架构检查离线验证。
  - **回执 JSON**：运行后完整的 `PublicReceipt` JSON 保存在状态中，可用**保存回执 JSON**导出，提交到 `community-runs/`。
- **精炼极简 UI**:
  - 白与黑主题、滑动式 `简洁 ↔ 编辑` 切换、Excel 风格全高竖向列宽调整器，以及 1x/2x/3x PNG 认证卡片工作室。
  - **5 种语言完整翻译 UI + 5 种核心标签语言**（设置中可选 10 种语言）：`ko`、`en`、`ja`、`zh`、`es` 已完整翻译 —— 所有标签、提示、工具提示、占位符与弹窗文案；`fr`、`de`、`pt`、`ru`、`vi` 仅翻译核心标签，详细/新增文案回退为英文。README 提供 5 种语言：English、한국어、日本語、简体中文、Español。
  - 首页阶段界面有**“先看 34 款基准表”**链接（按语言本地化），让 34 款图表与表格永远只有一次点击之遥；工作区有**“← 加载模型 · 测量”**按钮可返回。
- **v0.1.0 未包含（计划中）**：**私有 LoRA 哈希分离** —— Rust runner 有加盐 LoRA 承诺路径（`lora_commitment`），`cmd_verify_receipt` 也接受可选的 `lora_path`，但 UI 尚没有 LoRA 文件选择器。设置开关已禁用并标注 **Coming Soon**。**趋势**视图显示明确的“不支持”面板，因为 AA v5.1 不公开分领域时序，应用也未内置此类数据 —— 不绘制任何推测曲线。

---

## 平台与浏览器支持

| 目标 | 引擎 | 状态 |
| :--- | :--- | :--- |
| Windows 10/11 | WebView2（桌面） | 支持 — `rust-check` CI 在 `windows-latest` 运行，发布构建定义在 `release.yml` |
| macOS（Apple Silicon + Intel） | WKWebView（桌面） | 支持 — `release.yml` 中定义通用二进制（`aarch64-apple-darwin` + `x86_64-apple-darwin`），`rust-check` 在 `macos-15-intel` 运行 |
| Linux（Wayland & X11） | WebKitGTK 4.1（桌面） | 支持 — CI 安装 `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`、`patchelf` |
| Chrome / Edge / Firefox / Safari（现代版） | 独立 `ui/index.html` | 支持 — `browser-smoke` CI 在每次推送时用 Chromium、Firefox、WebKit 加载页面 |

跨浏览器说明（均有标准回退，不锁定任何引擎）：

- **WebCrypto（`crypto.subtle`）**：仅在浏览器独立模式下封存/验证回执时需要。现代浏览器在安全上下文（`https://` 或 `localhost`）中提供；Chromium 与 Firefox 也信任 `file://`。若不可用（例如部分 `file://` WebKit 上下文），UI 会提示“当前环境无法计算回执文件哈希（不支持 WebCrypto）”，绝不编造哈希 —— 桌面应用改为用 Rust 直接哈希。
- **文件夹选择**：Chrome/Edge 使用 `showDirectoryPicker`；Firefox/Safari 回退到标准的 `<input webkitdirectory>` 文件夹输入。
- **剪贴板图片复制**：仅在 `https://` 或 `localhost` 下可用（`navigator.clipboard`），否则回退为下载 PNG。
- **CSS**：`color-mix()` 与 `100dvh` 带有 `var(--bg)` / `100vh` 回退，范围滑块带有面向 Firefox 的 `::-moz-range-thumb` 规则。
- **存储**：`localStorage` 读写均包在 `try/catch` 中，因此在存储可能被阻止的 `file://` WebKit 上下文中也能以默认值启动。

---

## 零 GPU 与跨平台占用（Linux · Windows · macOS）

NOHALF BENCH 被设计为不打扰你的本地 LLM：

- **Linux（WebKitGTK — Wayland 与 X11）**：启动时自动设置 `WEBKIT_DISABLE_DMABUF_RENDERER=1` 和 `WEBKIT_DISABLE_COMPOSITING_MODE=1`（避免 NVIDIA Wayland/X11 下 WebKitGTK 黑屏问题）。从 `/proc/meminfo`（2 KiB 栈缓冲区）读取可用内存，从 `/sys/class/drm` 读取 AMD 显存，不启动子进程。配置存放在 `$XDG_CONFIG_HOME/nohalf-bench`。
- **Windows（WebView2）**：自动向 WebView2 运行时传递 `--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64`。通过 `GlobalMemoryStatusEx`（1 次系统调用）读取内存。
- **macOS（WKWebView — Apple Silicon 与 Intel）**：在显存预检中自动考虑 Apple Silicon 统一内存（约 75% 可用），配置存放在 `~/Library/Application Support/nohalf-bench`。
- **可恢复检查点与架构兼容**：长时间本地运行会在题目之间保存带 SHA-256 `(模型 + 数据集 + 权重)` 指纹的原子化逐题检查点（`run_checkpoint.json`）。暂停、取消或服务器重启恢复后，会从准确的下一题继续，并封存**完全相同的密码学默克尔根**。所有持久化文件使用 `#[serde(default)]` + `schema_version` 实现非破坏性升级。
- **画布内存自动释放**：最小化窗口或开始基准测试时，将画布后备存储缩至 `1x1` 并冻结 CSS 过渡/动画。

---

## 快速开始

### 1. 本地运行（桌面应用）

前置条件：Rust 稳定工具链（`rustup`）与 Tauri v2 CLI。Linux 还需安装 `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev`。

```bash
git clone https://github.com/nohalf-lab/nohalf-bench.git
cd nohalf-bench
cargo install tauri-cli --version "^2"   # provides `cargo tauri`
cd src-tauri
cargo test
cargo tauri dev
```

> 即使没有 Tauri CLI，也可以在 `src-tauri` 内运行 `cargo test` / `cargo check`，或在浏览器中直接打开 `ui/index.html`。

### 2. 构建优化发布版二进制

```bash
cd src-tauri
cargo tauri build
```

> 发布配置使用 `opt-level = "z"`、`lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = "symbols"`，直接依赖只有 5 个 crate：`tauri`、`serde`、`serde_json`、`sha2`、`ureq`（无直接的 `reqwest` / `chrono` / `hex` / `sysinfo`；`tauri` 自身传递依赖 `tokio`）。

### 3. 在任意浏览器中预览独立 UI

直接打开 `ui/index.html` —— 零构建步骤、零打包器、100% 离线。浏览器模式下，34 款基准表、图表/表格、PNG 卡片工作室以及本地端点测量（端到端 tok/s）均可使用；仅 Tauri 的 IPC（检查点文件、预检、端口扫描、HF 查询 API）被桩化或隐藏。

---

## 项目结构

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

- 暴露给 UI 的 IPC 命令：`cmd_save_settings`、`cmd_set_measure_quiet`、`cmd_cancel_run`、`cmd_get_checkpoint`、`cmd_clear_checkpoint`、`cmd_preflight`、`cmd_run_and_seal`、`cmd_list_endpoint_models`、`cmd_scan_local_endpoints`、`cmd_fetch_hf_model`、`cmd_verify_receipt`。  
  后端中存在 `cmd_load_settings` 与 `cmd_fetch_remote_json`，但 v0.1.0 UI 并不调用（设置保存在 `localStorage`，并在保存时镜像到配置文件）。

---

## 社区运行记录

从验证对话框导出的已封存 `PublicReceipt` JSON 可通过 Pull Request 提交到 `community-runs/<your-handle>/<name>.json`。CI 在 `.github/workflows/check.yml` 中离线校验每份回执的标准 SHA-256（`receipt_hash`）与必填字段。详见 [`community-runs/README.md`](./community-runs/README.md)。

---

## 路线图（v0.2.0）

- **Hugging Face 官方开源基准**：自动下载并以 SHA-256 封存加载 `MMLU-Pro`、`GPQA-Diamond`、`LiveCodeBench` 与 `IFEval` —— 让本地模型在同一套试卷上与云端模型直接对比。v0.1.0 未包含，目前仍不可选，也不显示任何预览或占位分数。
- **私有 LoRA 哈希分离** —— 为后端已有的加盐 `lora_commitment` 路径接入 UI 文件选择器。

---

## 数据来源与许可

- **代码**：[MIT](./LICENSE)。
- **`data/baselines.json`** 汇总了来自 **Artificial Analysis Intelligence Index v5.1**（在 `sources` 中署名，快照 2026-12-18~21）与 **Hugging Face Public API** 统计（快照 2026-12-22）的公开基准数据。这些是参考快照 —— 请尊重各来源的使用条款；Artificial Analysis 与 Hugging Face 与本项目无关。
- **`data/sample_eval.json`** 为 NOHALF LAB 原创（MIT）。其 SHA-256 固定于 `data/datasets.json` 与 `ui/index.html`。

---

## 贡献与支持

- 发现 bug 或想添加经验证的基准？请开 [Issue](https://github.com/nohalf-lab/nohalf-bench/issues/new) 或阅读 [CONTRIBUTING.md](./CONTRIBUTING.md)。
- 喜欢零冗余的本地 AI 工具？请**为本仓库点 Star**，或通过 [GitHub Sponsors](https://github.com/sponsors/nohalf-lab) 支持开发。
- 许可：[MIT](./LICENSE)
