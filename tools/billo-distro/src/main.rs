//! billo-distro: the BSE Distribution Center agent (BilloTech).
//! Talks to Billo OS (Supabase RPC) — the same data as billysorrells.com/billotech/distribution/.
use serde_json::{json, Value};
use std::{env, thread, time::Duration};

const DEF_URL: &str = "https://hnzekejoaamsnmtqtwie.supabase.co/rest/v1/rpc/";
// Publishable (public, read/submit-only) key — the same one the dashboard page uses.
const DEF_KEY: &str = "sb_publishable_51ybFNizblfWMqL_qdekcg_kZT7nXHy";

fn rpc(f: &str, body: Value) -> Result<Value, String> {
    let url = env::var("BILLO_RPC_URL").unwrap_or_else(|_| DEF_URL.into());
    let key = env::var("BILLO_KEY").unwrap_or_else(|_| DEF_KEY.into());
    ureq::post(&format!("{url}{f}"))
        .set("apikey", &key)
        .timeout(Duration::from_secs(60))
        .send_json(body)
        .map_err(|e| format!("{f}: {e}"))?
        .into_json::<Value>()
        .map_err(|e| format!("{f}: bad json {e}"))
}

fn s(v: &Value) -> String { match v { Value::String(x) => x.clone(), Value::Null => "—".into(), o => o.to_string() } }
fn n(v: &Value) -> i64 { v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)).or_else(|| v.as_str().and_then(|x| x.parse().ok())).unwrap_or(0) }
fn short(x: i64) -> String { if x >= 1_000_000 { format!("{:.1}M", x as f64 / 1e6) } else if x >= 1_000 { format!("{:.1}K", x as f64 / 1e3) } else { x.to_string() } }
fn bar(pct: i64, w: usize) -> String { let f = ((pct.clamp(0, 100) as usize) * w) / 100; format!("{}{}", "█".repeat(f), "░".repeat(w - f)) }

/// Days from 1970-01-01 for a YYYY-MM-DD string (civil calendar, no deps).
fn days(d: &str) -> Option<i64> {
    let p: Vec<i64> = d.get(0..10)?.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() != 3 { return None; }
    let (y, m, dd) = (if p[1] <= 2 { p[0] - 1 } else { p[0] }, p[1], p[2]);
    let era = y.div_euclid(400); let yoe = y - era * 400;
    let mp = (m + 9) % 12; let doy = (153 * mp + 2) / 5 + dd - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146097 + doe - 719468)
}
fn ymd(z: i64) -> String {
    let z = z + 719468; let era = z.div_euclid(146097); let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365; let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153; let d = doy - (153 * mp + 2) / 5 + 1; let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{:02}-{:02}", yoe + era * 400 + if m <= 2 { 1 } else { 0 }, m, d)
}
fn today() -> i64 { (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs() / 86400) as i64 }

const PLAN: [(i64, &str, &str); 10] = [
    (-21, "Split sheet + producer agreement signed", "nobody can be paid without splits"),
    (-21, "ISRC + UPC assigned, files to distributor", "stores + editorial need time to ingest"),
    (-14, "Register composition with BMI/ASCAP", "register before it is streamed or performed"),
    (-14, "Register composition with The MLC", "unregistered mechanicals sit unmatched"),
    (-7, "SoundExchange: confirm label + artist", "claims expire 3 years from first distribution"),
    (-7, "Spotify editorial pitch", "Release Radar needs 7+ days"),
    (0, "RELEASE DAY", "ads switch on"),
    (3, "72-hour ad read: kill or scale", "kill rule CPC > $0.75 or CTR < 0.5%"),
    (30, "30-day report + spend check", "real numbers replace projections"),
    (90, "LAST SAFE DAY: copyright registration", "17 U.S.C. 412"),
];

fn plan(release: &str) {
    let Some(r) = days(release) else { eprintln!("release date must be YYYY-MM-DD"); return };
    let t = today();
    println!("\nRELEASE PLAN · {release}\n");
    for (off, step, why) in PLAN {
        let d = r + off; let left = d - t;
        let flag = if left < 0 { "  done " } else if left <= 7 { "  NOW  " } else { "       " };
        println!("{flag}{}  {:>4}d  {step}  — {why}", ymd(d), left);
    }
}

fn status() -> Result<(), String> {
    let d = rpc("distribution_center", json!({}))?;
    let k = &d["kpi"];
    println!("\nBSE DISTRIBUTION CENTER · live {}\n", s(&d["at"]).get(0..16).unwrap_or(""));
    println!("  catalog   {:>6}   {} songs · {} videos · {} podcast", n(&k["items"]), n(&k["songs"]), n(&k["videos"]), n(&k["podcast"]));
    println!("  views     {:>6}   your own channels", short(n(&k["views"])));
    println!("  tubi      {:>6}   long-form episodes 22+ min", n(&k["tubi_ready"]));
    println!("  songs ok  {:>6}   of {} ready to ship", n(&k["songs_ready"]), n(&k["songs"]));
    println!("\n  READINESS");
    for x in d["kinds"].as_array().into_iter().flatten() {
        println!("  {:<14} {} {:>3}%  ({})", s(&x["kind"]), bar(n(&x["ready"]), 24), n(&x["ready"]), n(&x["n"]));
    }
    deadlines_from(&d, 8);
    Ok(())
}

fn deadlines_from(d: &Value, max: usize) {
    let mut rows: Vec<(i64, String, String)> = vec![];
    for c in d["compliance"].as_array().into_iter().flatten() {
        if c["due"].is_string() { rows.push((n(&c["days"]), s(&c["due"]), format!("{} — {}{}", s(&c["body"]), s(&c["action"]), if c["seth"] == true { "  [Seth]" } else { "" }))); }
    }
    let r = &d["deadlines"];
    for st in r["steps"].as_array().into_iter().flatten() {
        if n(&st["days"]) >= -3 { rows.push((n(&st["days"]), s(&st["due"]), format!("{}: {}", s(&r["song"]), s(&st["step"])))); }
    }
    rows.sort_by_key(|x| x.0);
    println!("\n  DEADLINES");
    for (dl, due, t) in rows.into_iter().take(max) {
        let mark = if dl <= 14 { "!!" } else if dl <= 45 { " !" } else { "  " };
        println!("  {mark} {:>4}d  {due}  {t}", dl);
    }
    println!();
}

fn deadlines() -> Result<(), String> {
    let d = rpc("distribution_center", json!({}))?;
    deadlines_from(&d, 50);
    println!("  RULES (with sources)");
    for c in d["compliance"].as_array().into_iter().flatten() {
        println!("  • {} / {}: {}\n    → {}\n    source: {}", s(&c["body"]), s(&c["area"]), s(&c["rule"]), s(&c["action"]), s(&c["url"]));
    }
    Ok(())
}

fn catalog(mode: &str) -> Result<(), String> {
    let d = rpc("distribution_center", json!({}))?;
    if mode == "songs" {
        for x in d["songs"].as_array().into_iter().flatten() {
            let holes: Vec<String> = x["holes"].as_array().into_iter().flatten().map(s).collect();
            println!("{} {:>3}%  {:<32} {}", bar(n(&x["ready"]), 10), n(&x["ready"]), s(&x["title"]), holes.join(" · "));
        }
    } else {
        for x in d["top"].as_array().into_iter().flatten() {
            if mode == "tubi" && n(&x["min"]) < 22 { continue; }
            println!("{:>7} views  {:>3} min  {}{}  https://youtu.be/{}", short(n(&x["views"])), n(&x["min"]), s(&x["title"]), if n(&x["min"]) >= 22 { "  [TUBI]" } else { "" }, s(&x["yt"]));
        }
    }
    Ok(())
}

fn submit(song: &str, artist: Option<String>, budget: f64, release: Option<String>) -> Result<(), String> {
    let id = rpc("dc_submit", json!({"p_query": song, "p_artist": artist, "p_budget": budget, "p_release": release}))?;
    let id = id.as_i64().ok_or(format!("submit refused: {id}"))?;
    println!("intake #{id} queued — the Billo OS worker runs every minute");
    for i in 0..36 {
        thread::sleep(Duration::from_secs(10));
        let st = rpc("dc_intake_status", json!({"p_id": id}))?;
        let status = s(&st["status"]);
        if status == "done" || status == "error" {
            let r = &st["result"];
            println!("\n{} — {}", song, status);
            if r["youtube"].is_object() { println!("  YouTube  {} views · {} likes  https://youtu.be/{}", s(&r["youtube"]["views"]), s(&r["youtube"]["likes"]), s(&r["youtube"]["id"])); }
            if r["deezer"].is_object() { println!("  Stores   ISRC {} · UPC {} · {}", s(&r["deezer"]["isrc"]), s(&r["deezer"]["upc"]), s(&r["deezer"]["label"])); } else { println!("  Stores   not found yet"); }
            if let Some(lines) = r["budget"]["lines"].as_array() {
                println!("  Budget   ${}", s(&r["budget"]["total"]));
                for l in lines { if n(&l["usd"]) > 0 { println!("    ${:>6}  {:<26} {}", n(&l["usd"]), s(&l["channel"]), s(&l["basis"])); } }
            }
            for h in r["holes"].as_array().into_iter().flatten() { println!("  HOLE     {}", s(h)); }
            if let Some(rt) = r["release_target"].as_str() { plan(rt); }
            return Ok(());
        }
        if i % 3 == 2 { println!("  …{status}"); }
    }
    Err("still running after 6 minutes; check the dashboard".into())
}

fn watch(every: u64) -> Result<(), String> {
    loop {
        match rpc("distribution_center", json!({})) { Ok(d) => deadlines_from(&d, 12), Err(e) => eprintln!("{e}") }
        thread::sleep(Duration::from_secs(every));
    }
}

fn arg(a: &[String], k: &str) -> Option<String> { a.iter().position(|x| x == k).and_then(|i| a.get(i + 1).cloned()) }

fn main() {
    let a: Vec<String> = env::args().skip(1).collect();
    let cmd = a.first().map(|s| s.as_str()).unwrap_or("status");
    let res = match cmd {
        "status" => status(),
        "deadlines" => deadlines(),
        "catalog" => catalog(if a.iter().any(|x| x == "--tubi") { "tubi" } else if a.iter().any(|x| x == "--songs") { "songs" } else { "top" }),
        "plan" => { plan(a.get(1).map(|s| s.as_str()).unwrap_or("")); Ok(()) }
        "submit" => match a.get(1) {
            Some(song) => submit(song, arg(&a, "--artist"), arg(&a, "--budget").and_then(|b| b.parse().ok()).unwrap_or(1500.0), arg(&a, "--release")),
            None => Err("usage: billo-distro submit \"Song Title\" [--artist A] [--budget 1500] [--release YYYY-MM-DD]".into()),
        },
        "watch" => watch(arg(&a, "--every").and_then(|x| x.parse().ok()).unwrap_or(3600)),
        _ => { println!("billo-distro — BSE Distribution Center agent\n\n  status                     catalog, readiness, next deadlines\n  deadlines                  every deadline + the rule and its source\n  catalog [--tubi|--songs]   top videos / Tubi-ready / songs with holes\n  submit \"Song\" [--artist A] [--budget N] [--release YYYY-MM-DD]\n                             run the full process and print the plan\n  plan YYYY-MM-DD            release countdown for a date (offline)\n  watch [--every SECONDS]    keep checking deadlines (agent mode)\n\nDashboard: https://billysorrells.com/billotech/distribution/"); Ok(()) }
    };
    if let Err(e) = res { eprintln!("error: {e}"); std::process::exit(1); }
}
