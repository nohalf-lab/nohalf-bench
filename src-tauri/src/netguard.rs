//! Input guards shared by the Tauri IPC commands and the SSE runner.
//!
//! * Hugging Face repo ids are restricted to a strict `org/model` charset so `?`, `#`,
//!   extra `/` or `..` can never be spliced into the API URL.
//! * Remote manifest JSON is restricted to an exact https host allow-list, and redirects are
//!   re-validated hop by hop instead of being followed blindly by the HTTP client.
//! * A Bearer token is never sent over plaintext `http://` to a non-loopback host.

/// Returns true when `host` is a loopback literal (`localhost`, `127.0.0.0/8`, `::1`).
pub fn is_loopback_host(host: &str) -> bool {
    let h = host
        .trim_matches(|c| c == '[' || c == ']')
        .to_ascii_lowercase();
    if h == "localhost" || h == "::1" {
        return true;
    }
    if let Some(rest) = h.strip_prefix("127.") {
        let octets: Vec<&str> = rest.split('.').collect();
        return octets.len() == 3 && octets.iter().all(|p| p.parse::<u8>().is_ok());
    }
    false
}

/// Parses an absolute URL into `(scheme, host, port, path_and_rest)`.
/// Rejects userinfo (`user@host`), whitespace/control characters and backslashes.
pub fn parse_absolute_url(url: &str) -> Result<(String, String, Option<u16>, String), String> {
    let s = url.trim();
    if s.is_empty() || s.len() > 2048 {
        return Err("URL is empty or too long".into());
    }
    if s.chars().any(|c| c.is_control() || c.is_whitespace()) {
        return Err("URL contains whitespace or control characters".into());
    }
    let (scheme, rest) = s
        .split_once("://")
        .ok_or_else(|| "URL must be absolute (scheme://host/...)".to_string())?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return Err(format!("Unsupported URL scheme: {scheme}"));
    }
    let (authority, path) = match rest.find(['/', '?', '#']) {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    if authority.is_empty() {
        return Err("URL host is missing".into());
    }
    if authority.contains('@') {
        return Err("URL userinfo (user@host) is not allowed".into());
    }
    if authority.contains('\\') {
        return Err("Backslashes are not allowed in URLs".into());
    }
    let (host, port) = if authority.starts_with('[') {
        let end = authority
            .find(']')
            .ok_or_else(|| "Malformed IPv6 host".to_string())?;
        let host = authority[..=end].to_string();
        let tail = &authority[end + 1..];
        let port = if let Some(p) = tail.strip_prefix(':') {
            Some(p.parse::<u16>().map_err(|_| "Invalid port".to_string())?)
        } else if tail.is_empty() {
            None
        } else {
            return Err("Malformed URL authority".into());
        };
        (host, port)
    } else {
        match authority.rsplit_once(':') {
            Some((h, p)) => (
                h.to_string(),
                Some(p.parse::<u16>().map_err(|_| "Invalid port".to_string())?),
            ),
            None => (authority.to_string(), None),
        }
    };
    if host.is_empty() {
        return Err("Invalid URL host".into());
    }
    Ok((scheme, host.to_ascii_lowercase(), port, path.to_string()))
}

/// Rejects plaintext `http://` + Bearer token unless the host is loopback.
pub fn guard_bearer_transport(url: &str, api_key: Option<&str>) -> Result<(), String> {
    let has_key = api_key.map(|k| !k.trim().is_empty()).unwrap_or(false);
    if !has_key {
        return Ok(());
    }
    let (scheme, host, _, _) = parse_absolute_url(url)?;
    if scheme == "http" && !is_loopback_host(&host) {
        return Err(format!(
            "Refusing to send an API key over insecure http:// to non-loopback host '{host}' — use https://"
        ));
    }
    Ok(())
}

/// True when the URL is plaintext `http://` to a non-loopback host.
pub fn is_insecure_remote_http(url: &str) -> bool {
    match parse_absolute_url(url) {
        Ok((scheme, host, _, _)) => scheme == "http" && !is_loopback_host(&host),
        Err(_) => false,
    }
}

/// Validates a Hugging Face repo id: exactly `org/model`, safe charset only, max 128 chars.
pub fn validate_hf_repo_id(repo_id: &str) -> Result<String, String> {
    let invalid = || "Invalid Hugging Face repo_id (expected org/model)".to_string();
    let clean = repo_id.trim().trim_matches('/');
    if clean.is_empty() || clean.len() > 128 || clean.contains("..") {
        return Err(invalid());
    }
    if clean.contains('?') || clean.contains('#') || clean.contains('\\') {
        return Err("Invalid Hugging Face repo_id (forbidden characters)".into());
    }
    let mut parts = clean.split('/');
    let org = parts.next().unwrap_or("");
    let model = parts.next().unwrap_or("");
    if parts.next().is_some() || org.is_empty() || model.is_empty() {
        return Err(invalid());
    }
    let safe = |seg: &str| {
        let mut cs = seg.chars();
        match cs.next() {
            Some(c) if c.is_ascii_alphanumeric() => {}
            _ => return false,
        }
        seg.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
    };
    if !safe(org) || !safe(model) {
        return Err("Invalid Hugging Face repo_id (allowed: letters, digits, '.', '-', '_')".into());
    }
    Ok(clean.to_string())
}

/// Allow-list for remote manifest JSON: only https on huggingface.co / raw.githubusercontent.com,
/// no explicit port, no userinfo, no dot-segments. Redirect targets are checked with the same rule.
pub fn validate_remote_json_url(url: &str) -> Result<(), String> {
    let (scheme, host, port, path) = parse_absolute_url(url)?;
    if scheme != "https" {
        return Err("Only https:// manifest URLs are allowed".into());
    }
    if port.is_some() {
        return Err("Explicit ports are not allowed on manifest URLs".into());
    }
    if host != "huggingface.co" && host != "raw.githubusercontent.com" {
        return Err("Only official Hugging Face or GitHub manifest URLs are allowed".into());
    }
    let path_only = path.split(['?', '#']).next().unwrap_or("");
    if path_only.split('/').any(|seg| seg == ".." || seg == ".") || path_only.contains('\\') {
        return Err("Manifest URL path traversal is not allowed".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_hf_repo_id_blocks_injection() {
        assert_eq!(validate_hf_repo_id("deepseek-ai/DeepSeek-V4.1-Flash-1214").unwrap(), "deepseek-ai/DeepSeek-V4.1-Flash-1214");
        assert!(validate_hf_repo_id("org/model?limit=1").is_err());
        assert!(validate_hf_repo_id("org/model#frag").is_err());
        assert!(validate_hf_repo_id("org/model/extra").is_err());
        assert!(validate_hf_repo_id("org/../secret").is_err());
        assert!(validate_hf_repo_id("org").is_err());
        assert!(validate_hf_repo_id("").is_err());
        assert!(validate_hf_repo_id("org/mod el").is_err());
        assert!(validate_hf_repo_id("org/model\"x").is_err());
    }

    #[test]
    fn test_validate_remote_json_url_allowlist() {
        assert!(validate_remote_json_url("https://huggingface.co/datasets/x/resolve/main/m.json").is_ok());
        assert!(validate_remote_json_url("https://raw.githubusercontent.com/nohalf-lab/nohalf-bench/main/x.json").is_ok());
        // scheme downgrade, userinfo, port, lookalike host, path traversal, other hosts
        assert!(validate_remote_json_url("http://huggingface.co/x").is_err());
        assert!(validate_remote_json_url("https://user@huggingface.co/x").is_err());
        assert!(validate_remote_json_url("https://huggingface.co:8443/x").is_err());
        assert!(validate_remote_json_url("https://huggingface.co.evil.tld/x").is_err());
        assert!(validate_remote_json_url("https://huggingface.co/../admin").is_err());
        assert!(validate_remote_json_url("https://evil.example/x").is_err());
        assert!(validate_remote_json_url("https://huggingface.co\\@evil.tld/").is_err());
    }

    #[test]
    fn test_bearer_transport_guard() {
        // loopback http with a key is the normal local-server case and stays allowed
        assert!(guard_bearer_transport("http://127.0.0.1:11434/v1/chat/completions", Some("k")).is_ok());
        assert!(guard_bearer_transport("http://localhost:8080/v1", Some("k")).is_ok());
        assert!(guard_bearer_transport("http://[::1]:8000/v1", Some("k")).is_ok());
        // plaintext http to a remote host must not carry a Bearer token
        assert!(guard_bearer_transport("http://192.168.1.20:8000/v1", Some("k")).is_err());
        assert!(guard_bearer_transport("http://api.example.com/v1", Some("k")).is_err());
        assert!(is_insecure_remote_http("http://10.0.0.5:11434/v1/chat/completions"));
        // https is always fine, and http without a key is not blocked
        assert!(guard_bearer_transport("https://api.example.com/v1", Some("k")).is_ok());
        assert!(guard_bearer_transport("http://api.example.com/v1", None).is_ok());
        assert!(!is_insecure_remote_http("https://api.example.com/v1"));
        assert!(!is_insecure_remote_http("http://127.0.0.1:11434/v1/chat/completions"));
    }
}
