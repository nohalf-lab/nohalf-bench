# Contributing to NOHALF BENCH

## Baseline & Data Integrity Policy
- Never fabricate benchmark scores, TPS, TTFT, pricing, or SHA-256 hashes.
- Unmeasured local models must keep `score_overall: null` in `data/baselines.json`.
- Any change to `data/sample_eval.json` must update the SHA-256 digest in `data/datasets.json` and `SAMPLE_EVAL_SHA256` in `ui/index.html`.
- `data/baselines.json` and `MODEL_CATALOG` in `ui/index.html` must agree on `name`, `provider`↔`tag`, `score_overall`↔`scores.aa_v51`, `tps`↔`speed`, `in_cost`/`out_cost` and `context`. `check.yml` enforces this.
- `AA Intelligence Index v5.1` (`aa_v51`) is browse-only; `sample_eval` is the only runnable dataset. Never copy a measured score into `scores.aa_v51`.
- Receipts follow the canonical string in `community-runs/README.md`; update `runner.rs`, `ui/index.html`, and `check.yml` together if it ever changes.

## Local Verification Before PR
```bash
cd src-tauri
cargo test
cargo check
```

Then run the data/UI invariant script from `.github/workflows/check.yml` locally (Python 3) and validate any receipt JSON you add under `community-runs/`.
