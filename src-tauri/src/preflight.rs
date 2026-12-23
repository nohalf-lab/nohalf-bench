use serde::Serialize;
use std::process::Command;

#[derive(Debug, Serialize)]
pub struct PreflightStatus {
    pub system_ram_free_gb: f64,
    pub gpu_vram_free_gb: Option<f64>,
    pub estimated_need_gb: f64,
    pub verdict: &'static str, // "OK" | "HYBRID" | "OOM_RISK"
}

fn query_nvidia_free_vram_gb() -> Option<f64> {
    let mut cmd = Command::new("nvidia-smi");
    cmd.args(["--query-gpu=memory.free", "--format=csv,noheader,nounits"]);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    let out = cmd.output().ok()?;
    if !out.status.success() {
        return None;
    }
    let text = std::str::from_utf8(&out.stdout).ok()?;
    let mb: f64 = text.lines().next()?.trim().parse().ok()?;
    Some((mb / 1024.0 * 10.0).round() / 10.0)
}

/// Zero-subprocess AMD/DRM VRAM query on Linux via `/sys/class/drm/card*/device/mem_info_vram_*`.
#[cfg(target_os = "linux")]
fn query_linux_amd_free_vram_gb() -> Option<f64> {
    for idx in 0..4 {
        let base = format!("/sys/class/drm/card{idx}/device");
        let total = std::fs::read_to_string(format!("{base}/mem_info_vram_total"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
        let used = std::fs::read_to_string(format!("{base}/mem_info_vram_used"))
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok());
        if let (Some(t), Some(u)) = (total, used) {
            let free = t.saturating_sub(u);
            return Some((free as f64 / 1_073_741_824.0 * 10.0).round() / 10.0);
        }
    }
    None
}

#[cfg(not(target_os = "linux"))]
fn query_linux_amd_free_vram_gb() -> Option<f64> {
    None
}

#[cfg(any(target_os = "linux", test))]
fn parse_proc_meminfo_avail_bytes(content: &str) -> Option<u64> {
    let mut fallback_free: Option<u64> = None;
    for line in content.lines() {
        if let Some(rest) = line.strip_prefix("MemAvailable:") {
            let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
            return Some(kb.saturating_mul(1024));
        }
        if let Some(rest) = line.strip_prefix("MemFree:") {
            if let Some(kb) = rest.split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                fallback_free = Some(kb.saturating_mul(1024));
            }
        }
    }
    fallback_free
}

/// Zero-crate OS-native available RAM query (replaces entire `sysinfo` dependency tree).
#[cfg(target_os = "linux")]
fn query_available_ram_bytes() -> u64 {
    use std::fs::File;
    use std::io::Read;
    let Ok(mut f) = File::open("/proc/meminfo") else {
        return 0;
    };
    let mut buf = [0u8; 2048];
    let Ok(n) = f.read(&mut buf) else {
        return 0;
    };
    std::str::from_utf8(&buf[..n])
        .ok()
        .and_then(parse_proc_meminfo_avail_bytes)
        .unwrap_or(0)
}

#[cfg(target_os = "windows")]
fn query_available_ram_bytes() -> u64 {
    #[repr(C)]
    struct MemoryStatusEx {
        dw_length: u32,
        dw_memory_load: u32,
        ull_total_phys: u64,
        ull_avail_phys: u64,
        ull_total_page_file: u64,
        ull_avail_page_file: u64,
        ull_total_virtual: u64,
        ull_avail_virtual: u64,
        ull_avail_extended_virtual: u64,
    }
    extern "system" {
        fn GlobalMemoryStatusEx(lp_buffer: *mut MemoryStatusEx) -> i32;
    }
    let mut status = MemoryStatusEx {
        dw_length: std::mem::size_of::<MemoryStatusEx>() as u32,
        dw_memory_load: 0,
        ull_total_phys: 0,
        ull_avail_phys: 0,
        ull_total_page_file: 0,
        ull_avail_page_file: 0,
        ull_total_virtual: 0,
        ull_avail_virtual: 0,
        ull_avail_extended_virtual: 0,
    };
    // SAFETY: `status` is properly initialized with `dw_length = size_of::<MemoryStatusEx>()`.
    if unsafe { GlobalMemoryStatusEx(&mut status) } != 0 {
        status.ull_avail_phys
    } else {
        0
    }
}

#[cfg(target_os = "macos")]
fn query_available_ram_bytes() -> u64 {
    let Ok(out) = Command::new("vm_stat").output() else {
        return 0;
    };
    let Ok(text) = std::str::from_utf8(&out.stdout) else {
        return 0;
    };
    let mut page_size: u64 = 16384;
    let mut avail_pages: u64 = 0;
    for line in text.lines() {
        if let Some(pos) = line.find("page size of ") {
            if let Some(ps) = line[pos + 13..].split_whitespace().next().and_then(|s| s.parse::<u64>().ok()) {
                page_size = ps;
            }
        } else if line.starts_with("Pages free:") || line.starts_with("Pages inactive:") || line.starts_with("Pages speculative:") {
            if let Some(num) = line.split(':').nth(1).and_then(|s| s.trim().trim_end_matches('.').parse::<u64>().ok()) {
                avail_pages = avail_pages.saturating_add(num);
            }
        }
    }
    avail_pages.saturating_mul(page_size)
}

#[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
fn query_available_ram_bytes() -> u64 {
    0
}

/// Pure preflight verdict shared by the desktop path and unit tests.
///
/// On Apple Silicon (`unified_memory = true`) system RAM and GPU-usable VRAM are the *same*
/// physical pool, so the host free RAM must never be added on top of the estimated VRAM slice
/// (that double-counted unified memory by 1.75x and labelled OOM-risk models HYBRID).
/// On PCs with a discrete GPU (`unified_memory = false`) VRAM + system RAM may legitimately be
/// combined for a hybrid (partial offload) run.
pub fn decide_preflight_verdict(
    vram_free_gb: Option<f64>,
    ram_free_gb: f64,
    estimated_need_gb: f64,
    unified_memory: bool,
) -> &'static str {
    match vram_free_gb {
        Some(v) if v >= estimated_need_gb + 0.8 => "OK",
        Some(v) if !unified_memory && v + ram_free_gb >= estimated_need_gb + 2.0 => "HYBRID",
        Some(_) if unified_memory && ram_free_gb >= estimated_need_gb + 2.0 => "HYBRID",
        None if ram_free_gb >= estimated_need_gb + 2.0 => "HYBRID",
        _ => "OOM_RISK",
    }
}

pub fn check_vram_preflight(estimated_need_gb: f64) -> PreflightStatus {
    let ram_free_gb = (query_available_ram_bytes() as f64 / 1_073_741_824.0 * 10.0).round() / 10.0;
    let vram_free_detected = query_nvidia_free_vram_gb().or_else(query_linux_amd_free_vram_gb);

    // Apple Silicon uses a single unified memory pool (~75% usable by Metal GPU).
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    let (vram_free, unified_memory) = {
        let mut v = vram_free_detected;
        if v.is_none() && ram_free_gb > 0.0 {
            v = Some((ram_free_gb * 0.75 * 10.0).round() / 10.0);
        }
        (v, true)
    };
    #[cfg(not(all(target_os = "macos", target_arch = "aarch64")))]
    let (vram_free, unified_memory) = (vram_free_detected, false);

    let verdict = decide_preflight_verdict(vram_free, ram_free_gb, estimated_need_gb, unified_memory);

    PreflightStatus {
        system_ram_free_gb: ram_free_gb,
        gpu_vram_free_gb: vram_free,
        estimated_need_gb,
        verdict,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_proc_meminfo() {
        let sample = "MemTotal:       131072000 kB\nMemFree:        10000000 kB\nMemAvailable:   98304000 kB\n";
        assert_eq!(parse_proc_meminfo_avail_bytes(sample), Some(98_304_000 * 1024));
    }

    #[test]
    fn test_apple_silicon_unified_memory_not_double_counted() {
        // 16 GB free RAM on an Apple Silicon Mac → estimated 12.0 GB Metal-usable VRAM slice.
        // The same 16 GB must NOT be added again: a 25 GB model is OOM_RISK, not HYBRID.
        let vram = Some(12.0);
        assert_eq!(decide_preflight_verdict(vram, 16.0, 25.0, true), "OOM_RISK");
        // (old buggy formula v + ram = 28 >= 27 → HYBRID)
        assert_eq!(decide_preflight_verdict(vram, 16.0, 13.0, true), "HYBRID");
        assert_eq!(decide_preflight_verdict(vram, 16.0, 10.0, true), "OK");
        assert_eq!(decide_preflight_verdict(vram, 16.0, 14.5, true), "OOM_RISK");
        // Discrete GPU PCs still combine VRAM + system RAM for partial offload.
        assert_eq!(decide_preflight_verdict(Some(8.0), 32.0, 24.0, false), "HYBRID");
        assert_eq!(decide_preflight_verdict(Some(8.0), 16.0, 30.0, false), "OOM_RISK");
        assert_eq!(decide_preflight_verdict(None, 16.0, 25.0, false), "OOM_RISK");
        assert_eq!(decide_preflight_verdict(None, 16.0, 13.0, false), "HYBRID");
    }
}
