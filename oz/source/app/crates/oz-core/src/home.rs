use anyhow::{Context, Result};
use std::{collections::HashMap, env, fs, path::{Path, PathBuf}};

pub const KEY_NAMES: &[&str] = &[
    "SHODAN_API_KEY", "CENSYS_API_ID", "CENSYS_API_SECRET", "ZOOMEYE_API_KEY", "PL_API_KEY",
    "SH_CLIENT_ID", "SH_CLIENT_SECRET", "W3W_API_KEY", "INTELX_API_KEY", "HIBP_API_KEY", "AISSTREAM_API_KEY", "NVD_API_KEY", "GOOGLE_CSE_KEY", "GOOGLE_CSE_ID", "BRAVE_API_KEY", "OZ_API_TOKEN", "OZ_REPORT_BRAND", "OZ_REPORT_LOGO",
    "OZ_SCOPE_GUARD", "OZ_TOR",
];

/// Settings that are on/off switches rather than keys.
pub const SWITCHES: &[&str] = &["OZ_SCOPE_GUARD", "OZ_TOR"];

/// The Oz folder on disk plus the keys loaded from `oz.keys` and the environment.
pub struct Home {
    pub root: PathBuf,
    keys: HashMap<String, String>,
}

impl Home {
    pub fn discover() -> Result<Self> {
        let root = match env::var("OZ_HOME") {
            Ok(r) => PathBuf::from(r),
            Err(_) => {
                let mut starts = Vec::new();
                if let Ok(e) = env::current_exe().and_then(|e| e.canonicalize()) { starts.push(e) }
                if let Ok(c) = env::current_dir() { starts.push(c) }
                starts.iter()
                    .flat_map(|p| p.ancestors().map(Path::to_path_buf).collect::<Vec<_>>())
                    .find(|d| d.join("vendor").is_dir() && d.join("install.sh").is_file())
                    .context("Oz folder not found. Set OZ_HOME to your Oz folder.")?
            }
        };
        let mut h = Self { root, keys: HashMap::new() };
        h.reload_keys();
        Ok(h)
    }

    pub fn reload_keys(&mut self) {
        self.keys.clear();
        if let Ok(t) = fs::read_to_string(self.keys_file()) {
            for l in t.lines().map(str::trim).filter(|l| !l.starts_with('#')) {
                if let Some((k, v)) = l.split_once('=') {
                    let v = v.trim().trim_matches('"');
                    if !v.is_empty() { self.keys.insert(k.trim().to_string(), v.to_string()); }
                }
            }
        }
        for k in KEY_NAMES {
            if let Ok(v) = env::var(k) { if !v.is_empty() { self.keys.insert(k.to_string(), v); } }
        }
    }

    pub fn keys_file(&self) -> PathBuf {
        let f = self.root.join("oz.keys");
        if !f.exists() { let _ = fs::copy(self.root.join("oz.keys.example"), &f); }
        f
    }
    pub fn p(&self, rel: &str) -> PathBuf { self.root.join(rel) }
    pub fn key(&self, k: &str) -> Option<&str> { self.keys.get(k).map(String::as_str) }
    pub fn keys(&self) -> &HashMap<String, String> { &self.keys }
    pub fn db_path(&self) -> PathBuf { self.root.join("data").join("oz.db") }
    fn switch(&self, k: &str) -> bool { matches!(self.key(k).map(|v| v.to_ascii_lowercase()).as_deref(), Some("on" | "true" | "1" | "yes")) }
    /// Scope guard: off unless the owner turns it on.
    pub fn scope_on(&self) -> bool { self.switch("OZ_SCOPE_GUARD") }
    /// Route every component through Tor (127.0.0.1:9050).
    pub fn tor_on(&self) -> bool { self.switch("OZ_TOR") }

    /// Set a key or switch in oz.keys, keeping every other line.
    pub fn set(&mut self, k: &str, v: &str) -> std::io::Result<()> {
        let f = self.keys_file();
        let text = fs::read_to_string(&f).unwrap_or_default();
        let mut found = false;
        let mut lines: Vec<String> = text.lines().map(|l| {
            if l.split_once('=').map(|(a, _)| a.trim() == k).unwrap_or(false) { found = true; format!("{k}={v}") } else { l.to_string() }
        }).collect();
        if !found { lines.push(format!("{k}={v}")) }
        fs::write(&f, lines.join("\n") + "\n")?;
        self.reload_keys();
        Ok(())
    }
}
