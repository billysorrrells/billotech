//! Components written in Rust inside Oz — no Python, no outside process
//! (FOCA's metadata reading calls the bundled metadata engine).
use crate::home::Home;
use anyhow::{anyhow, bail, Context, Result};
use reqwest::Url;
use serde_json::{json, Value};
use std::{collections::{BTreeMap, BTreeSet}, path::PathBuf, time::Duration};

pub async fn run(name: &str, args: &[String], h: &Home) -> Result<String> {
    let q = args.join(" ");
    match name {
        "dork" => dork(&q, h).await,
        "ahmia" => ahmia(&q, h).await,
        "cve" => cve(&q, h).await,
        "foca" => foca(args, h).await,
        "hibp" => hibp(&q, h).await,
        "w3w" => w3w(&q, h).await,
        _ => bail!("no native component named {name}"),
    }
}

/// HTTP client; routed through Tor when the Tor switch is on.
pub fn client(h: &Home) -> Result<reqwest::Client> {
    let mut b = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Safari/605.1.15")
        .timeout(Duration::from_secs(45));
    if h.tor_on() { b = b.proxy(reqwest::Proxy::all("socks5h://127.0.0.1:9050")?) }
    Ok(b.build()?)
}

// ---------- web search (real results) ----------

/// Real search results for one query: the official Google Programmable Search API or Brave Search API
/// when their keys are set, otherwise DuckDuckGo's lightweight page (ads dropped).
pub async fn search(h: &Home, query: &str, limit: usize) -> Result<Vec<(String, String)>> {
    if let (Some(k), Some(cx)) = (h.key("GOOGLE_CSE_KEY"), h.key("GOOGLE_CSE_ID")) {
        let mut out = Vec::new();
        for start in (1..=limit.min(30)).step_by(10) {
            let u = Url::parse_with_params("https://www.googleapis.com/customsearch/v1", &[("key", k), ("cx", cx), ("q", query), ("start", &start.to_string())])?;
            let v: Value = client(h)?.get(u).send().await?.error_for_status()?.json().await?;
            let items = v["items"].as_array().cloned().unwrap_or_default();
            if items.is_empty() { break }
            for i in items { out.push((i["link"].as_str().unwrap_or("").to_string(), i["title"].as_str().unwrap_or("").to_string())) }
        }
        out.truncate(limit);
        return Ok(out);
    }
    if let Some(k) = h.key("BRAVE_API_KEY") {
        let u = Url::parse_with_params("https://api.search.brave.com/res/v1/web/search", &[("q", query), ("count", &limit.min(20).to_string())])?;
        let v: Value = client(h)?.get(u).header("X-Subscription-Token", k).header("Accept", "application/json").send().await?.error_for_status()?.json().await?;
        return Ok(v["web"]["results"].as_array().into_iter().flatten()
            .map(|r| (r["url"].as_str().unwrap_or("").to_string(), r["title"].as_str().unwrap_or("").to_string())).collect());
    }
    ddg(h, query, limit).await
}

async fn ddg(h: &Home, query: &str, limit: usize) -> Result<Vec<(String, String)>> {
    let resp = client(h)?.post("https://lite.duckduckgo.com/lite/").form(&[("q", query)])
        .send().await?;
    let status = resp.status();
    let body = resp.text().await?;
    if std::env::var("OZ_DEBUG").is_ok() { eprintln!("[search] HTTP {status}, {} bytes, {} result links", body.len(), body.matches("result-link").count()); }
    if !body.contains("result-link") && (status.as_u16() == 202 || body.contains("anomaly")) { bail!("the free search page asked for a browser check (HTTP {status}); add a Google Programmable Search or Brave Search key in Settings for steady results") }
    let mut out = Vec::new();
    let mut rest = body.as_str();
    while let Some(i) = rest.find("class='result-link'") {
        let before = &rest[..i];
        let href = before.rfind("href=\"").map(|s| &before[s + 6..]).and_then(|s| s.split('"').next()).unwrap_or("");
        let after = &rest[i..];
        let title = after.split_once('>').map(|(_, t)| t).and_then(|t| t.split_once("</a>")).map(|(t, _)| t).unwrap_or("");
        let href = href.replace("&amp;", "&");
        if href.starts_with("http") && !href.contains("duckduckgo.com/y.js") && !out.iter().any(|(u, _)| u == &href) {
            out.push((href, unescape(&strip_tags(title))));
            if out.len() >= limit { break }
        }
        rest = &after[20.min(after.len())..];
    }
    Ok(out)
}

fn strip_tags(s: &str) -> String {
    let mut o = String::new(); let mut tag = false;
    for c in s.chars() { match c { '<' => tag = true, '>' => tag = false, _ if !tag => o.push(c), _ => {} } }
    o.split_whitespace().collect::<Vec<_>>().join(" ")
}
fn unescape(s: &str) -> String { s.replace("&amp;", "&").replace("&#x27;", "'").replace("&#39;", "'").replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">") }

async fn dork(d: &str, h: &Home) -> Result<String> {
    let d = d.trim();
    if d.is_empty() { bail!("usage: oz dork DOMAIN   (or any search with operators: oz dork 'site:x.com filetype:pdf')") }
    let queries: Vec<String> = if d.contains(':') || d.contains(' ') { vec![d.to_string()] } else { vec![
        format!("site:{d} filetype:pdf"), format!("site:{d} filetype:docx OR filetype:xlsx OR filetype:pptx"),
        format!("site:{d} inurl:admin OR inurl:login"), format!("site:{d} intitle:\"index of\""),
        format!("site:{d} ext:env OR ext:log OR ext:bak OR ext:sql"), format!("site:*.{d} -www"),
    ]};
    let mut out = String::new();
    for q in queries {
        out += &format!("■ {q}\n");
        match search(h, &q, 15).await {
            Ok(r) if r.is_empty() => out += "  (no results)\n",
            Ok(r) => for (u, t) in r { out += &format!("  {u}\n      {t}\n") },
            Err(e) => out += &format!("  search failed: {e}\n"),
        }
        out += &format!("  google: {}\n\n", Url::parse_with_params("https://www.google.com/search", &[("q", &q)])?);
        tokio::time::sleep(Duration::from_millis(900)).await;
    }
    Ok(out)
}

// ---------- dark web index ----------

async fn ahmia(q: &str, h: &Home) -> Result<String> {
    if q.trim().is_empty() { bail!("usage: oz ahmia WORDS") }
    let c = client(h)?;
    let home = c.get("https://ahmia.fi/").send().await?.text().await?;
    // The search form carries a hidden anti-bot field; read it and send it back.
    let token = home.split("<input type=\"hidden\" name=\"").nth(1).and_then(|s| {
        let (name, rest) = s.split_once('"')?;
        let val = rest.split("value=\"").nth(1)?.split('"').next()?;
        Some((name.to_string(), val.to_string()))
    });
    let mut params = vec![("q".to_string(), q.trim().to_string())];
    if let Some(t) = token { params.push(t) }
    let url = Url::parse_with_params("https://ahmia.fi/search/", &params)?;
    let page = c.get(url.clone()).send().await?.error_for_status()?.text().await?;
    let mut out = String::new();
    let mut n = 0;
    for block in page.split("<li class=\"result\"").skip(1) {
        let title = block.split("<a").nth(1).and_then(|a| a.split_once('>')).and_then(|(_, t)| t.split_once("</a>")).map(|(t, _)| unescape(&strip_tags(t))).unwrap_or_default();
        let onion = block.split("<cite>").nth(1).and_then(|c| c.split_once("</cite>")).map(|(c, _)| strip_tags(c)).unwrap_or_default();
        let desc = block.split("<p>").nth(1).and_then(|p| p.split_once("</p>")).map(|(p, _)| unescape(&strip_tags(p))).unwrap_or_default();
        if onion.is_empty() && title.is_empty() { continue }
        n += 1;
        out += &format!("{n:>3}. {title}\n     {onion}\n     {}\n", desc.chars().take(180).collect::<String>());
    }
    if n == 0 { out += "No results (or the index asked for a browser check).\n" }
    out += &format!("\nfull results: {url}\nOpen .onion addresses with the Tor switch on (Settings) or in Tor Browser.\n");
    Ok(out)
}

// ---------- CVE lookup (public vulnerability database) ----------

async fn cve(q: &str, h: &Home) -> Result<String> {
    // accept `--limit N` anywhere in the query
    let mut limit = 40usize; let mut words = Vec::new(); let mut it = q.split_whitespace();
    while let Some(w) = it.next() {
        if w == "--limit" { limit = it.next().and_then(|n| n.parse().ok()).unwrap_or(40).clamp(1, 2000) } else { words.push(w) }
    }
    let joined = words.join(" "); let q = joined.as_str();
    if q.is_empty() { bail!("usage: oz cve CVE-2024-3094   or   oz cve nginx 1.24 [--limit 40]") }
    let url = if q.to_ascii_uppercase().starts_with("CVE-") {
        Url::parse_with_params("https://services.nvd.nist.gov/rest/json/cves/2.0", &[("cveId", q.to_ascii_uppercase())])?
    } else {
        Url::parse_with_params("https://services.nvd.nist.gov/rest/json/cves/2.0", &[("keywordSearch", q.to_string()), ("resultsPerPage", "2000".to_string())])?
    };
    let mut req = client(h)?.get(url);
    if let Some(k) = h.key("NVD_API_KEY") { req = req.header("apiKey", k) }
    let v: Value = req.send().await?.error_for_status()?.json().await?;
    let total = v["totalResults"].as_u64().unwrap_or(0);
    let mut rows: Vec<(f64, String)> = Vec::new();
    for item in v["vulnerabilities"].as_array().into_iter().flatten() {
        let c = &item["cve"];
        let id = c["id"].as_str().unwrap_or("?");
        let desc = c["descriptions"].as_array().and_then(|d| d.iter().find(|x| x["lang"] == "en")).and_then(|x| x["value"].as_str()).unwrap_or("");
        let m = &c["metrics"];
        let (score, sev) = ["cvssMetricV40", "cvssMetricV31", "cvssMetricV30", "cvssMetricV2"].iter()
            .find_map(|k| m[*k].as_array().and_then(|a| a.first()).map(|x| (x["cvssData"]["baseScore"].as_f64().unwrap_or(0.0), x["cvssData"]["baseSeverity"].as_str().or(x["baseSeverity"].as_str()).unwrap_or("").to_string())))
            .unwrap_or((0.0, "unscored".into()));
        let date = c["published"].as_str().unwrap_or("").get(..10).unwrap_or("");
        rows.push((score, format!("{id:<16} {score:>4.1} {sev:<9} {date}  {}", desc.chars().take(150).collect::<String>())));
    }
    rows.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap_or(std::cmp::Ordering::Equal));
    let mut out = format!("{total} matching CVEs (highest severity first, up to {limit} shown)\n");
    for (_, r) in rows.into_iter().take(limit) { out += &r; out.push('\n') }
    Ok(out)
}

// ---------- FOCA, rebuilt natively ----------

const FOCA_TYPES: &[&str] = &["pdf", "doc", "docx", "xls", "xlsx", "ppt", "pptx", "odt", "ods", "odp", "rtf"];

/// FOCA: find a domain's public documents, download them, read every file's metadata and map
/// the people, emails, software, internal paths, printers and servers they reveal.
/// `oz foca example.com [--limit 30] [--types pdf,docx]`   or   `oz foca --dir ./folder`
async fn foca(args: &[String], h: &Home) -> Result<String> {
    let mut domain = None; let mut dir: Option<PathBuf> = None; let mut limit = 30usize;
    let mut types: Vec<String> = FOCA_TYPES.iter().map(|s| s.to_string()).collect();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--dir" => { dir = args.get(i + 1).map(PathBuf::from); i += 1 }
            "--limit" => { limit = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(limit); i += 1 }
            "--types" => { types = args.get(i + 1).map(|v| v.split(',').map(|s| s.trim().to_lowercase()).collect()).unwrap_or(types); i += 1 }
            a if !a.starts_with('-') => domain = Some(a.trim().trim_start_matches("https://").trim_start_matches("http://").trim_end_matches('/').to_string()),
            _ => {}
        }
        i += 1;
    }
    let mut out = String::new();
    let stamp = chrono::Local::now().format("%Y%m%d-%H%M%S");
    let work = match (&dir, &domain) {
        (Some(d), _) => d.clone(),
        (None, Some(dom)) => {
            let w = h.root.join("data").join("foca").join(format!("{dom}-{stamp}"));
            std::fs::create_dir_all(&w)?;
            out += &format!("■ Finding public documents on {dom}\n");
            let c = client(h)?;
            let mut urls: Vec<String> = Vec::new();
            for t in &types {
                if urls.len() >= limit { break }
                if let Ok(r) = search(h, &format!("site:{dom} filetype:{t}"), 20).await {
                    for (u, _) in r {
                        let lu = u.to_lowercase();
                        if lu.contains(&format!(".{t}")) && !urls.contains(&u) && urls.len() < limit { urls.push(u) }
                    }
                }
                tokio::time::sleep(Duration::from_millis(800)).await;
            }
            out += &format!("  {} documents found\n■ Downloading\n", urls.len());
            let mut got = 0;
            for (n, u) in urls.iter().enumerate() {
                let name = u.split('?').next().unwrap_or(u).rsplit('/').next().unwrap_or("file");
                let safe: String = name.chars().map(|c| if c.is_ascii_alphanumeric() || ".-_".contains(c) { c } else { '_' }).collect();
                match c.get(u).send().await.and_then(|r| r.error_for_status()) {
                    Ok(r) => match r.bytes().await {
                        Ok(b) if b.len() <= 40 * 1024 * 1024 => { std::fs::write(w.join(format!("{:02}-{safe}", n + 1)), &b)?; got += 1 }
                        _ => out += &format!("  skipped (too large or unreadable): {u}\n"),
                    },
                    Err(e) => out += &format!("  failed: {u} ({e})\n"),
                }
            }
            out += &format!("  {got} downloaded to {}\n", w.display());
            w
        }
        _ => bail!("usage: oz foca example.com [--limit 30] [--types pdf,docx]   or   oz foca --dir ./folder"),
    };

    // Read every file's metadata with the bundled metadata engine.
    let meta = tokio::process::Command::new("perl").arg(h.p("vendor/exiftool/exiftool"))
        .args(["-j", "-G1", "-a", "-r", "-q", "-q", "-c", "%+.6f", "--ext", "json"]).arg(&work).output().await.context("metadata engine not found — run ./install.sh")?;
    let files: Vec<Value> = serde_json::from_slice(&meta.stdout).unwrap_or_default();
    if files.is_empty() { out += "No files with metadata to read.\n"; return Ok(out) }

    let mut users: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut software: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut emails: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut paths: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut printers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut servers: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut gps: Vec<(String, String)> = Vec::new();
    let mut dates: Vec<String> = Vec::new();
    let add = |m: &mut BTreeMap<String, BTreeSet<String>>, k: &str, f: &str| { let k = k.trim(); if k.len() > 1 { m.entry(k.to_string()).or_default().insert(f.to_string()); } };
    for f in &files {
        let file = f["SourceFile"].as_str().unwrap_or("?").rsplit('/').next().unwrap_or("?").to_string();
        let Some(obj) = f.as_object() else { continue };
        let (mut lat, mut lon) = (None, None);
        for (k, v) in obj {
            let tag = k.rsplit(':').next().unwrap_or(k);
            let s = match v { Value::String(s) => s.clone(), Value::Number(n) => n.to_string(), Value::Array(a) => a.iter().filter_map(|x| x.as_str()).collect::<Vec<_>>().join("; "), _ => continue };
            match tag {
                "Author" | "LastModifiedBy" | "Last-Modified-By" | "Manager" | "Owner" | "Artist" | "XPAuthor" | "Company" => for p in s.split([';', ',']) { add(&mut users, p, &file) },
                "Creator" if !looks_like_software(&s) => add(&mut users, &s, &file),
                "Creator" | "Producer" | "CreatorTool" | "Software" | "Application" | "AppVersion" | "Generator" => add(&mut software, &s, &file),
                "CreateDate" | "ModifyDate" => dates.push(s.clone()),
                // The computed (Composite) position carries the N/S/E/W sign; prefer it over the raw tag.
                "GPSLatitude" if k.starts_with("Composite:") || lat.is_none() => lat = Some(s.clone()),
                "GPSLongitude" if k.starts_with("Composite:") || lon.is_none() => lon = Some(s.clone()),
                _ => {}
            }
            if tag.to_lowercase().contains("printer") { add(&mut printers, &s, &file) }
            for e in find_emails(&s) { add(&mut emails, &e, &file) }
            for p in find_paths(&s) {
                if let Some(srv) = p.strip_prefix("\\\\").and_then(|r| r.split('\\').next()) { add(&mut servers, srv, &file) }
                add(&mut paths, &p, &file);
            }
            for host in find_hosts(&s) { add(&mut servers, &host, &file) }
        }
        if let (Some(a), Some(b)) = (lat, lon) { gps.push((file.clone(), format!("{a}, {b}"))) }
    }
    dates.sort();
    let section = |title: &str, m: &BTreeMap<String, BTreeSet<String>>| {
        let mut s = format!("\n■ {title} ({})\n", m.len());
        for (k, fs) in m { s += &format!("  {k}   ← {} file(s)\n", fs.len()) }
        s
    };
    out += &format!("\n═══ FOCA map · {} files read ═══", files.len());
    out += &section("People / accounts", &users);
    out += &section("Emails", &emails);
    out += &section("Software and versions", &software);
    out += &section("Internal paths", &paths);
    out += &section("Servers and hosts", &servers);
    out += &section("Printers", &printers);
    out += &format!("\n■ GPS points ({})\n", gps.len());
    for (f, p) in &gps { out += &format!("  {p}   ← {f}\n") }
    if let (Some(a), Some(b)) = (dates.first(), dates.last()) { out += &format!("\n■ Document dates: {a} → {b}\n") }
    let summary = json!({"domain": domain, "folder": work, "files": files.len(), "people": users.keys().collect::<Vec<_>>(),
        "emails": emails.keys().collect::<Vec<_>>(), "software": software.keys().collect::<Vec<_>>(), "paths": paths.keys().collect::<Vec<_>>(),
        "servers": servers.keys().collect::<Vec<_>>(), "printers": printers.keys().collect::<Vec<_>>(), "gps": gps});
    let jf = work.join("foca-map.json");
    std::fs::write(&jf, serde_json::to_string_pretty(&summary)?)?;
    out += &format!("\nsaved: {}\n", jf.display());
    Ok(out)
}

fn looks_like_software(s: &str) -> bool {
    let l = s.to_lowercase();
    ["word", "excel", "powerpoint", "acrobat", "pdf", "office", "writer", "latex", "tex", "distiller", "quartz", "microsoft", "adobe", "libre", "openoffice", "google", "indesign", "illustrator", "photoshop", "version", "®"].iter().any(|w| l.contains(w))
}

fn find_emails(s: &str) -> Vec<String> {
    s.split(|c: char| c.is_whitespace() || "<>()[]{},;:\"'".contains(c))
        .map(|t| t.trim_matches(|c: char| !c.is_ascii_alphanumeric()))
        .filter(|t| { let mut p = t.split('@'); matches!((p.next(), p.next(), p.next()), (Some(a), Some(b), None) if !a.is_empty() && b.contains('.') && !b.starts_with('.') && !b.ends_with('.')) })
        .map(|t| t.to_lowercase()).collect()
}

fn find_paths(s: &str) -> Vec<String> {
    let mut v = Vec::new();
    for t in s.split(['\n', ';', '"']) {
        let t = t.trim();
        let win = t.len() > 3 && t.as_bytes().get(1) == Some(&b':') && t.as_bytes().get(2) == Some(&b'\\');
        if win || t.starts_with("\\\\") || t.starts_with("/Users/") || t.starts_with("/home/") || t.starts_with("/Volumes/") { v.push(t.to_string()) }
    }
    v
}

fn find_hosts(s: &str) -> Vec<String> {
    s.split_whitespace().filter_map(|t| t.split("://").nth(1)).filter_map(|r| r.split(['/', ':', '"', '\'', ')']).next())
        .filter(|h| h.contains('.') && h.len() > 3).map(|h| h.to_lowercase()).collect()
}

// ---------- keyed services ----------

async fn hibp(email: &str, h: &Home) -> Result<String> {
    let key = h.key("HIBP_API_KEY").context("HIBP_API_KEY not set")?;
    let email = email.trim();
    if email.is_empty() { bail!("usage: oz hibp EMAIL") }
    let mut u = Url::parse("https://haveibeenpwned.com/api/v3/breachedaccount/")?;
    u.path_segments_mut().map_err(|_| anyhow!("bad url"))?.pop_if_empty().push(email);
    u.query_pairs_mut().append_pair("truncateResponse", "false");
    let r = client(h)?.get(u).header("hibp-api-key", key).header("user-agent", "Oz").send().await?;
    if r.status() == reqwest::StatusCode::NOT_FOUND { return Ok("No breaches found.".into()) }
    let v: Value = r.error_for_status()?.json().await?;
    let mut out = String::new();
    for b in v.as_array().into_iter().flatten() {
        let data = b["DataClasses"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", ")).unwrap_or_default();
        out += &format!("{:<28} {}  {}\n", b["Name"].as_str().unwrap_or("?"), b["BreachDate"].as_str().unwrap_or("?"), data);
    }
    Ok(out)
}

async fn w3w(q: &str, h: &Home) -> Result<String> {
    let key = h.key("W3W_API_KEY").context("W3W_API_KEY not set")?;
    let q = q.trim();
    if q.is_empty() { bail!("usage: oz w3w LAT,LNG  or  oz w3w word.word.word") }
    let coords: Option<(f64, f64)> = q.split_once(',').and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?)));
    let u = match coords {
        Some((la, lo)) => Url::parse_with_params("https://api.what3words.com/v3/convert-to-3wa", &[("coordinates", format!("{la},{lo}")), ("key", key.to_string())])?,
        None => Url::parse_with_params("https://api.what3words.com/v3/convert-to-coordinates", &[("words", q.trim_start_matches('/').to_string()), ("key", key.to_string())])?,
    };
    let v: Value = client(h)?.get(u).send().await?.error_for_status()?.json().await?;
    Ok(serde_json::to_string_pretty(&v)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scanners() {
        assert_eq!(find_emails("by Jane <jane.doe@corp.example.com>; x@y"), vec!["jane.doe@corp.example.com"]);
        assert_eq!(find_paths("C:\\Users\\jdoe\\Desktop\\q3.docx"), vec!["C:\\Users\\jdoe\\Desktop\\q3.docx"]);
        assert_eq!(find_paths("\\\\FILESRV01\\share\\a.xlsx"), vec!["\\\\FILESRV01\\share\\a.xlsx"]);
        assert_eq!(find_hosts("see https://intranet.corp.local/x"), vec!["intranet.corp.local"]);
        assert!(looks_like_software("Microsoft® Word 2016"));
        assert!(!looks_like_software("Jane Doe"));
    }
}
