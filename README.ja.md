# NOHALF BENCH

**超軽量・無干渉・暗号学的に検証可能なローカル LLM ベンチマークスコアカード。**  
**Rust (Tauri v2)** と **外部依存ゼロの単一 HTML/Canvas UI** で構築 — Python なし、Node.js なし、Electron なし、テレメトリなし。

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

制作・運営: **[NoHalf Lab](https://github.com/nohalf-lab)** · [minepick.kr](https://minepick.kr) · [MIT ライセンス](./LICENSE)

[![CI](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml)
[![Screenshots](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)
![UI Languages](https://img.shields.io/badge/UI-5%20full%20%2B%205%20core%20languages-blueviolet.svg)
![Version](https://img.shields.io/badge/version-v0.1.0-lightgrey.svg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust + Tauri v2](https://img.shields.io/badge/Stack-Rust%20%2B%20Tauri%20v2-orange.svg)](./src-tauri/Cargo.toml)
[![Offline First](https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Zero%20Telemetry-brightgreen.svg)](./SECURITY.md)

![NOHALF BENCH — ステージ画面](docs/assets/01-stage-ko.png)

---

## スクリーンショット & デモ

`ui/index.html` の実ピクセルキャプチャは、GitHub Actions（`ubuntu-latest`、Playwright のヘッドレス Chromium）上で [`.github/workflows/screenshots.yml`](./.github/workflows/screenshots.yml) により生成され、`nohalf-bench-screenshots` アーティファクトとしてアップロードされ、[`docs/assets/`](./docs/assets/) に保存されます（ワークフローが自動コミット）。合成・加工した画像は本リポジトリに置きません。

| ファイル | 内容 |
| :--- | :--- |
| `docs/assets/01-stage-ko.png` | ランディングのステージ画面（韓国語）— ローカルモデルの読み込み / 推論サーバーへの接続 |
| `docs/assets/01-stage-en.png` | ランディングのステージ画面（English） |
| `docs/assets/02-baselines-scatter.png` | 34 モデル AA v5.1 基準表 — コスパ（散布図）ビュー |
| `docs/assets/03-baselines-bar.png` | 34 モデル基準表 — 縦棒ビュー |
| `docs/assets/04-baselines-rank.png` | 34 モデル基準表 — 順位ビュー |
| `docs/assets/05-verify-modal.png` | レシートハッシュ検証ダイアログ（SHA-256 整合性検査） |
| `docs/assets/demo.gif` | 同じ実ブラウザセッションを `ffmpeg` で滑らかにつなげたデモ GIF |

![ステージ画面（韓国語）](docs/assets/01-stage-ko.png)
![ステージ画面（English）](docs/assets/01-stage-en.png)
![34 モデル AA v5.1 基準表 — 散布図（コスパ）ビュー](docs/assets/02-baselines-scatter.png)
![34 モデル AA v5.1 基準表 — 縦棒ビュー](docs/assets/03-baselines-bar.png)
![34 モデル AA v5.1 基準表 — 順位ビュー](docs/assets/04-baselines-rank.png)
![レシートハッシュ検証ダイアログ](docs/assets/05-verify-modal.png)

**デモ（実ブラウザ録画 → GIF）:**

![NOHALF BENCH デモ GIF](docs/assets/demo.gif)

---

## なぜ NOHALF BENCH なのか？

今ローカル LLM のベンチマークを回すには、数 GB の Python/PyTorch 依存を入れて、tok/s を歪める喧しいバックグラウンド UI のオーバーヘッドと戦い、誰も信じない未検証のスクリーンショットを共有するのが普通です。

**NOHALF BENCH** はこの三つを小さなネイティブアプリ一つで解決します：

| 機能 | 従来の Python 評価（`lm-eval` など） | ウェブリーダーボード | **NOHALF BENCH** |
| :--- | :---: | :---: | :---: |
| **実行フットプリント** | 数 GB の Python / Conda / CUDA スタック | クラウド専用 | **単一 Rust バイナリ + 単一ファイル HTML UI (~333 KiB)** |
| **測定への干渉** | 手動ターミナルスクリプト | 該当なし | **無干渉クワイエットモード**（実行中は CSS アニメーション停止、キャンバス再描画スキップ、設定書き込みを抑制） |
| **実測の証明** | プレーンテキストログ（改ざんが容易） | 非公開 API | **SHA-256 マークルレシート**（標準 `PublicReceipt`、オフライン検証可能） |
| **ローカルサーバー対応** | エンジンごとに手動 CLI フラグ | なし | **エンジンプリセット 6 種 + 並列ローカルポートスキャン + カスタムモデル ID / API キー** |
| **即時参照** | 生の数値のみ | ローカルモデルなし | **34 モデル基準表 — 30 モデル採点済み / 34 モデル収録**（クラウド 17 + オープン 17、ローカル 4 モデルは未採点） |
| **共有できる出力** | ターミナルのスクリーンショット | ウェブリンク | **1x / 2x / 3x 検証済み PNG カード + HuggingFace マークダウン** |

---

## かんたん使い方（3 ステップ）

**ステップ 1 — 実行する。** デスクトップアプリ（Rust）: `src-tauri` で `cargo tauri build` — Windows（WebView2）・macOS（WKWebView、Apple Silicon + Intel）・Linux（WebKitGTK 4.1）に対応。3 OS 向けのリリースビルドは `v*` タグのプッシュ時に [`.github/workflows/release.yml`](./.github/workflows/release.yml) が作成します（公開前はドラフト）。インストール不要なら `ui/index.html` を最新ブラウザ（Chrome / Edge / Firefox / Safari）で直接開けます。

**ステップ 2 — モデルを入れる。** ステージ画面に `.gguf` ファイル（および `.safetensors`, `.onnx`, `.bin`）をドラッグ＆ドロップするか、ローカルサーバープリセット 6 種（Ollama `:11434`、LM Studio `:1234`、llama.cpp/MLX `:8080`、vLLM/SGLang `:8000`、Tabby/WebUI `:5000`、KoboldCpp `:5001`）を選んで **接続** を押します。OpenAI 互換エンドポイントを直接入力し、任意で Bearer API キーを付けても構いません。

**ステップ 3 — 測定 & 検証。** **今すぐ測定を開始** を押すと、同梱の `NOHALF Sample Eval · 10問`（SHA-256 固定 `data/sample_eval.json`）が実行され、スコア・tok/s・SHA-256 マークルレシートが得られます。サイドバー → **レシートハッシュ検証** で `PublicReceipt` JSON をオフライン検証するか、**レシート JSON を保存** で書き出して `community-runs/` に提出してください。未測定の値は常に `null` で、でっち上げた値は表示されません。

---

## 検証ステータス

この v0.1.0 スナップショットを Linux ビルドコンテナで実際に実行して確認した結果です（2026-12-23）。`.github/workflows/` に定義した GitHub Actions のジョブがプッシュごとに同じゲートを実行します。

| 検査 | 実行方法 | 結果 |
| :--- | :--- | :--- |
| Rust コンパイル | `cargo check --offline`（`src-tauri`、Tauri v2） | **PASS — 警告 0** |
| Rust 単体テスト | Tauri なしで `config` / `crypto` / `netguard` / `preflight` / `runner` をまとめたハーネスで `cargo test` | **18 / 18 PASS** |
| UI スクリプト構文 | `ui/index.html` の `<script>` を抽出 → `node --check`（Node v26.15.1） | **SYNTAX OK** |
| HTML 構造 | タグバランス + 重複 id スキャン | **エラー 0 · 固有 id 167 個** |
| 敵対的 jsdom 再監査 | デスクトップ（Tauri スタブ）+ ブラウザモードの全フロー + v2 回帰（123 アサーション: 悪意ある Import JSON XSS、レシート v2、WCAG コントラスト、モバイル上部バー、i18n） | **123 / 123 PASS**、実行時エラー 0 |
| 多言語 UI チェック（jsdom） | 言語切替 ko/en/ja/zh/es/fr/de — タイトル・プレースホルダー・チャートタイトル・モーダル | **76 / 76 PASS** |
| CI データ / Zero-Lie 不変条件 | `.github/workflows/check.yml` の Python ブロック 2 つをそのまま実行 | **PASS**（基準表 34 = 17 + 17、datasets ↔ UI 同期、catalog ↔ baselines、Zero-Lie ガード、コミュニティレシート 0 件） |
| 機密情報スキャン | 60+ パターン（氏名・ハンドル・メール・電話・ローカルパス・内部名・シークレット） | **作業ツリー 0 件**; コミット履歴も `Initial release v0.1.0` の単一コミットに整理済み（個人メールは残存しない） |
| Tauri リンクを含む完全な `cargo test` | WebKitGTK/GTK のシステムライブラリが必要 | CI `rust-check`（ubuntu-latest / macos-15-intel / windows-latest）で実行 |
| クロスブラウザ スモーク（Chromium / Firefox / WebKit） | `scripts/browser-smoke.mjs` | CI ジョブ `browser-smoke` — Actions タブで確認 |
| 実スクリーンショット + デモ GIF | `.github/workflows/screenshots.yml` | CI アーティファクト `nohalf-bench-screenshots` |

> 実際に実行して確認した項目だけを「検証済み」と表記しています。「CI ジョブ」と書いた行はプッシュごとに GitHub Actions が検査し、最新結果はリポジトリの **Actions** タブ（`check.yml`、`screenshots.yml`）で確認できます。

---

## 主な特徴

- **無干渉クワイエットモード**: ベンチマークを開始すると、NOHALF BENCH は CSS トランジション/アニメーションを無効化し、キャンバスの再描画を止め、ライブ DPR を 1.5 に制限し、`cmd_save_settings` IPC を無動作（`AtomicBool`）にします。これによりバックグラウンドの設定書き込みがローカルエンジン（`llama.cpp`、`Ollama`、`LM Studio`、`vLLM`）と競合しません。
- **正直な 34 モデル基準表（`data/baselines.json` v2.1.1）**:
  - **クラウド 17 + オープンウェイト/ローカル 17 モデル** — **Artificial Analysis Intelligence Index v5.1**（2026-12-18~21 スナップショット）と **Hugging Face Public API**（2026-12-22 スナップショット）に基づく。
  - **ゼロライ・ポリシー**: 未測定のローカルモデルは明示的に `null`（`미측정` / `Unmeasured`）のままにします。でっち上げたスコア、偽の TPS/TTFT、偽のハッシュはありません。`.gguf` ファイルをドロップすると、ファイル名・サイズ・量子化とファイルサイズに基づく VRAM **推定値**（`추정` / `est.` 表記）だけが登録されます — スコアは決して入りません。
  - **AA v5.1 は閲覧専用**: `AA Intelligence Index v5.1` は閲覧できる公式の基準表であり、このアプリが実行できるベンチマークではありません。実行可能なデータセットは **`sample_eval`** だけ — 同梱の 10 問オフライン実測セット（`data/sample_eval.json`、SHA-256 固定）です。測定を開始するとアクティブなデータセットは必ず `sample_eval` に切り替わり、表示されるデータセット名と測定したデータセットが常に一致します。AA のスコアが別のデータセット名の下に表示されることはありません。
  - **4 グループ自動比較 + 全 34 種**: `同クラス`、`1段階上`、`オープン最強`、`クラウド1位`、`全34種` をワンクリックで表示。
- **ローカルもリモートも何でも接続**:
  - **ファイル読み込み**: `.gguf` / `.safetensors` / `.onnx` / `.bin` ファイルをドラッグ＆ドロップして登録します（ファイル名、サイズ、量子化 — WebView は絶対パスを公開しないため UI からファイルのバイトをハッシュしません。Rust ランナーにパスを渡さない限り `model_sha256` は `null` のままです）。
  - **ローカルサーバープリセット 6 種 + 自動スキャン**: `Ollama (:11434)`、`LM Studio (:1234)`、`llama.cpp / MLX (:8080)`、`vLLM / SGLang (:8000)`、`Tabby / WebUI (:5000)`、`KoboldCpp (:5001)`。スキャンはポートごとに 120 ms の生 TCP 事前プローブを行い、`/v1/models` でモデル一覧を取得、Ollama `/api/tags` をフォールバックに使います（接続タイムアウト 250 ms）。
  - **カスタム・リモートエンドポイント**: モデル ID の手動指定と任意の Bearer API キーで、LAN デスクトップ、Docker コンテナ、社内 GPU サーバーに接続できます。
  - **プリフライト**: デスクトップアプリに推定 VRAM 値がある場合、`cmd_preflight` を呼び出してステージ画面に空き RAM / GPU VRAM / 判定（`OK` · `HYBRID` · `OOM_RISK`）を表示します。
- **測定の意味論（明示）**:
  - **デスクトップ（Rust ランナー、SSE ストリーミング）**: `TTFT` = 最初のコンテンツデルタまでの時間、`tok/s` = SSE コンテンツチャンク数 ÷ `(合計 − TTFT)` — チャンク数はトークンの近似であり、サーバーのストリーミング粒度に依存します。レシートは `metric_mode: "sse_decode"` で封印されます。
  - **ブラウザ単体モード**: ストリーミングなしの `chat/completions` を使うため、TTFT を切り分けられません。`tok/s` は **end-to-end**（`usage.completion_tokens / 総経過時間`、プロンプト処理を含む）で、`TTFT` は **未測定（`null`）** として保存されます — 総遅延を TTFT として記録することはありません。レシートは `metric_mode: "browser_e2e"`、`avg_ttft_ms: null` で封印されます。
  - **回答採点**: トークン境界の正規化（完全なトークンまたは数値の一致、Yes/No は先頭トークンであること）。`W` は `Wrong` に、`Yes` は `Yesterday` に、`12` は `120` に、`3` は `3.14` に一致しません。
- **暗号学的整合性（`src-tauri/src/runner.rs` & `crypto.rs`）**:
  - 数 GB の重み向けに **64 KiB** の `BufReader` ウィンドウを持つストリーミング SHA-256 ファイルハッシャ（`sha256_file_zero_copy`）— 実行リクエストに `model_file_path` / `lora_file_path` が含まれるときに使用されます。
  - 設問ごとの **二分マークルルート** + 標準 `PublicReceipt` SHA-256（`v2|<バイト長>:<値>|…`（UTF-8 長さ接頭フィールド 12 個、`receipt_version: 2`; フィールド内 `|` で境界がずれない; 未測定 tps/ttft は `-`; マークル葉/節点は `0x00`/`0x01` でドメイン分離））は、アプリ内の **レシートハッシュ検証** ダイアログ（`cmd_verify_receipt`）または UI の独立 JSON スキーマ検査でオフライン検証できます。
  - **レシート JSON**: 実行後は完全な `PublicReceipt` JSON を状態に保持し、**レシート JSON を保存** で書き出して `community-runs/` に提出できます。
- **洗練されたミニマル UI**:
  - ホワイト & ブラックテーマ、スライド式 `シンプル ↔ 編集` トグル、Excel 風の全高縦列リサイザー、1x/2x/3x PNG 認証カードスタジオ。
  - **5 言語の完全翻訳 UI + 主要ラベル 5 言語**（設定で 10 言語を選択可能）: `ko`、`en`、`ja`、`zh`、`es` はすべてのラベル・トースト・ツールチップ・プレースホルダー・モーダル文言まで完全翻訳済みで、`fr`、`de`、`pt`、`ru`、`vi` は主要ラベルのみ翻訳し、詳細・新規の文言は英語にフォールバックします。README は English ・ 한국어 ・ 日本語 ・ 简体中文 ・ Español の 5 言語で提供されます。
  - ランディングのステージ画面には **「34種の基準表を先に見る」** リンク（言語別に翻訳）があり 34 モデルのチャート・表が常にワンクリック先にあり、ワークスペースには **「← モデル読み込み · 測定」** ボタンで戻れます。
- **v0.1.0 に含まれないもの（予定）**: **非公開 LoRA ハッシュ分離** — Rust ランナーにはソルト付き LoRA コミット経路（`lora_commitment`）があり `cmd_verify_receipt` は任意の `lora_path` を受け取りますが、UI にはまだ LoRA ファイルピッカーがありません。設定スイッチは無効で **Coming Soon** と表示されます。**推移** ビューは AA v5.1 がドメイン別の時系列を公開しておらずアプリにもそのデータがないため、明示的な「未対応」パネルを表示します — 推定曲線は描画しません。

---

## プラットフォーム & ブラウザ対応

| 対象 | エンジン | 状態 |
| :--- | :--- | :--- |
| Windows 10/11 | WebView2（デスクトップ） | 対応 — `rust-check` CI が `windows-latest` で実行、リリースビルドは `release.yml` に定義 |
| macOS（Apple Silicon + Intel） | WKWebView（デスクトップ） | 対応 — ユニバーサルビルド（`aarch64-apple-darwin` + `x86_64-apple-darwin`）を `release.yml` に定義、`rust-check` は `macos-15-intel` で実行 |
| Linux（Wayland & X11） | WebKitGTK 4.1（デスクトップ） | 対応 — CI が `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf` をインストール |
| Chrome / Edge / Firefox / Safari（最新） | 単体 `ui/index.html` | 対応 — `browser-smoke` CI がプッシュごとに Chromium・Firefox・WebKit で読み込みを確認 |

クロスブラウザ補足（すべて標準のフォールバックあり — 特定エンジン依存なし）:

- **WebCrypto（`crypto.subtle`）**: ブラウザ単体モードでレシートを封印・検証するときだけ必要です。最新ブラウザはセキュアコンテキスト（`https://` または `localhost`）で提供し、Chromium・Firefox は `file://` も信頼します。使えない環境（一部の `file://` WebKit コンテキスト等）では「レシートファイルのハッシュを計算できない環境です（WebCrypto 未対応）」と表示し、ハッシュをでっち上げることはありません — デスクトップアプリは Rust で直接ハッシュします。
- **フォルダ選択**: Chrome/Edge は `showDirectoryPicker`、Firefox/Safari は標準の `<input webkitdirectory>` フォルダ入力にフォールバックします。
- **クリップボードへの画像コピー**: `https://` または `localhost` でのみ動作し（`navigator.clipboard`）、それ以外は PNG ダウンロードにフォールバックします。
- **CSS**: `color-mix()` と `100dvh` には `var(--bg)` / `100vh` のフォールバックがあり、レンジスライダーには Firefox 用の `::-moz-range-thumb` ルールがあります。
- **ストレージ**: `localStorage` の読み書きは `try/catch` で包み、ストレージがブロックされる `file://` WebKit コンテキストでも既定値で起動します。

---

## ゼロ GPU & クロスプラットフォームのフットプリント（Linux · Windows · macOS）

NOHALF BENCH はローカル LLM の邪魔をしないよう設計されています：

- **Linux（WebKitGTK — Wayland & X11）**: 起動時に自動で `WEBKIT_DISABLE_DMABUF_RENDERER=1` と `WEBKIT_DISABLE_COMPOSITING_MODE=1` を設定（NVIDIA Wayland/X11 での WebKitGTK 黒画面問題を回避）。`/proc/meminfo`（2 KiB スタックバッファ）から空き RAM を、`/sys/class/drm` から AMD VRAM をサブプロセスなしで読み取ります。設定は `$XDG_CONFIG_HOME/nohalf-bench` に保存されます。
- **Windows（WebView2）**: WebView2 ランタイムに `--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64` を自動的に渡します。RAM は `GlobalMemoryStatusEx`（システムコール 1 回）で読み取ります。
- **macOS（WKWebView — Apple Silicon & Intel）**: Apple Silicon の統合メモリ（約 75% 使用可能）を VRAM プリフライトに自動で反映し、設定は `~/Library/Application Support/nohalf-bench` に保存します。
- **再開可能なチェックポイント & スキーマ互換**: 長時間のローカル実行は設問間に SHA-256 `(モデル + データセット + 重み)` フィンガープリント付きのアトミックな設問別チェックポイント（`run_checkpoint.json`）を保存します。一時停止・キャンセル・サーバー再起動からの復旧後も正確に次の設問から再開し、**同一の暗号学的マークルルート**を封印します。永続化ファイルはすべて `#[serde(default)]` + `schema_version` で非破壊アップグレードに対応します。
- **キャンバスメモリの自動解放**: ウィンドウを最小化するかベンチマークを開始すると、キャンバスのバッキングストアを `1x1` に縮小し、CSS トランジション/アニメーションを停止します。

---

## クイックスタート

### 1. ローカル実行（デスクトップアプリ）

前提条件：Rust 安定ツールチェーン（`rustup`）、Tauri v2 CLI。Linux では `libwebkit2gtk-4.1-dev`、`libgtk-3-dev`、`libayatana-appindicator3-dev`、`librsvg2-dev` もインストールしてください。

```bash
git clone https://github.com/nohalf-lab/nohalf-bench.git
cd nohalf-bench
cargo install tauri-cli --version "^2"   # provides `cargo tauri`
cd src-tauri
cargo test
cargo tauri dev
```

> Tauri CLI がなくても `src-tauri` で `cargo test` / `cargo check` を実行でき、`ui/index.html` をブラウザで直接開くこともできます。

### 2. 最適化リリースバイナリのビルド

```bash
cd src-tauri
cargo tauri build
```

> リリースプロファイルは `opt-level = "z"`、`lto = "fat"`、`codegen-units = 1`、`panic = "abort"`、`strip = "symbols"` を使用し、直接クレートは 5 つだけです：`tauri`、`serde`、`serde_json`、`sha2`、`ureq`（直接の `reqwest` / `chrono` / `hex` / `sysinfo` なし。`tauri` 自体が `tokio` を推移的に依存します）。

### 3. 任意のブラウザで単体 UI をプレビュー

`ui/index.html` を直接開いてください — ビルド手順なし、バンドラーなし、100% オフライン。ブラウザモードでは 34 モデルの基準表、チャート/表、PNG カードスタジオ、ローカルエンドポイント測定（end-to-end tok/s）が動作し、Tauri 専用 IPC（チェックポイントファイル、プリフライト、ポートスキャン、HF 照会 API）はスタブ化または非表示になります。

---

## プロジェクト構成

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

- UI に公開されている IPC コマンド：`cmd_save_settings`、`cmd_set_measure_quiet`、`cmd_cancel_run`、`cmd_get_checkpoint`、`cmd_clear_checkpoint`、`cmd_preflight`、`cmd_run_and_seal`、`cmd_list_endpoint_models`、`cmd_scan_local_endpoints`、`cmd_fetch_hf_model`、`cmd_verify_receipt`。  
  `cmd_load_settings` と `cmd_fetch_remote_json` はバックエンドにありますが v0.1.0 の UI からは呼ばれません（設定は `localStorage` に保存され、保存時に設定ファイルへミラーされます）。

---

## コミュニティ実行記録

レシート検証ダイアログから書き出した封印済み `PublicReceipt` JSON は、Pull Request で `community-runs/<your-handle>/<name>.json` に提出できます。CI が `.github/workflows/check.yml` で全レシートの標準 SHA-256（`receipt_hash`）と必須項目をオフライン検証します。[`community-runs/README.md`](./community-runs/README.md) を参照してください。

---

## ロードマップ（v0.2.0）

- **Hugging Face 公式オープンベンチマーク**: `MMLU-Pro`、`GPQA-Diamond`、`LiveCodeBench`、`IFEval` を自動ダウンロードし SHA-256 で封印して読み込むローダー — ローカルモデルをクラウドモデルと同じ試験問題で測定し直接比較するためのものです。v0.1.0 には含まれず、まだ選択できず、プレビューやプラセボのスコアも表示しません。
- **非公開 LoRA ハッシュ分離** — バックエンドに既にあるソルト付き `lora_commitment` 経路に UI のファイルピッカーを接続。

---

## データ出典 & ライセンス

- **コード**: [MIT](./LICENSE).
- **`data/baselines.json`** は **Artificial Analysis Intelligence Index v5.1**（`sources` に帰属表示、スナップショット 2026-12-18~21）と **Hugging Face Public API** の統計（スナップショット 2026-12-22）から公開ベンチマーク数値をまとめた参照スナップショットです — 各出典の利用規約を尊重してください。Artificial Analysis と Hugging Face は本プロジェクトと関係ありません。
- **`data/sample_eval.json`** は NOHALF LAB のオリジナル（MIT）です。SHA-256 は `data/datasets.json` と `ui/index.html` に固定されています。

---

## コントリビューション & サポート

- バグを見つけた、または検証済みの基準を追加したい場合は、[Issue](https://github.com/nohalf-lab/nohalf-bench/issues/new) を開くか [CONTRIBUTING.md](./CONTRIBUTING.md) をお読みください。
- 無駄のないローカル AI ツールが好きなら、**このリポジトリに Star** を付けるか [GitHub Sponsors](https://github.com/sponsors/nohalf-lab) で開発を支援してください。
- ライセンス: [MIT](./LICENSE)
