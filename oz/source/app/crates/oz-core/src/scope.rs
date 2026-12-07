//! Rules of engagement. Components that touch a target directly only run against
//! targets listed in `oz.scope` (IPs, CIDR ranges, domains — one per line).
use crate::{home::Home, registry::Comp};
use anyhow::{bail, Result};
use std::{fs, net::Ipv4Addr, path::PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub enum Entry { Net(u32, u8), Domain(String) }

pub fn file(h: &Home) -> PathBuf { h.p("oz.scope") }

pub const TEMPLATE: &str = "# Oz scope — targets you own or are authorized in writing to test.\n# One per line: an IP (10.0.0.5), a range (10.0.0.0/24) or a domain (example.com covers its subdomains).\n127.0.0.1\n";

pub fn load(h: &Home) -> Vec<Entry> {
    let text = fs::read_to_string(file(h)).unwrap_or_default();
    text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).filter_map(parse_entry).collect()
}

pub fn parse_entry(s: &str) -> Option<Entry> {
    let s = s.trim().to_ascii_lowercase();
    if let Some((ip, bits)) = s.split_once('/') {
        let ip: Ipv4Addr = ip.parse().ok()?;
        let bits: u8 = bits.parse().ok().filter(|b| *b <= 32)?;
        return Some(Entry::Net(u32::from(ip) & mask(bits), bits));
    }
    if let Ok(ip) = s.parse::<Ipv4Addr>() { return Some(Entry::Net(u32::from(ip), 32)) }
    if is_host(&s) { return Some(Entry::Domain(s.trim_start_matches("*.").to_string())) }
    None
}

fn mask(bits: u8) -> u32 { if bits == 0 { 0 } else { u32::MAX << (32 - bits) } }

fn is_host(s: &str) -> bool {
    s.contains('.') && !s.starts_with('.') && !s.ends_with('.') && s.chars().any(|c| c.is_ascii_alphabetic())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-' || c == '*')
}

/// Does this one target fall inside scope?
pub fn covered(target: &Entry, scope: &[Entry]) -> bool {
    scope.iter().any(|s| match (s, target) {
        (Entry::Net(sn, sb), Entry::Net(tn, tb)) => tb >= sb && (tn & mask(*sb)) == *sn,
        (Entry::Domain(d), Entry::Domain(t)) => t == d || t.ends_with(&format!(".{d}")),
        _ => false,
    })
}

/// Pull the targets out of a command line: anything that reads as an IP, range or hostname
/// (and isn't an existing file), plus every line of an `-iL` target file.
pub fn targets(args: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let a = &args[i];
        if (a == "-iL" || a == "--input-file") && i + 1 < args.len() {
            if let Ok(t) = fs::read_to_string(&args[i + 1]) {
                out.extend(t.split_whitespace().map(String::from));
            }
            i += 2;
            continue;
        }
        if !a.starts_with('-') && !std::path::Path::new(a).exists() {
            for part in a.split(',') {
                let p = part.trim();
                if looks_like_target(p) { out.push(p.to_string()) }
            }
        }
        i += 1;
    }
    out
}

fn looks_like_target(p: &str) -> bool {
    if p.is_empty() { return false }
    let lower = p.to_ascii_lowercase();
    if let Some((a, b)) = lower.split_once('-') {
        if a.parse::<Ipv4Addr>().is_ok() && (b.parse::<Ipv4Addr>().is_ok() || b.parse::<u8>().is_ok()) { return true }
    }
    parse_entry(&lower).is_some()
}

/// Expand "10.0.0.5-20" or "10.0.0.5-10.0.0.20" into its two ends for checking.
fn range_ends(t: &str) -> Option<(Ipv4Addr, Ipv4Addr)> {
    let (a, b) = t.split_once('-')?;
    let start: Ipv4Addr = a.parse().ok()?;
    let end: Ipv4Addr = match b.parse::<Ipv4Addr>() {
        Ok(ip) => ip,
        Err(_) => { let o = start.octets(); Ipv4Addr::new(o[0], o[1], o[2], b.parse().ok()?) }
    };
    Some((start, end))
}

pub fn check(h: &Home, c: &Comp, args: &[String]) -> Result<()> {
    if !c.active || !h.scope_on() { return Ok(()) }
    let scope = load(h);
    if scope.is_empty() {
        bail!("{} touches targets directly, so it only runs against authorized targets. Add them to oz.scope (Settings in Oz Desk, or `oz scope add 10.0.0.0/24`).", c.name)
    }
    let ts = targets(args);
    let mut outside = Vec::new();
    for t in &ts {
        let ok = match range_ends(t) {
            Some((a, b)) => covered(&Entry::Net(u32::from(a), 32), &scope) && covered(&Entry::Net(u32::from(b), 32), &scope),
            None => parse_entry(t).map(|e| covered(&e, &scope)).unwrap_or(false),
        };
        if !ok { outside.push(t.clone()) }
    }
    if !outside.is_empty() {
        bail!("out of scope: {} — add authorized targets with `oz scope add …` or in Settings", outside.join(", "))
    }
    Ok(())
}

pub fn add(h: &Home, entry: &str) -> Result<()> {
    if parse_entry(entry).is_none() { bail!("not an IP, range or domain: {entry}") }
    let f = file(h);
    let mut text = fs::read_to_string(&f).unwrap_or_else(|_| TEMPLATE.to_string());
    if text.lines().any(|l| l.trim().eq_ignore_ascii_case(entry.trim())) { return Ok(()) }
    if !text.ends_with('\n') { text.push('\n') }
    text.push_str(entry.trim());
    text.push('\n');
    fs::write(f, text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sc(v: &[&str]) -> Vec<Entry> { v.iter().filter_map(|s| parse_entry(s)).collect() }
    #[test]
    fn nets_and_domains() {
        let s = sc(&["10.0.0.0/24", "example.com", "127.0.0.1"]);
        assert!(covered(&parse_entry("10.0.0.77").unwrap(), &s));
        assert!(covered(&parse_entry("10.0.0.0/25").unwrap(), &s));
        assert!(!covered(&parse_entry("10.0.0.0/16").unwrap(), &s));
        assert!(!covered(&parse_entry("10.0.1.1").unwrap(), &s));
        assert!(covered(&parse_entry("mail.example.com").unwrap(), &s));
        assert!(!covered(&parse_entry("badexample.com").unwrap(), &s));
        assert!(covered(&parse_entry("127.0.0.1").unwrap(), &s));
    }
    #[test]
    fn pulls_targets() {
        let a: Vec<String> = ["-sV", "-p", "80,443", "10.0.0.5", "--rate", "1000", "scanme.nmap.org"].iter().map(|s| s.to_string()).collect();
        assert_eq!(targets(&a), vec!["10.0.0.5", "scanme.nmap.org"]);
        let r: Vec<String> = vec!["10.0.0.5-20".into()];
        assert_eq!(targets(&r), vec!["10.0.0.5-20"]);
    }
}
