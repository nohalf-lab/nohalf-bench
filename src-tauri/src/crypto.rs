use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

const HEX_LUT: &[u8; 16] = b"0123456789abcdef";

/// Single-allocation hex encoder for 32-byte SHA-256 digests (replaces `hex` crate).
#[inline]
pub fn hex_encode_32(bytes: &[u8; 32]) -> String {
    let mut out = vec![0u8; 64];
    for (i, &b) in bytes.iter().enumerate() {
        out[i * 2] = HEX_LUT[(b >> 4) as usize];
        out[i * 2 + 1] = HEX_LUT[(b & 0x0f) as usize];
    }
    // SAFETY: `out` only contains ASCII hex bytes.
    unsafe { String::from_utf8_unchecked(out) }
}

/// Zero-copy streaming SHA-256 file hasher using a 64 KiB L2-cache-friendly window.
/// Hashes multi-GB `.gguf` / `.safetensors` files without heap growth or L3 cache thrashing.
pub fn sha256_file_zero_copy<P: AsRef<Path>>(path: P) -> io::Result<[u8; 32]> {
    let file = File::open(path)?;
    let mut reader = BufReader::with_capacity(64 * 1024, file);
    let mut hasher = Sha256::new();
    loop {
        let chunk = reader.fill_buf()?;
        let len = chunk.len();
        if len == 0 {
            break;
        }
        hasher.update(chunk);
        reader.consume(len);
    }
    Ok(hasher.finalize().into())
}

#[inline]
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update(data);
    h.finalize().into()
}

/// Domain-separation prefixes (RFC 6962 style) so a leaf digest can never be reinterpreted as
/// an internal node and vice versa.
const MERKLE_LEAF_PREFIX: u8 = 0x00;
const MERKLE_NODE_PREFIX: u8 = 0x01;

#[inline]
fn hash_merkle_leaf(leaf: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([MERKLE_LEAF_PREFIX]);
    h.update(leaf);
    h.finalize().into()
}

#[inline]
fn hash_merkle_node(left: &[u8; 32], right: &[u8; 32]) -> [u8; 32] {
    let mut h = Sha256::new();
    h.update([MERKLE_NODE_PREFIX]);
    h.update(left);
    h.update(right);
    h.finalize().into()
}

/// Binary Merkle root over per-prompt leaves with leaf/node domain separation.
/// Odd nodes are promoted unchanged to the next level (RFC 6962) — never duplicated.
/// `ui/index.html` → `computeMerkleRootHex()` implements the identical construction.
pub fn compute_merkle_root(leaves: &[[u8; 32]]) -> [u8; 32] {
    if leaves.is_empty() {
        return sha256_bytes(b"empty");
    }
    let mut level: Vec<[u8; 32]> = leaves.iter().map(hash_merkle_leaf).collect();
    while level.len() > 1 {
        let len = level.len();
        let mut next: Vec<[u8; 32]> = Vec::with_capacity((len + 1) / 2);
        let mut i = 0usize;
        while i < len {
            if i + 1 < len {
                next.push(hash_merkle_node(&level[i], &level[i + 1]));
            } else {
                next.push(level[i]);
            }
            i += 2;
        }
        level = next;
    }
    level[0]
}

/// Pure `std::time` UTC ISO-8601 formatter (Howard Hinnant's civil-from-days algorithm; replaces `chrono`).
pub fn utc_iso8601_now() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let days = (secs / 86_400) as i64 + 719_468;
    let rem = secs % 86_400;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let doe = (days - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if m <= 2 { y + 1 } else { y };
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;
    format!("{year:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_merkle_domain_separation_and_odd_promotion() {
        let a = [0x11u8; 32];
        let b = [0x22u8; 32];
        // Single leaf is prefixed with 0x00 and is not the bare leaf digest.
        let single = compute_merkle_root(&[a]);
        assert_eq!(single, hash_merkle_leaf(&a));
        assert_ne!(single, a);
        // Two leaves use the 0x01 internal-node prefix.
        let two = compute_merkle_root(&[a, b]);
        assert_eq!(two, hash_merkle_node(&hash_merkle_leaf(&a), &hash_merkle_leaf(&b)));
        // An internal node cannot be passed off as a leaf (no second-preimage ambiguity).
        assert_ne!(compute_merkle_root(&[two]), two);
        // Three leaves: odd last leaf is promoted unchanged, not duplicated.
        let three = compute_merkle_root(&[a, b, a]);
        assert_eq!(three, hash_merkle_node(&two, &hash_merkle_leaf(&a)));
        let four = compute_merkle_root(&[a, b, a, b]);
        assert_ne!(three, four);
    }
}
