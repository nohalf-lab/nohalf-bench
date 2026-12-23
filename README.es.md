# NOHALF BENCH

**Tarjeta de puntuación de benchmarks para LLM locales, ultraligera, sin interferencias y criptográficamente verificable.**  
Construida con **Rust (Tauri v2)** y una **única UI HTML/Canvas autónoma** — sin Python, sin Node.js, sin Electron, sin telemetría.

**[English](README.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [简体中文](README.zh-CN.md) · [Español](README.es.md)**

Creado y mantenido por **[NoHalf Lab](https://github.com/nohalf-lab)** · [minepick.kr](https://minepick.kr) · [Licencia MIT](./LICENSE)

[![CI](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/check.yml)
[![Screenshots](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml/badge.svg)](https://github.com/nohalf-lab/nohalf-bench/actions/workflows/screenshots.yml)
![Platforms](https://img.shields.io/badge/Platforms-Windows%20%7C%20macOS%20%7C%20Linux-blue.svg)
![UI Languages](https://img.shields.io/badge/UI-5%20full%20%2B%205%20core%20languages-blueviolet.svg)
![Version](https://img.shields.io/badge/version-v0.1.0-lightgrey.svg)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](./LICENSE)
[![Rust + Tauri v2](https://img.shields.io/badge/Stack-Rust%20%2B%20Tauri%20v2-orange.svg)](./src-tauri/Cargo.toml)
[![Offline First](https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Zero%20Telemetry-brightgreen.svg)](./SECURITY.md)

![NOHALF BENCH — pantalla de inicio](docs/assets/01-stage-ko.png)

---

## Capturas y demo

Las capturas de píxeles reales de `ui/index.html` las genera GitHub Actions (`ubuntu-latest`, Chromium headless con Playwright) en [`.github/workflows/screenshots.yml`](./.github/workflows/screenshots.yml), se suben como el artefacto `nohalf-bench-screenshots` y se guardan en [`docs/assets/`](./docs/assets/) (el flujo de trabajo hace el commit automáticamente). Este repositorio no contiene imágenes sintéticas ni compuestas.

| Archivo | Contenido |
| :--- | :--- |
| `docs/assets/01-stage-ko.png` | Pantalla de inicio (coreano) — cargar un modelo local o conectar un servidor de inferencia |
| `docs/assets/01-stage-en.png` | Pantalla de inicio (English) |
| `docs/assets/02-baselines-scatter.png` | Tabla de 34 modelos AA v5.1 — vista de valor (dispersión) |
| `docs/assets/03-baselines-bar.png` | Tabla de 34 modelos — vista de barras verticales |
| `docs/assets/04-baselines-rank.png` | Tabla de 34 modelos — vista de ranking |
| `docs/assets/05-verify-modal.png` | Diálogo Verificar hash del recibo (comprobación de integridad SHA-256) |
| `docs/assets/demo.gif` | Recorrido suave de la misma sesión de navegador real, montado con `ffmpeg` |

![Pantalla de inicio (coreano)](docs/assets/01-stage-ko.png)
![Pantalla de inicio (English)](docs/assets/01-stage-en.png)
![Tabla AA v5.1 de 34 modelos — vista de dispersión (valor)](docs/assets/02-baselines-scatter.png)
![Tabla AA v5.1 de 34 modelos — vista de barras](docs/assets/03-baselines-bar.png)
![Tabla AA v5.1 de 34 modelos — vista de ranking](docs/assets/04-baselines-rank.png)
![Diálogo Verificar hash del recibo](docs/assets/05-verify-modal.png)

**Demo (grabación de navegador real → GIF):**

![NOHALF BENCH GIF de demo](docs/assets/demo.gif)

---

## ¿Por qué NOHALF BENCH?

Hoy, ejecutar benchmarks de LLM locales suele implicar instalar gigabytes de dependencias de Python/PyTorch, pelear con la carga de fondo de una UI ruidosa que distorsiona los tok/s y compartir capturas sin verificar que nadie cree.

**NOHALF BENCH** resuelve los tres problemas con una pequeña app nativa:

| Característica | Evaluación Python tradicional (`lm-eval`, etc.) | Leaderboards web | **NOHALF BENCH** |
| :--- | :---: | :---: | :---: |
| **Huella en ejecución** | Stack Python / Conda / CUDA de varios GB | Solo nube | **Un binario Rust + una UI HTML en un solo archivo (~333 KiB)** |
| **Interferencia en la medición** | Scripts de terminal manuales | N/A | **Modo silencioso sin interferencias** (congela animaciones CSS, omite redibujados del canvas, suprime escrituras de ajustes durante una ejecución) |
| **Prueba de ejecución real** | Logs de texto plano (fáciles de editar) | APIs cerradas | **Recibo Merkle SHA-256** (`PublicReceipt` canónico, verificable sin conexión) |
| **Soporte de servidores locales** | Flags manuales de CLI por motor | Ninguno | **6 presets de motor + escaneo paralelo de puertos locales + ID de modelo / clave API personalizados** |
| **Contexto inmediato** | Solo números crudos | Sin modelos locales | **Catálogo de 34 modelos — 30 con puntaje / 34 catalogados** (17 nube + 17 abiertos; 4 modelos locales sin puntaje) |
| **Salida compartible** | Capturas de terminal | Enlaces web | **Tarjeta PNG verificada 1x / 2x / 3x + Markdown de HuggingFace** |

---

## Uso fácil (3 pasos)

**Paso 1 — Ejecutarlo.** App de escritorio (Rust): `cargo tauri build` en `src-tauri` para Windows (WebView2), macOS (WKWebView, Apple Silicon + Intel) y Linux (WebKitGTK 4.1). Los paquetes de los tres sistemas los produce [`.github/workflows/release.yml`](./.github/workflows/release.yml) al empujar etiquetas `v*` (borradores hasta publicarse). Sin instalación: abre `ui/index.html` directamente en cualquier navegador moderno (Chrome / Edge / Firefox / Safari).

**Paso 2 — Añadir un modelo.** Arrastra un archivo `.gguf` (también `.safetensors`, `.onnx`, `.bin`) a la pantalla de inicio, o elige uno de los 6 presets de servidor local (Ollama `:11434`, LM Studio `:1234`, llama.cpp/MLX `:8080`, vLLM/SGLang `:8000`, Tabby/WebUI `:5000`, KoboldCpp `:5001`) y pulsa **Conectar**; también puedes escribir cualquier endpoint compatible con OpenAI con una clave API Bearer opcional.

**Paso 3 — Medir y verificar.** Pulsa **Empezar a medir ahora** → se ejecuta el conjunto incluido `NOHALF Sample Eval · 10 preguntas` (`data/sample_eval.json`, SHA-256 fijado) → obtienes puntuación, tok/s y un recibo Merkle SHA-256. En la barra lateral → **Verificar hash del recibo** puedes validar un JSON `PublicReceipt` sin conexión, o **Guardar JSON del recibo** para exportarlo a `community-runs/`. Los valores sin medir permanecen en `null`: nunca se inventa nada.

---

## Estado de verificación

Resultados ejecutados realmente en el contenedor de compilación Linux para esta instantánea v0.1.0 (2026-12-23). Los trabajos de GitHub Actions definidos en `.github/workflows/` ejecutan estas mismas compuertas en cada push.

| Comprobación | Cómo se ejecutó | Resultado |
| :--- | :--- | :--- |
| Compilación Rust | `cargo check --offline` (`src-tauri`, Tauri v2) | **PASS — 0 advertencias** |
| Pruebas unitarias Rust | `cargo test` con un arnés sin Tauri (módulos `config` / `crypto` / `netguard` / `preflight` / `runner`) | **18 / 18 PASS** |
| Sintaxis del script de UI | `<script>` extraído de `ui/index.html` → `node --check` (Node v26.15.1) | **SYNTAX OK** |
| Estructura HTML | escaneo de balance de etiquetas + ids duplicados | **0 errores · 167 ids únicos** |
| Reauditoría adversaria jsdom | flujo completo de escritorio (stub Tauri) + modo navegador + regresiones v2 (123 aserciones: XSS por Import JSON malicioso, recibo v2, contraste WCAG, barra superior móvil, i18n) | **123 / 123 PASS**, 0 errores de ejecución |
| Comprobación multilingüe (jsdom) | cambio de idioma ko/en/ja/zh/es/fr/de — títulos, placeholders, gráfico, modales | **76 / 76 PASS** |
| Invariantes de datos CI / Zero-Lie | ejecución literal de los dos bloques Python de `.github/workflows/check.yml` | **PASS** (34 = 17 + 17 referencias; datasets ↔ UI; catálogo ↔ baselines; guardas Zero-Lie; 0 recibos comunitarios) |
| Escaneo de información sensible | más de 60 patrones (nombre, usuario, correo, teléfono, rutas locales, nombres internos, secretos) | **0 coincidencias en el árbol de trabajo**; el historial de git aún contiene 2 commits antiguos con un Gmail personal — reescritura del historial prevista antes de publicar |
| `cargo test` completo con enlace Tauri | requiere librerías del sistema WebKitGTK/GTK | Se ejecuta en CI `rust-check` (ubuntu-latest / macos-latest / windows-latest) |
| Prueba cruzada de navegadores (Chromium / Firefox / WebKit) | `scripts/browser-smoke.mjs` | Trabajo CI `browser-smoke` — ver la pestaña Actions |
| Capturas reales + GIF de demo | `.github/workflows/screenshots.yml` | Artefacto CI `nohalf-bench-screenshots` |

> Solo se marcan como verificadas las filas realmente ejecutadas. Las filas «trabajo CI» las comprueba GitHub Actions en cada push — consulta la pestaña **Actions** del repositorio (`check.yml`, `screenshots.yml`).

---

## Características principales

- **Modo silencioso sin interferencias**: al iniciar un benchmark, NOHALF BENCH desactiva transiciones/animaciones CSS, detiene los redibujados del canvas, limita el DPR en vivo a 1.5 y convierte el IPC `cmd_save_settings` en un no-op (`AtomicBool`), para que las escrituras de ajustes en segundo plano no compitan con tu motor local (`llama.cpp`, `Ollama`, `LM Studio`, `vLLM`).
- **Catálogo honesto de 34 modelos de referencia (`data/baselines.json` v2.1.1)**:
  - **17 modelos en la nube + 17 de pesos abiertos/locales** basados en el **Artificial Analysis Intelligence Index v5.1** (instantánea 2026-12-18~21) y la **Hugging Face Public API** (instantánea 2026-12-22).
  - **Política Cero Mentiras**: los modelos locales sin medir se mantienen explícitamente en `null` (`미측정` / `Unmeasured`). Sin puntuaciones inventadas, sin TPS/TTFT falsos, sin hashes falsos. Soltar un archivo `.gguf` registra su nombre, tamaño, cuantización y una **estimación** de VRAM basada en el tamaño del archivo (etiquetada `추정` / `est.`) — nunca una puntuación.
  - **AA v5.1 es solo de consulta**: `AA Intelligence Index v5.1` es un tablero de referencia oficial que puedes ver, no un benchmark que esta app pueda ejecutar. El único dataset ejecutable es **`sample_eval`** — un conjunto de 10 preguntas sin conexión incluido (`data/sample_eval.json`, SHA-256 fijado). Iniciar una ejecución siempre cambia el dataset activo a `sample_eval`, así que el nombre mostrado siempre coincide con el dataset medido. Una puntuación AA nunca se muestra bajo el nombre de otro dataset.
  - **Comparación automática de 4 grupos + Todos los 34**: vistas con un clic para `Nivel similar`, `Un nivel arriba`, `Top abierto`, `Top nube` y `Todos (34)`.
- **Conecta cualquier cosa, local o remota**:
  - **Importación de archivos**: arrastra y suelta archivos `.gguf` / `.safetensors` / `.onnx` / `.bin` para registrarlos (nombre, tamaño, cuantización — el webview no expone rutas absolutas, así que la UI no hace hash de los bytes del archivo; `model_sha256` queda en `null` a menos que se pase una ruta al runner de Rust).
  - **6 presets de servidor local + escaneo automático**: `Ollama (:11434)`, `LM Studio (:1234)`, `llama.cpp / MLX (:8080)`, `vLLM / SGLang (:8000)`, `Tabby / WebUI (:5000)`, `KoboldCpp (:5001)`. El escaneo hace un pre-sondeo TCP crudo de 120 ms por puerto y luego lista modelos vía `/v1/models` con respaldo en Ollama `/api/tags` (timeout de conexión de 250 ms).
  - **Endpoints personalizados y remotos**: anulación manual del ID de modelo y clave API Bearer opcional para PCs de LAN, contenedores Docker o servidores GPU internos.
  - **Preflight**: cuando la app de escritorio tiene una cifra estimada de VRAM, llama a `cmd_preflight` y muestra RAM libre / VRAM de GPU / veredicto (`OK` · `HYBRID` · `OOM_RISK`) en la pantalla de inicio.
- **Semántica de medición (explícita)**:
  - **Escritorio (runner de Rust, streaming SSE)**: `TTFT` = tiempo hasta el primer delta de contenido; `tok/s` = número de chunks SSE de contenido dividido por `(total − TTFT)` — el conteo de chunks aproxima los tokens y depende de la granularidad de streaming del servidor. Los recibos se sellan con `metric_mode: "sse_decode"`.
  - **Modo navegador independiente**: usa `chat/completions` sin streaming, así que el TTFT no se puede separar. `tok/s` es **de extremo a extremo** (`usage.completion_tokens / tiempo total`, incluido el procesamiento del prompt) y `TTFT` se guarda como **sin medir (`null`)** — nunca como latencia total. Los recibos se sellan con `metric_mode: "browser_e2e"` y `avg_ttft_ms: null`.
  - **Puntuación de respuestas**: normalización por límites de token (coincidencia exacta de token o numérica; Sí/No debe ser el primer token). `W` no coincide con `Wrong`, `Yes` no coincide con `Yesterday`, `12` no coincide con `120`, `3` no coincide con `3.14`.
- **Integridad criptográfica (`src-tauri/src/runner.rs` & `crypto.rs`)**:
  - Hasher SHA-256 de archivos en streaming con ventana `BufReader` de **64 KiB** para pesos de varios GB (`sha256_file_zero_copy`), usado cuando una solicitud de ejecución incluye `model_file_path` / `lora_file_path`.
  - **Raíz Merkle binaria** por pregunta + SHA-256 del `PublicReceipt` canónico (`v2|<longitud>:<valor>|…` (12 campos con prefijo de longitud UTF-8, `receipt_version: 2`; un `|` dentro de un campo ya no desplaza los límites; tps/ttft sin medir se codifican como `-`; hojas/nodos Merkle separados con `0x00`/`0x01`)), verificable sin conexión mediante el diálogo **Verificar hash del recibo** (`cmd_verify_receipt`) o la comprobación de esquema JSON independiente en la UI.
  - **JSON del recibo**: tras una ejecución, el JSON `PublicReceipt` completo se conserva en el estado y puede exportarse con **Guardar JSON del recibo** para enviarlo a `community-runs/`.
- **UI minimalista cuidada**:
  - Temas blanco y negro, interruptor deslizante `Simple ↔ Editar`, redimensionadores verticales de columna a altura completa estilo Excel y un Estudio de Tarjeta PNG de certificación 1x/2x/3x.
  - **UI traducida por completo en 5 idiomas + 5 idiomas de etiquetas principales** (10 idiomas seleccionables en Ajustes): `ko`, `en`, `ja`, `zh`, `es` están completamente traducidos — cada etiqueta, aviso, tooltip, placeholder y texto de modal; `fr`, `de`, `pt`, `ru`, `vi` solo traducen etiquetas principales y recurren al inglés para textos detallados/nuevos. El README está disponible en 5 idiomas: English, 한국어, 日本語, 简体中文, Español.
  - La pantalla de inicio tiene un enlace **«Ver primero la tabla de 34 modelos»** (localizado por idioma) para que el gráfico/tabla de 34 modelos esté siempre a un clic; el área de trabajo tiene un botón **«← Cargar modelo · Medir»** para volver.
- **No incluido en v0.1.0 (planeado)**: **Separación de hash LoRA privado** — el runner de Rust tiene una ruta de compromiso LoRA con sal (`lora_commitment`) y `cmd_verify_receipt` acepta un `lora_path` opcional, pero la UI aún no tiene selector de archivo LoRA. El interruptor de ajustes está desactivado y marcado **Coming Soon**. La vista **Tendencia** muestra un panel explícito de «no disponible» porque AA v5.1 no publica series temporales por dominio y la app no incluye ninguna — no se dibujan curvas estimadas.

---

## Plataformas y navegadores compatibles

| Destino | Motor | Estado |
| :--- | :--- | :--- |
| Windows 10/11 | WebView2 (escritorio) | Compatible — CI `rust-check` se ejecuta en `windows-latest`; build de release definido en `release.yml` |
| macOS (Apple Silicon + Intel) | WKWebView (escritorio) | Compatible — build universal (`aarch64-apple-darwin` + `x86_64-apple-darwin`) definido en `release.yml`; `rust-check` en `macos-latest` |
| Linux (Wayland y X11) | WebKitGTK 4.1 (escritorio) | Compatible — CI instala `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `patchelf` |
| Chrome / Edge / Firefox / Safari (modernos) | `ui/index.html` independiente | Compatible — CI `browser-smoke` carga la página en Chromium, Firefox y WebKit en cada push |

Notas de compatibilidad (todo con alternativa estándar; sin dependencia de un motor concreto):

- **WebCrypto (`crypto.subtle`)**: solo se necesita para sellar/verificar recibos en modo navegador independiente. Los navegadores modernos lo exponen en contextos seguros (`https://` o `localhost`); Chromium y Firefox también consideran fiable `file://`. Si no está disponible (por ejemplo, algunos contextos `file://` de WebKit), la UI muestra «Este entorno no puede calcular hashes (WebCrypto no disponible)» y nunca inventa un hash — la app de escritorio hace el hash en Rust.
- **Selector de carpeta**: Chrome/Edge usan `showDirectoryPicker`; Firefox/Safari recurren al input estándar `<input webkitdirectory>`.
- **Copiar imagen al portapapeles**: requiere `https://` o `localhost` (`navigator.clipboard`); si no, la app descarga el PNG.
- **CSS**: `color-mix()` y `100dvh` tienen respaldo `var(--bg)` / `100vh`, y el deslizador de rango incluye una regla `::-moz-range-thumb` para Firefox.
- **Almacenamiento**: las lecturas/escrituras de `localStorage` están envueltas en `try/catch`, así que los contextos `file://` de WebKit (donde el almacenamiento puede estar bloqueado) arrancan igualmente con valores predeterminados.

---

## Huella cero-GPU y multiplataforma (Linux · Windows · macOS)

NOHALF BENCH está diseñado para no estorbar a tu LLM local:

- **Linux (WebKitGTK — Wayland y X11)**: establece automáticamente `WEBKIT_DISABLE_DMABUF_RENDERER=1` y `WEBKIT_DISABLE_COMPOSITING_MODE=1` al iniciar (evita pantallas negras de WebKitGTK en NVIDIA Wayland/X11). Lee la RAM disponible de `/proc/meminfo` (búfer de pila de 2 KiB) y la VRAM AMD de `/sys/class/drm` sin subprocesos. La configuración se guarda en `$XDG_CONFIG_HOME/nohalf-bench`.
- **Windows (WebView2)**: pasa automáticamente `--disable-gpu --disable-gpu-compositing --disable-background-networking --disable-extensions --disable-sync --no-first-run --js-flags=--max-old-space-size=64` al runtime WebView2. Lee la RAM mediante `GlobalMemoryStatusEx` (1 syscall).
- **macOS (WKWebView — Apple Silicon e Intel)**: contabiliza automáticamente la memoria unificada de Apple Silicon (~75% utilizable) en el preflight de VRAM y guarda la configuración en `~/Library/Application Support/nohalf-bench`.
- **Checkpoints reanudables y compatibilidad de esquema**: las ejecuciones locales largas guardan checkpoints atómicos por pregunta (`run_checkpoint.json`) entre preguntas con una huella SHA-256 `(modelo + dataset + pesos)`. Pausar, cancelar o recuperarse de un reinicio del servidor reanuda desde la siguiente pregunta exacta y sella una **raíz Merkle criptográfica idéntica**. Todos los archivos persistidos usan `#[serde(default)]` + `schema_version` para actualizaciones no disruptivas.
- **Liberación automática de memoria del canvas**: minimizar la ventana o iniciar un benchmark reduce los almacenes del canvas a `1x1` y congela transiciones/animaciones CSS.

---

## Inicio rápido

### 1. Ejecutar en local (app de escritorio)

Requisitos: toolchain estable de Rust (`rustup`) y la CLI de Tauri v2. En Linux instala también `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`.

```bash
git clone https://github.com/nohalf-lab/nohalf-bench.git
cd nohalf-bench
cargo install tauri-cli --version "^2"   # provides `cargo tauri`
cd src-tauri
cargo test
cargo tauri dev
```

> Sin la CLI de Tauri también puedes ejecutar `cargo test` / `cargo check` dentro de `src-tauri`, o abrir `ui/index.html` directamente en un navegador.

### 2. Compilar el binario de release optimizado

```bash
cd src-tauri
cargo tauri build
```

> El perfil de release usa `opt-level = "z"`, `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`, `strip = "symbols"` y solo 5 crates directos: `tauri`, `serde`, `serde_json`, `sha2`, `ureq` (sin `reqwest` / `chrono` / `hex` / `sysinfo` directos; `tauri` a su vez depende de `tokio` de forma transitiva).

### 3. Previsualizar la UI independiente en cualquier navegador

Abre `ui/index.html` directamente — sin paso de build, sin bundler, 100% sin conexión. En modo navegador funcionan el catálogo de 34 modelos, el gráfico/tabla, el estudio de tarjetas PNG y la medición contra un endpoint local (tok/s de extremo a extremo); el IPC exclusivo de Tauri (archivos de checkpoint, preflight, escaneo de puertos, API de consulta HF) queda simulado u oculto.

---

## Arquitectura del proyecto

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

- Comandos IPC expuestos a la UI: `cmd_save_settings`, `cmd_set_measure_quiet`, `cmd_cancel_run`, `cmd_get_checkpoint`, `cmd_clear_checkpoint`, `cmd_preflight`, `cmd_run_and_seal`, `cmd_list_endpoint_models`, `cmd_scan_local_endpoints`, `cmd_fetch_hf_model`, `cmd_verify_receipt`.  
  `cmd_load_settings` y `cmd_fetch_remote_json` existen en el backend pero la UI de v0.1.0 no los llama (los ajustes persisten en `localStorage` y se reflejan en el archivo de configuración al guardar).

---

## Ejecuciones de la comunidad

Los archivos `PublicReceipt` JSON sellados y exportados desde el diálogo de verificación pueden enviarse en `community-runs/<your-handle>/<name>.json` mediante Pull Request. CI valida sin conexión el SHA-256 canónico (`receipt_hash`) y los campos obligatorios de cada recibo en `.github/workflows/check.yml`. Consulta [`community-runs/README.md`](./community-runs/README.md).

---

## Hoja de ruta (v0.2.0)

- **Benchmarks abiertos oficiales de Hugging Face**: cargador con descarga automática y sellado SHA-256 para `MMLU-Pro`, `GPQA-Diamond`, `LiveCodeBench` e `IFEval`, para medir modelos locales con los mismos exámenes que los modelos en la nube y compararlos directamente. No incluido en v0.1.0: todavía no se pueden seleccionar y no se muestra ninguna puntuación de vista previa ni de relleno.
- **Separación de hash LoRA privado** — selector de archivo en la UI para la ruta `lora_commitment` con sal que ya existe en el backend.

---

## Atribución de datos y licencia

- **Código**: [MIT](./LICENSE).
- **`data/baselines.json`** reúne cifras públicas de benchmark del **Artificial Analysis Intelligence Index v5.1** (atribuido en `sources`, instantánea 2026-12-18~21) y estadísticas de la **Hugging Face Public API** (instantánea 2026-12-22). Son instantáneas de referencia — respeta las condiciones de uso de cada fuente; Artificial Analysis y Hugging Face no están afiliados con este proyecto.
- **`data/sample_eval.json`** es original de NOHALF LAB (MIT). Su SHA-256 está fijado en `data/datasets.json` y en `ui/index.html`.

---

## Contribuir y apoyo

- ¿Encontraste un bug o quieres añadir una referencia verificada? Abre un [Issue](https://github.com/nohalf-lab/nohalf-bench/issues/new) o lee [CONTRIBUTING.md](./CONTRIBUTING.md).
- ¿Te gustan las herramientas de IA local sin relleno? **Dale una Star al repositorio** o apoya el desarrollo vía [GitHub Sponsors](https://github.com/sponsors/nohalf-lab).
- Licencia: [MIT](./LICENSE)
