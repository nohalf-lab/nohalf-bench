# NOHALF BENCH

**초경량 · 무간섭 · 암호학적으로 검증 가능한 로컬 LLM 벤치마크 스코어카드.**  
**Rust (Tauri v2)**와 **외부 의존 없는 단일 HTML/Canvas UI**로 만들었습니다 — Python 없음, Node.js 없음, Electron 없음, 텔레메트리 없음.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

제작 · 운영: **[NoHalf Lab](https://github.com/nohalf-lab)** · [minepick.kr](https://minepick.kr) · [MIT 라이선스](./LICENSE)

[![CI](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml)
[![Screenshots](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)
![UI Languages](https://img.shields.io/badge/UI-5%20full%20%2B%205%20core%20languages-blueviolet.svg)
![Version](https://img.shields.io/badge/version-v0.1.0-lightgrey.svg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust + Tauri v2](https://img.shields.io/badge/Stack-Rust%20%2B%20Tauri%20v2-orange.svg)](./src-tauri/Cargo.toml)
[![Offline First](https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Zero%20Telemetry-brightgreen.svg)](./SECURITY.md)

![NOHALF BENCH — 첫 화면 스테이지](docs/assets/01-stage-ko.png)

---

## 스크린샷 & 데모

`ui/index.html`의 실물 픽셀 캡처는 GitHub Actions(`ubuntu-latest`, Playwright 기반 헤드리스 Chromium)에서 [`.github/workflows/screenshots.yml`](./.github/workflows/screenshots.yml)로 생성되어 `nohalf-bench-screenshots` 아티팩트로 업로드되고, [`docs/assets/`](./docs/assets/)에 보관됩니다(워크플로가 자동 커밋). 합성·조작 이미지는 이 저장소에 넣지 않습니다.

| 파일 | 내용 |
| :--- | :--- |
| `docs/assets/01-stage-ko.png` | 첫 화면 스테이지 (한국어) — 로컬 모델 파일 불러오기 또는 추론 서버 연결 |
| `docs/assets/01-stage-en.png` | 첫 화면 스테이지 (English) |
| `docs/assets/02-baselines-scatter.png` | 34종 AA v5.1 기준표 — 가성비(산점도) 뷰 |
| `docs/assets/03-baselines-bar.png` | 34종 기준표 — 세로 막대 뷰 |
| `docs/assets/04-baselines-rank.png` | 34종 기준표 — 순위 뷰 |
| `docs/assets/05-verify-modal.png` | 영수증 해시 검증 대화상자 (SHA-256 무결성 검사) |
| `docs/assets/demo.gif` | 같은 실제 브라우저 세션을 `ffmpeg`로 부드럽게 이어 만든 시연 GIF |

![한국어 첫 화면 스테이지](docs/assets/01-stage-ko.png)
![English 첫 화면 스테이지](docs/assets/01-stage-en.png)
![34종 AA v5.1 기준표 — 가성비(산점도) 뷰](docs/assets/02-baselines-scatter.png)
![34종 AA v5.1 기준표 — 세로 막대 뷰](docs/assets/03-baselines-bar.png)
![34종 AA v5.1 기준표 — 순위 뷰](docs/assets/04-baselines-rank.png)
![영수증 해시 검증 대화상자](docs/assets/05-verify-modal.png)

**데모 (실제 브라우저 녹화 → GIF):**

![NOHALF BENCH 시연 GIF](docs/assets/demo.gif)

---

## 왜 NOHALF BENCH인가?

요즘 로컬 LLM 벤치마크를 돌리려면 기가바이트 단위의 Python/PyTorch 의존성을 설치하고, tok/s를 흐리는 시끄러운 백그라운드 UI 오버헤드와 싸우고, 아무도 믿지 않는 인증 없는 스크린샷을 공유하게 됩니다.

**NOHALF BENCH**는 이 세 가지를 작은 네이티브 앱 하나로 해결합니다:

| 기능 | 기존 Python 평가(`lm-eval` 등) | 웹 리더보드 | **NOHALF BENCH** |
| :--- | :---: | :---: | :---: |
| **실행 풋프린트** | 수 GB의 Python / Conda / CUDA 스택 | 클라우드 전용 | **단일 Rust 바이너리 + 단일 파일 HTML UI (~333 KiB)** |
| **측정 간섭** | 수동 터미널 스크립트 | 해당 없음 | **무간섭 저부하 모드** (실행 중 CSS 애니메이션 정지, 캔버스 리드로 생략, 설정 저장 억제) |
| **실측 증명** | 평문 텍스트 로그 (편집 쉬움) | 비공개 API | **SHA-256 머클 영수증** (표준 `PublicReceipt`, 오프라인 검증 가능) |
| **로컬 서버 지원** | 엔진별 수동 CLI 플래그 | 없음 | **엔진 프리셋 6종 + 병렬 로컬 포트 스캔 + 커스텀 모델 ID / API 키** |
| **즉시 참고** | 원시 숫자만 | 로컬 모델 없음 | **34종 기준표 — 30종 점수 수록 / 34종 카탈로그** (클라우드 17 + 오픈 17, 로컬 4종 미채점) |
| **공유 출력** | 터미널 스크린샷 | 웹 링크 | **1x / 2x / 3x 검증 PNG 카드 + HuggingFace 마크다운** |

---

## 쉬운 사용법 (3단계)

**1단계 — 실행하기.** 데스크톱 앱(Rust): `src-tauri`에서 `cargo tauri build` — Windows(WebView2) · macOS(WKWebView, Apple Silicon + Intel) · Linux(WebKitGTK 4.1) 모두 지원합니다. 세 OS 릴리스 빌드는 `v*` 태그 푸시 시 [`.github/workflows/release.yml`](./.github/workflows/release.yml)이 만듭니다(게시 전에는 초안 릴리스). 설치 없이 쓰려면 `ui/index.html`을 최신 브라우저(Chrome / Edge / Firefox / Safari)에서 바로 열면 됩니다.

**2단계 — 모델 넣기.** 스테이지 화면에 `.gguf` 파일(및 `.safetensors`, `.onnx`, `.bin`)을 끌어다 놓거나, 로컬 서버 프리셋 6종(Ollama `:11434`, LM Studio `:1234`, llama.cpp/MLX `:8080`, vLLM/SGLang `:8000`, Tabby/WebUI `:5000`, KoboldCpp `:5001`)을 고르고 **연결**을 누르세요. OpenAI 호환 엔드포인트를 직접 입력하고 Bearer API 키를 붙여도 됩니다.

**3단계 — 측정 & 검증.** **지금 측정 시작**을 누르면 기본 포함된 `NOHALF Sample Eval · 10문항`(SHA-256 고정 `data/sample_eval.json`)이 실행되고 점수 · tok/s · SHA-256 머클 영수증이 생성됩니다. 사이드바 → **영수증 해시 검증**에서 `PublicReceipt` JSON을 오프라인 검증하거나 **영수증 JSON 저장**으로 내보내 `community-runs/`에 제출하세요. 측정하지 않은 값은 항상 `null`이며, 지어낸 값은 표시되지 않습니다.

---

## 검증 상태

이 v0.1.0 스냅샷을 Linux 빌드 컨테이너에서 직접 실행해 확인한 결과입니다(2026-12-23). `.github/workflows/`에 정의된 GitHub Actions 작업이 푸시마다 같은 게이트를 돌립니다.

| 검사 | 실행 방법 | 결과 |
| :--- | :--- | :--- |
| Rust 컴파일 | `cargo check --offline` (`src-tauri`, Tauri v2) | **PASS — 경고 0** |
| Rust 단위 테스트 | Tauri 없이 `config` / `crypto` / `netguard` / `preflight` / `runner` 모듈을 묶은 하네스로 `cargo test` | **18 / 18 PASS** |
| UI 스크립트 문법 | `ui/index.html`의 `<script>` 추출 → `node --check` (Node v26.15.1) | **SYNTAX OK** |
| HTML 구조 | 태그 밸런스 + 중복 id 스캔 | **오류 0 · 고유 id 167개** |
| 적대적 jsdom 재감사 | 데스크톱(Tauri 스텁) + 브라우저 모드 전체 플로우 + v2 회귀(123개 단언: 악성 Import JSON XSS, 영수증 v2, WCAG 대비, 모바일 상단바, i18n) | **123 / 123 PASS**, 런타임 오류 0 |
| 다국어 UI 점검 (jsdom) | 언어 전환 ko/en/ja/zh/es/fr/de — 제목·플레이스홀더·차트 제목·모달 | **76 / 76 PASS** |
| CI 데이터 / Zero-Lie 불변식 | `.github/workflows/check.yml`의 Python 블록 2개를 그대로 실행 | **PASS** (기준표 34 = 17 + 17, datasets ↔ UI 동기화, catalog ↔ baselines, Zero-Lie 가드, 커뮤니티 영수증 0건) |
| 민감정보 스캔 | 60+ 패턴(본명·핸들·이메일·전화·로컬 경로·내부 이름·시크릿) | **작업 트리 0건**; 커밋 히스토리도 `Initial release v0.1.0` 단일 커밋으로 정리(Squash)되어 개인 이메일이 남아 있지 않음 |
| Tauri 링크 포함 전체 `cargo test` | WebKitGTK/GTK 시스템 라이브러리 필요 | CI `rust-check`(ubuntu-latest / macos-15-intel / windows-latest)에서 실행 |
| 크로스 브라우저 스모크 (Chromium / Firefox / WebKit) | `scripts/browser-smoke.mjs` | CI 작업 `browser-smoke` — Actions 탭에서 결과 확인 |
| 실물 스크린샷 + 데모 GIF | `.github/workflows/screenshots.yml` | CI 아티팩트 `nohalf-bench-screenshots` |

> 실제로 실행해 확인한 항목만 검증됨으로 표기합니다. "CI 작업"으로 표시한 행은 푸시마다 GitHub Actions가 검사하며, 최신 실행 결과는 저장소의 **Actions** 탭(`check.yml`, `screenshots.yml`)에서 확인할 수 있습니다.

---

## 핵심 특징

- **무간섭 저부하 모드(Quiet Mode)**: 벤치마크를 시작하면 NOHALF BENCH는 CSS 전환/애니메이션을 끄고, 캔버스 리드로를 멈추고, 실시간 DPR을 1.5로 제한하고, `cmd_save_settings` IPC를 무동작(`AtomicBool`)으로 만들어 백그라운드 설정 저장이 로컬 엔진(`llama.cpp`, `Ollama`, `LM Studio`, `vLLM`)과 경쟁하지 않게 합니다.
- **정직한 34종 기준표 (`data/baselines.json` v2.1.1)**:
  - **클라우드 17 + 오픈웨이트/로컬 17 모델** — **Artificial Analysis Intelligence Index v5.1** (2026-12-18~21 스냅샷)과 **Hugging Face Public API** (2026-12-22 스냅샷) 기준.
  - **제로-라이 정책**: 측정하지 않은 로컬 모델은 명시적으로 `null`(`미측정` / `Unmeasured`)로 둡니다. 지어낸 점수, 가짜 TPS/TTFT, 가짜 해시는 없습니다. `.gguf` 파일을 끌어다 놓으면 이름·크기·양자화와 파일 크기 기반 VRAM **추정치**(`추정` / `est.` 라벨)만 등록됩니다 — 점수는 절대 아니죠.
  - **AA v5.1은 열람 전용**: `AA Intelligence Index v5.1`은 볼 수 있는 공식 기준표이며, 이 앱이 실행할 수 있는 벤치마크가 아닙니다. 실행 가능한 유일한 데이터셋은 **`sample_eval`** — 기본 포함된 10문항 오프라인 실측 세트(`data/sample_eval.json`, SHA-256 고정)입니다. 측정을 시작하면 활성 데이터셋이 항상 `sample_eval`로 전환되어, 표시되는 데이터셋 이름과 측정된 데이터셋이 항상 같습니다. AA 점수가 다른 데이터셋 이름 아래 표시되는 일은 없습니다.
  - **4그룹 자동 비교 + 전체 34종**: `비슷한 급`, `한 단계 위`, `오픈 최강`, `클라우드 1위`, `전체 34종`을 한 번에 봅니다.
- **로컬·원격 무엇이든 연결**:
  - **파일 불러오기**: `.gguf` / `.safetensors` / `.onnx` / `.bin` 파일을 끌어다 놓아 등록합니다 (파일명, 크기, 양자화 — 웹뷰는 절대 경로를 노출하지 않으므로 UI에서 파일 바이트를 해시하지 않으며, Rust 러너에 경로를 넘기지 않는 한 `model_sha256`은 `null`로 유지됩니다).
  - **로컬 서버 프리셋 6종 + 자동 스캔**: `Ollama (:11434)`, `LM Studio (:1234)`, `llama.cpp / MLX (:8080)`, `vLLM / SGLang (:8000)`, `Tabby / WebUI (:5000)`, `KoboldCpp (:5001)`. 스캔은 포트마다 120 ms 원시 TCP 사전 검사 후 `/v1/models`로 모델 목록을 읽고 Ollama `/api/tags`를 폴백으로 씁니다 (연결 타임아웃 250 ms).
  - **커스텀·원격 엔드포인트**: 모델 ID 수동 지정과 선택적 Bearer API 키로 LAN 데스크톱, Docker 컨테이너, 사내 GPU 서버까지 연결합니다.
  - **사전 점검(Preflight)**: 데스크톱 앱에 추정 VRAM 값이 있으면 `cmd_preflight`를 호출해 스테이지 화면에 여유 RAM / GPU VRAM / 판정(`OK` · `HYBRID` · `OOM_RISK`)을 표시합니다.
- **측정 의미론 (명시)**:
  - **데스크톱 (Rust 러너, SSE 스트리밍)**: `TTFT` = 첫 콘텐츠 델타까지의 시간; `tok/s` = SSE 콘텐츠 청크 수 ÷ `(전체 − TTFT)` — 청크 수는 토큰의 근사치이며 서버의 스트리밍 단위에 따라 달라집니다. 영수증은 `metric_mode: "sse_decode"`로 봉인됩니다.
  - **브라우저 단독 모드**: 스트리밍 없는 `chat/completions`를 쓰므로 TTFT를 분리할 수 없습니다. `tok/s`는 **end-to-end**(`usage.completion_tokens / 총 경과`, 프롬프트 처리 포함)이고 `TTFT`는 **미측정(`null`)**으로 저장합니다 — 전체 지연을 TTFT로 저장하지 않습니다. 영수증은 `metric_mode: "browser_e2e"`, `avg_ttft_ms: null`로 봉인됩니다.
  - **정답 채점**: 토큰 경계 정규화(정확한 토큰 또는 숫자 일치, Yes/No는 선두 토큰이어야 함). `W`는 `Wrong`과, `Yes`는 `Yesterday`와, `12`는 `120`과, `3`은 `3.14`와 일치하지 않습니다.
- **암호학적 무결성 (`src-tauri/src/runner.rs` & `crypto.rs`)**:
  - 수 GB 가중치용 **64 KiB** `BufReader` 창을 둔 스트리밍 SHA-256 파일 해셔(`sha256_file_zero_copy`) — 실행 요청에 `model_file_path` / `lora_file_path`가 있을 때 사용됩니다.
  - 문항별 **이진 머클 루트** + 표준 `PublicReceipt` SHA-256 (`v2|<바이트길이>:<값>|…` (UTF-8 길이 접두 필드 12개, `receipt_version: 2`; 필드 안 `|`로 경계가 밀리지 않음; 미측정 tps/ttft는 `-`; 머클 리프/노드 `0x00`/`0x01` 도메인 분리))은 앱 내 **영수증 해시 검증** 대화상자(`cmd_verify_receipt`)나 UI의 독립 JSON 스키마 검사로 오프라인 검증할 수 있습니다.
  - **영수증 JSON**: 측정 뒤 완전한 `PublicReceipt` JSON을 상태에 보관하며 **영수증 JSON 저장**으로 내보내 `community-runs/`에 제출할 수 있습니다.
- **정제된 미니멀 UI**:
  - 화이트 & 블랙 테마, 슬라이딩 `심플 ↔ 편집` 토글, 엑셀식 전체 높이 세로 열 리사이저, 1x/2x/3x PNG 인증 카드 스튜디오.
  - **5개국어 UI 완역 + 핵심 라벨 5개 언어 추가** (설정에서 10개 언어 선택): `ko`, `en`, `ja`, `zh`, `es`는 모든 라벨·토스트·툴팁·플레이스홀더·모달 문구까지 완역했고, `fr`, `de`, `pt`, `ru`, `vi`는 핵심 라벨만 번역하며 상세·신규 문구는 영어로 폴백합니다. README는 English · 한국어 · 日本語 · 简体中文 · Español 5개국어로 제공됩니다.
  - 첫 화면 스테이지에 **"34종 기준표 먼저 보기"** 링크(언어별 번역)가 있어 34종 차트·표가 항상 한 클릭 거리에 있고, 작업 화면에는 **"← 모델 불러오기 · 측정"** 버튼으로 돌아올 수 있습니다.
- **v0.1.0 미포함 (예정)**: **비공개 LoRA 해시 분리** — Rust 러너에는 솔트된 LoRA 커밋 경로(`lora_commitment`)가 있고 `cmd_verify_receipt`는 선택적 `lora_path`를 받지만, UI에는 아직 LoRA 파일 선택기가 없습니다. 설정 스위치는 비활성화되어 있고 **Coming Soon**으로 표시됩니다. **추이** 뷰는 AA v5.1이 도메인별 시계열을 공개하지 않고 앱에 포함된 데이터도 없으므로 명시적 "미지원" 패널을 보여줍니다 — 추정 곡선을 그리지 않습니다.

---

## 플랫폼 & 브라우저 지원

| 대상 | 엔진 | 상태 |
| :--- | :--- | :--- |
| Windows 10/11 | WebView2 (데스크톱) | 지원 — `rust-check` CI가 `windows-latest`에서 실행, 릴리스 빌드는 `release.yml`에 정의 |
| macOS (Apple Silicon + Intel) | WKWebView (데스크톱) | 지원 — 유니버설 빌드(`aarch64-apple-darwin` + `x86_64-apple-darwin`)를 `release.yml`에 정의, `rust-check`가 `macos-15-intel`에서 실행 |
| Linux (Wayland & X11) | WebKitGTK 4.1 (데스크톱) | 지원 — CI가 `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf` 설치 |
| Chrome / Edge / Firefox / Safari (최신) | 단독 `ui/index.html` | 지원 — `browser-smoke` CI가 푸시마다 Chromium · Firefox · WebKit에서 페이지를 로드 |

크로스 브라우저 참고 (모두 표준 폴백이 있어 특정 엔진에 묶이지 않습니다):

- **WebCrypto (`crypto.subtle`)**: 브라우저 단독 모드에서 영수증을 봉인·검증할 때만 필요합니다. 최신 브라우저는 보안 컨텍스트(`https://` 또는 `localhost`)에서 제공하며 Chromium·Firefox는 `file://`도 신뢰합니다. 사용할 수 없는 환경(일부 `file://` WebKit 컨텍스트 등)에서는 "해시를 계산할 수 없는 환경입니다 (WebCrypto 미지원)" 안내를 보여주고 해시를 지어내지 않습니다 — 데스크톱 앱은 Rust에서 직접 해시합니다.
- **폴더 선택**: Chrome/Edge는 `showDirectoryPicker`, Firefox/Safari는 표준 `<input webkitdirectory>` 폴더 입력으로 폴백합니다.
- **클립보드 이미지 복사**: `https://` 또는 `localhost`에서만 동작하며(`navigator.clipboard`), 아니면 PNG 다운로드로 폴백합니다.
- **CSS**: `color-mix()`와 `100dvh`에는 `var(--bg)` / `100vh` 폴백이 있고, 범위 슬라이더에는 Firefox용 `::-moz-range-thumb` 규칙이 있습니다.
- **저장소**: `localStorage` 읽기/쓰기는 `try/catch`로 감싸, 저장소가 막힐 수 있는 `file://` WebKit 컨텍스트에서도 기본값으로 부팅합니다.

---

## 제로-GPU & 크로스플랫폼 풋프린트 (Linux · Windows · macOS)

NOHALF BENCH는 로컬 LLM의 방해가 되지 않도록 설계했습니다:

- **Linux (WebKitGTK — Wayland & X11)**: 시작 시 자동으로 `WEBKIT_DISABLE_DMABUF_RENDERER=1`과 `WEBKIT_DISABLE_COMPOSITING_MODE=1`을 설정합니다 (NVIDIA Wayland/X11 WebKitGTK 검은 화면 문제 회피). `/proc/meminfo`(2 KiB 스택 버퍼)로 여유 RAM을, `/sys/class/drm`으로 AMD VRAM을 서브프로세스 없이 읽습니다. 설정은 `$XDG_CONFIG_HOME/nohalf-bench`에 저장됩니다.
- **Windows (WebView2)**: WebView2 런타임에 `--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64`를 자동으로 전달합니다. RAM은 `GlobalMemoryStatusEx`(시스템 콜 1회)로 읽습니다.
- **macOS (WKWebView — Apple Silicon & Intel)**: Apple Silicon 통합 메모리(~75% 사용 가능)를 VRAM 사전 점검에 자동 반영하고, 설정은 `~/Library/Application Support/nohalf-bench`에 저장합니다.
- **이어하기 체크포인트 & 스키마 호환**: 긴 로컬 실행은 문항 사이에 SHA-256 `(모델 + 데이터셋 + 가중치)` 지문이 붙은 원자적 문항별 체크포인트(`run_checkpoint.json`)를 저장합니다. 일시정지·취소·서버 재시작 복구 후에도 정확히 다음 문항부터 이어서 **동일한 암호학적 머클 루트**를 봉인합니다. 모든 영속 파일은 `#[serde(default)]` + `schema_version`으로 비파괴 업그레이드를 지원합니다.
- **캔버스 메모리 자동 해제**: 창을 최소화하거나 벤치마크를 시작하면 캔버스 백스토어를 `1x1`로 줄이고 CSS 전환/애니메이션을 정지합니다.

---

## 빠른 시작

### 1. 로컬 실행 (데스크톱 앱)

필요 조건: Rust 안정 툴체인(`rustup`), Tauri v2 CLI. Linux에서는 `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`도 설치하세요.

```bash
git clone https://github.com/nohalf-lab/nohalf-bench.git
cd nohalf-bench
cargo install tauri-cli --version "^2"   # provides `cargo tauri`
cd src-tauri
cargo test
cargo tauri dev
```

> Tauri CLI 없이도 `src-tauri`에서 `cargo test` / `cargo check`를 실행하거나 `ui/index.html`을 브라우저에서 바로 열 수 있습니다.

### 2. 최적화 릴리스 바이너리 빌드

```bash
cd src-tauri
cargo tauri build
```

> 릴리스 프로필은 `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"`를 쓰고 직접 크레이트는 5개뿐입니다: `tauri`, `serde`, `serde_json`, `sha2`, `ureq` (직접 `reqwest` / `chrono` / `hex` / `sysinfo` 없음; `tauri` 자체가 `tokio`를 간접 의존합니다).

### 3. 어떤 브라우저에서든 단독 UI 미리보기

`ui/index.html`을 바로 여세요 — 빌드 단계 없음, 번들러 없음, 100% 오프라인. 브라우저 모드에서는 34종 기준표, 차트/표, PNG 카드 스튜디오, 로컬 엔드포인트 측정(end-to-end tok/s)이 동작하고, Tauri 전용 IPC(체크포인트 파일, 사전 점검, 포트 스캔, HF 조회 API)는 스텁 처리되거나 숨겨집니다.

---

## 프로젝트 구조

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

- UI에 노출된 IPC 명령: `cmd_save_settings`, `cmd_set_measure_quiet`, `cmd_cancel_run`, `cmd_get_checkpoint`, `cmd_clear_checkpoint`, `cmd_preflight`, `cmd_run_and_seal`, `cmd_list_endpoint_models`, `cmd_scan_local_endpoints`, `cmd_fetch_hf_model`, `cmd_verify_receipt`.  
  `cmd_load_settings`와 `cmd_fetch_remote_json`은 백엔드에 있지만 v0.1.0 UI에서 호출하지 않습니다 (설정은 `localStorage`에 저장되고 저장 시 설정 파일로 미러링됩니다).

---

## 커뮤니티 실행 기록

영수증 검증 대화상자에서 내보낸 봉인된 `PublicReceipt` JSON은 Pull Request로 `community-runs/<your-handle>/<name>.json`에 제출할 수 있습니다. CI가 `.github/workflows/check.yml`에서 모든 영수증의 표준 SHA-256(`receipt_hash`)과 필수 필드를 오프라인으로 검증합니다. [`community-runs/README.md`](./community-runs/README.md) 참고.

---

## 로드맵 (v0.2.0)

- **Hugging Face 공식 오픈 벤치마크**: `MMLU-Pro`, `GPQA-Diamond`, `LiveCodeBench`, `IFEval`을 자동 다운로드하고 SHA-256으로 봉인해 불러오는 로더 — 로컬 모델을 클라우드 모델과 같은 시험지로 측정해 직접 비교하기 위한 목적입니다. v0.1.0에는 포함되지 않으며, 아직 선택할 수 없고 미리보기·플레이스홀더 점수도 표시하지 않습니다.
- **비공개 LoRA 해시 분리** — 이미 백엔드에 있는 솔트된 `lora_commitment` 경로에 UI 파일 선택기를 연결.

---

## 데이터 출처 & 라이선스

- **코드**: [MIT](./LICENSE).
- **`data/baselines.json`**은 **Artificial Analysis Intelligence Index v5.1**(`sources`에 속성 표시, 스냅샷 2026-12-18~21)과 **Hugging Face Public API** 통계(스냅샷 2026-12-22)에서 공개 벤치마크 수치를 모은 참조 스냅샷입니다 — 각 출처의 이용 약관을 존중해 주세요. Artificial Analysis와 Hugging Face는 이 프로젝트와 무관합니다.
- **`data/sample_eval.json`**은 NOHALF LAB의 자체 제작물(MIT)입니다. SHA-256은 `data/datasets.json`과 `ui/index.html`에 고정되어 있습니다.

---

## 기여 & 지원

- 버그를 찾았거나 검증된 기준선을 추가하려면 [Issue](https://github.com/nohalf-lab/nohalf-bench/issues/new)를 열거나 [CONTRIBUTING.md](./CONTRIBUTING.md)를 읽어 주세요.
- 군더더기 없는 로컬 AI 도구가 좋다면 **저장소에 Star**를 주거나 [GitHub Sponsors](https://github.com/sponsors/nohalf-lab)로 개발을 후원해 주세요.
- 라이선스: [MIT](./LICENSE)
