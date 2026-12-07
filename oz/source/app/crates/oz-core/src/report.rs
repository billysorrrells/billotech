//! Case reports: every run in a case as a branded HTML deliverable, Markdown, JSON or CSV.
use crate::{home::Home, store::Row};
use anyhow::{bail, Result};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

fn code(r: &Row) -> String { r.code.map(|c| c.to_string()).unwrap_or_else(|| "—".into()) }

/// White-label: your company name and logo on the HTML report (Pro). Set OZ_REPORT_BRAND and
/// OZ_REPORT_LOGO (path to a PNG, JPG or SVG) in Settings.
#[derive(Default, Clone)]
pub struct Brand { pub name: Option<String>, pub logo: Option<String> }

impl Brand {
    pub fn from_home(h: &Home) -> Self {
        let name = h.key("OZ_REPORT_BRAND").map(String::from);
        let logo = h.key("OZ_REPORT_LOGO").and_then(|p| {
            let bytes = std::fs::read(p).ok()?;
            let mime = if p.ends_with(".svg") { "image/svg+xml" } else if p.ends_with(".png") { "image/png" } else { "image/jpeg" };
            Some(format!("data:{mime};base64,{}", b64(&bytes)))
        });
        Self { name, logo }
    }
}

fn b64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len() * 4 / 3 + 4);
    for c in data.chunks(3) {
        let n = (c[0] as u32) << 16 | (*c.get(1).unwrap_or(&0) as u32) << 8 | *c.get(2).unwrap_or(&0) as u32;
        for i in 0..4 { o.push(if i <= c.len() { T[(n >> (18 - 6 * i) & 63) as usize] as char } else { '=' }) }
    }
    o
}

pub fn render(rows: &[Row], case: &str, format: &str) -> Result<String> { render_branded(rows, case, format, &Brand::default()) }

pub fn render_branded(rows: &[Row], case: &str, format: &str, brand: &Brand) -> Result<String> {
    let mut rows = rows.to_vec();
    rows.sort_by_key(|r| r.id);
    Ok(match format {
        "json" => {
            let v: Vec<_> = rows.iter().map(|r| serde_json::json!({
                "id": r.id, "case": r.case_name, "component": r.comp, "args": r.args,
                "started": r.started, "ended": r.ended, "exit": r.code, "output": r.output })).collect();
            serde_json::to_string_pretty(&serde_json::json!({ "case": case, "runs": v }))?
        }
        "csv" => {
            let q = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
            let mut o = String::from("id,case,component,args,started,ended,exit\n");
            for r in &rows {
                o += &format!("{},{},{},{},{},{},{}\n", r.id, q(&r.case_name), q(&r.comp), q(&r.args), q(&r.started), q(r.ended.as_deref().unwrap_or("")), code(r));
            }
            o
        }
        "md" => {
            let mut o = format!("# Oz case report — {case}\n\n{} runs\n\n| run | component | started | exit | args |\n|---|---|---|---|---|\n", rows.len());
            for r in &rows { o += &format!("| {} | {} | {} | {} | `{}` |\n", r.id, r.comp, r.started, code(r), r.args.replace('|', "\\|")) }
            for r in &rows { o += &format!("\n## Run {} · {} {}\n\n```\n{}\n```\n", r.id, r.comp, r.args, r.output.trim_end()) }
            o
        }
        "html" => html(&rows, case, brand),
        other => bail!("unknown format {other} — use html, md, json or csv"),
    })
}

fn html(rows: &[Row], case: &str, brand: &Brand) -> String {
    let who = brand.name.as_deref().map(esc).unwrap_or_else(|| "Oz · BilloTech".into());
    let logo = brand.logo.as_deref().map(|l| format!("<img src=\"{l}\" alt=\"\" style=\"max-height:56px;max-width:220px;display:block;margin-bottom:18px\">")).unwrap_or_default();
    let foot = if brand.name.is_some() { format!("Prepared by {who} with Oz · Run only against targets you own or are authorized to assess.") } else { "Oz by BilloTech · Billy Sorrells Entertainment · Run only against targets you own or are authorized to assess.".into() };
    let now = chrono::Local::now().format("%B %-d, %Y · %-I:%M %p").to_string();
    let comps: std::collections::BTreeSet<&str> = rows.iter().map(|r| r.comp.as_str()).collect();
    let ok = rows.iter().filter(|r| r.code == Some(0)).count();
    let mut index = String::new();
    let mut body = String::new();
    for r in rows {
        let state = if r.code == Some(0) { "ok" } else { "warn" };
        index += &format!("<tr><td><a href=\"#r{0}\">#{0}</a></td><td>{1}</td><td>{2}</td><td class=\"{3}\">{4}</td><td><code>{5}</code></td></tr>",
            r.id, esc(&r.comp), esc(&r.started), state, code(r), esc(&r.args));
        body += &format!("<section id=\"r{0}\"><h3>Run #{0} · {1}</h3><p class=\"meta\"><code>oz {1} {2}</code> · started {3} · ended {4} · exit {5}</p><pre>{6}</pre></section>",
            r.id, esc(&r.comp), esc(&r.args), esc(&r.started), esc(r.ended.as_deref().unwrap_or("—")), code(r), esc(r.output.trim_end()));
    }
    format!(r#"<!DOCTYPE html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>Oz case report · {case}</title>
<style>
:root{{--teal:#2DD6AE;--purple:#9B81B6;--line:rgba(255,255,255,.12);--dim:#A1A1A1}}
*{{box-sizing:border-box}}body{{margin:0;background:#000;color:#F3F3F3;font:15px/1.55 "Outfit",-apple-system,"Segoe UI",Roboto,sans-serif}}
.wrap{{max-width:1080px;margin:0 auto;padding:48px 24px}}
.k{{font:12px "JetBrains Mono",ui-monospace,monospace;letter-spacing:.16em;text-transform:uppercase;color:var(--teal)}}
h1{{font:400 64px/0.95 "Anton",Impact,sans-serif;text-transform:uppercase;margin:10px 0 6px}}h1 em{{font-style:normal;color:var(--teal)}}
h2{{font:400 28px "Anton",Impact,sans-serif;text-transform:uppercase;margin:44px 0 12px;border-top:1px solid var(--line);padding-top:24px}}
h3{{font-size:17px;margin:28px 0 4px}}.meta{{color:var(--dim);margin:0 0 8px;font-size:13px}}
.stats{{display:grid;grid-template-columns:repeat(4,1fr);gap:1px;background:var(--line);border:1px solid var(--line);margin-top:24px}}
.stats div{{background:#0D0D10;padding:16px}}.stats b{{display:block;font:400 34px "Anton",Impact,sans-serif;color:var(--teal)}}.stats span{{color:var(--dim);font-size:12px;text-transform:uppercase;letter-spacing:.1em}}
table{{width:100%;border-collapse:collapse;font-size:13px}}td,th{{text-align:left;padding:8px 10px;border-bottom:1px solid var(--line);vertical-align:top}}th{{color:var(--dim);font-weight:500}}
a{{color:var(--teal)}}.ok{{color:var(--teal)}}.warn{{color:#F2B13C}}
code{{font-family:"JetBrains Mono",ui-monospace,monospace;font-size:12.5px}}
pre{{background:#0D0D10;border:1px solid var(--line);padding:14px;overflow:auto;font:12.5px/1.5 "JetBrains Mono",ui-monospace,monospace;white-space:pre-wrap;word-break:break-word;max-height:560px}}
footer{{margin-top:56px;color:var(--dim);font-size:12px;border-top:1px solid var(--line);padding-top:16px}}
@media print{{body{{background:#fff;color:#000}}pre,.stats div{{background:#f5f5f5;color:#000}}.stats b,.k,a{{color:#0a8f72}}}}
</style></head><body><div class="wrap">
{logo}<div class="k">{who} · case report</div>
<h1>Case <em>{case}</em></h1>
<p class="meta">Generated {now}. Every run below is exactly what Oz executed and what came back, with its start and end time.</p>
<div class="stats"><div><b>{n}</b><span>runs</span></div><div><b>{ok}</b><span>clean exits</span></div><div><b>{c}</b><span>components</span></div><div><b>{first}</b><span>first run</span></div></div>
<h2>Index</h2><table><thead><tr><th>Run</th><th>Component</th><th>Started</th><th>Exit</th><th>Command</th></tr></thead><tbody>{index}</tbody></table>
<h2>Runs</h2>{body}
<footer>{foot}</footer>
</div></body></html>"#,
        logo = logo, who = who, foot = foot, case = esc(case), now = now, n = rows.len(), ok = ok, c = comps.len(),
        first = esc(rows.first().map(|r| r.started.get(..10).unwrap_or(&r.started)).unwrap_or("—")), index = index, body = body)
}
