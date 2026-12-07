//! Components written in Rust inside Oz — no Python, no outside process.
use crate::home::Home;
use anyhow::{anyhow, bail, Context, Result};
use reqwest::Url;
use serde_json::Value;
use std::time::Duration;

pub async fn run(name: &str, args: &[String], h: &Home) -> Result<String> {
    let q = args.join(" ");
    match name {
        "dork" => dork(&q),
        "ahmia" => {
            if q.is_empty() { bail!("usage: oz ahmia WORDS") }
            Ok(Url::parse_with_params("https://ahmia.fi/search/", &[("q", &q)])?.to_string())
        }
        "hibp" => hibp(&q, h.key("HIBP_API_KEY").context("HIBP_API_KEY not set")?).await,
        "w3w" => w3w(&q, h.key("W3W_API_KEY").context("W3W_API_KEY not set")?).await,
        _ => bail!("no native component named {name}"),
    }
}

fn client() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder().user_agent("Oz").timeout(Duration::from_secs(30)).build()?)
}

pub fn dork(d: &str) -> Result<String> {
    let d = d.trim();
    if d.is_empty() { bail!("usage: oz dork DOMAIN") }
    let queries = [
        format!("site:{d} filetype:pdf"),
        format!("site:{d} filetype:xlsx OR filetype:docx"),
        format!("site:{d} inurl:admin OR inurl:login"),
        format!("site:{d} intitle:\"index of\""),
        format!("site:{d} ext:env OR ext:log OR ext:bak"),
        format!("site:*.{d} -www"),
    ];
    let mut out = String::new();
    for q in queries {
        let u = Url::parse_with_params("https://www.google.com/search", &[("q", &q)])?;
        out += &format!("{q}\n  {u}\n");
    }
    Ok(out)
}

async fn hibp(email: &str, key: &str) -> Result<String> {
    let email = email.trim();
    if email.is_empty() { bail!("usage: oz hibp EMAIL") }
    let mut u = Url::parse("https://haveibeenpwned.com/api/v3/breachedaccount/")?;
    u.path_segments_mut().map_err(|_| anyhow!("bad url"))?.pop_if_empty().push(email);
    u.query_pairs_mut().append_pair("truncateResponse", "false");
    let r = client()?.get(u).header("hibp-api-key", key).send().await?;
    if r.status() == reqwest::StatusCode::NOT_FOUND { return Ok("No breaches found.".into()) }
    let v: Value = r.error_for_status()?.json().await?;
    let mut out = String::new();
    for b in v.as_array().into_iter().flatten() {
        let data = b["DataClasses"].as_array()
            .map(|a| a.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "))
            .unwrap_or_default();
        out += &format!("{:<28} {}  {}\n", b["Name"].as_str().unwrap_or("?"), b["BreachDate"].as_str().unwrap_or("?"), data);
    }
    Ok(out)
}

async fn w3w(q: &str, key: &str) -> Result<String> {
    let q = q.trim();
    if q.is_empty() { bail!("usage: oz w3w LAT,LNG  or  oz w3w word.word.word") }
    let coords: Option<(f64, f64)> = q.split_once(',').and_then(|(a, b)| Some((a.trim().parse().ok()?, b.trim().parse().ok()?)));
    let u = match coords {
        Some((la, lo)) => Url::parse_with_params("https://api.what3words.com/v3/convert-to-3wa",
            &[("coordinates", format!("{la},{lo}")), ("key", key.to_string())])?,
        None => Url::parse_with_params("https://api.what3words.com/v3/convert-to-coordinates",
            &[("words", q.trim_start_matches('/').to_string()), ("key", key.to_string())])?,
    };
    let v: Value = client()?.get(u).send().await?.error_for_status()?.json().await?;
    Ok(serde_json::to_string_pretty(&v)?)
}
