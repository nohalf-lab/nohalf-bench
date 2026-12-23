# Community Receipts

Submit verified `PublicReceipt` JSON files sealed by NOHALF BENCH via Pull Request.

## How to export a receipt

1. Run a measurement in the desktop app (or in browser standalone mode against your local OpenAI-compatible endpoint).
2. Open the sidebar → **영수증 해시 검증 / Verify Receipt Hash**.
3. Press **영수증 JSON 저장 / Save Receipt JSON** — a file like `nohalf-receipt-sample_eval-1a2b3c4d.json` is downloaded.

## What the JSON contains (`receipt_version: 2`)

```json
{
  "receipt_version": 2,
  "timestamp_utc": "2026-12-23T04:00:00Z",
  "model_name": "qwen3:30b-a3b",
  "dataset_id": "sample_eval",
  "dataset_sha256": "6ea904a664fbdf40f3dbe569ea92dcc7955479962503a8d97ac3ebb9edb53747",
  "model_sha256": null,
  "lora_commitment": null,
  "merkle_root": "<64 hex>",
  "score_pct": 80.0,
  "avg_tps": 123.4,
  "avg_ttft_ms": 25.5,
  "sample_count": 10,
  "metric_mode": "sse_decode",
  "receipt_hash": "<64 hex>"
}
```

- `metric_mode: "sse_decode"` — desktop SSE streaming: `avg_tps` is decode tok/s (`usage.completion_tokens` when the server reports it, otherwise content chunk count, divided by (total − TTFT)), `avg_ttft_ms` is time to first content delta. When no prompt had a measurable decode interval (fewer than 2 chunks or a < 5 ms window), `avg_tps` is `null` — never a fabricated rate.
- `metric_mode: "browser_e2e"` — browser standalone: `avg_tps` is end-to-end tok/s, `avg_ttft_ms` is `null` (unmeasured).
- `lora_commitment` / `model_sha256` are `null` unless the run supplied a file path to the Rust runner.

## Verification (offline)

`receipt_hash = SHA-256(canonical)` where `canonical` is a **length-prefixed** UTF-8 string
(`receipt_version: 2`). Every field is encoded as `<byte_length>:<value>|`, so a `|` inside
`model_name` or any other field can no longer shift field boundaries:

```text
v2|<byte_len>:<timestamp_utc>|<byte_len>:<model_name>|<byte_len>:<dataset_id>|<byte_len>:<dataset_sha256>|<byte_len>:<model_sha256 or ->|<byte_len>:<lora_commitment or ->|<byte_len>:<merkle_root>|<byte_len>:<score_pct:.1>|<byte_len>:<avg_tps:.1 or ->|<byte_len>:<avg_ttft_ms:.1 or ->|<byte_len>:<sample_count>|<byte_len>:<metric_mode>|
```

- `<byte_len>` is the UTF-8 **byte** length of the value (e.g. `모델` counts as 6 bytes).
- `avg_tps` and `avg_ttft_ms` encode as `-` when `null`; `model_sha256` / `lora_commitment` encode as `-` when absent.
- The Merkle tree over per-prompt leaf digests is domain-separated: leaf = `SHA-256(0x00 || leaf_digest)`, internal node = `SHA-256(0x01 || left || right)`; an odd node is promoted unchanged (RFC 6962), never duplicated.

The same rule is implemented twice and must stay identical:

- `src-tauri/src/runner.rs` → `canonical_receipt_string()` (desktop `cmd_verify_receipt`)
- `ui/index.html` → `canonicalReceiptString()` (browser fallback verification)

`.github/workflows/check.yml` re-computes `receipt_hash` for every `community-runs/**/*.json` on each push/PR and rejects invalid or incomplete files.

## Submitting

1. Fork the repository and add `community-runs/<your-github-handle>/<short-name>.json`.
2. Open a Pull Request — the **Validate community-runs receipts** CI job must pass.
3. One receipt per file; do not edit `receipt_hash` fields.
