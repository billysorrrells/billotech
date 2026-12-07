//! `oz serve` — a small local HTTP API so agents and Billo OS can drive Oz.
//! Every request needs `Authorization: Bearer <OZ_API_TOKEN>`. Runs honor scope and keys
//! exactly like the app, and every run lands in the same log.
//!
//!   GET  /v1/health                         → {"ok":true,"version":…}
//!   GET  /v1/components                     → status of every component
//!   GET  /v1/playbooks                      → playbooks and their steps
//!   GET  /v1/cases                          → cases with run counts
//!   GET  /v1/runs?case=X&limit=N            → runs, newest first
//!   GET  /v1/runs/{id}                      → one run with full output
//!   GET  /v1/report?case=X&format=html|md|json|csv
//!   POST /v1/run      {"component","args":[…],"case"}  → runs to completion, returns the run
//!   POST /v1/playbook {"name","target","case"}         → runs every step, returns the run ids
use anyhow::{bail, Result};
use oz_core::{playbook, registry, report, runner, Event, Home, Status, Store};
use serde_json::{json, Value};
use std::{io::Read, sync::Arc};
use tiny_http::{Header, Method, Request, Response, Server};
use tokio::sync::mpsc;

fn reply(req: Request, status: u16, body: Value) {
    let h = Header::from_bytes("Content-Type", "application/json").unwrap();
    let _ = req.respond(Response::from_string(body.to_string()).with_status_code(status).with_header(h));
}

fn query(url: &str, key: &str) -> Option<String> {
    url.split_once('?')?.1.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == key).then(|| v.replace('+', " ").replace("%20", " "))
    })
}

async fn collect(mut rx: mpsc::UnboundedReceiver<Event>) -> (Vec<i64>, Vec<String>) {
    let (mut ids, mut lines) = (Vec::new(), Vec::new());
    while let Some(ev) = rx.recv().await {
        match ev {
            Event::Started { id, .. } => ids.push(id),
            Event::Line { text, .. } => lines.push(text),
            Event::Done { .. } => {}
        }
    }
    (ids, lines)
}

pub async fn run(home: Arc<Home>, store: Store, bind: &str, port: u16) -> Result<()> {
    let Some(token) = home.key("OZ_API_TOKEN").map(String::from) else {
        bail!("set OZ_API_TOKEN in oz.keys first (any long random string) — every request must send it")
    };
    if token.len() < 16 { bail!("OZ_API_TOKEN must be at least 16 characters") }
    let server = Arc::new(Server::http((bind, port)).map_err(|e| anyhow::anyhow!("{e}"))?);
    eprintln!("[oz] API on http://{bind}:{port}/v1 · Authorization: Bearer $OZ_API_TOKEN");
    let rt = tokio::runtime::Handle::current();
    let auth = format!("Bearer {token}");
    tokio::task::spawn_blocking(move || {
        for mut req in server.incoming_requests() {
            let ok = req.headers().iter().any(|h| h.field.equiv("Authorization") && h.value.as_str() == auth);
            if !ok { reply(req, 401, json!({"ok": false, "error": "unauthorized"})); continue }
            let url = req.url().to_string();
            let is_post = *req.method() == Method::Post;
            let path = url.split('?').next().unwrap_or("").trim_end_matches('/').to_string();
            let mut body = String::new();
            let _ = req.as_reader().take(1 << 20).read_to_string(&mut body);
            let input: Value = serde_json::from_str(&body).unwrap_or(json!({}));
            let (home, store) = (home.clone(), store.clone());
            let res: Result<Value> = rt.block_on(async move {
                if matches!(path.as_str(), "/v1/run" | "/v1/playbook") && !is_post { bail!("POST required") }
                match ((), path.as_str()) {
                    (_, "/v1/health") => Ok(json!({"ok": true, "product": "Oz", "version": env!("CARGO_PKG_VERSION")})),
                    (_, "/v1/components") => Ok(json!(registry::all().iter().map(|c| json!({
                        "name": c.name, "group": c.group, "kind": c.kind_label(), "scoped": c.active, "hint": c.hint,
                        "status": match c.status(&home) { Status::Ready => "ready".to_string(), Status::NeedsKey(k) => format!("needs {}", k.join(", ")), Status::NotBuilt => "not built".into() }
                    })).collect::<Vec<_>>())),
                    (_, "/v1/playbooks") => Ok(json!(playbook::all().iter().map(|p| json!({
                        "name": p.name, "title": p.title, "example_target": p.target,
                        "steps": p.steps.iter().map(|s| s.comp).collect::<Vec<_>>() })).collect::<Vec<_>>())),
                    (_, "/v1/cases") => Ok(json!(store.cases()?.into_iter().map(|(c, n, t)| json!({"case": c, "runs": n, "last": t})).collect::<Vec<_>>())),
                    (_, "/v1/runs") => {
                        let case = query(&url, "case");
                        let limit = query(&url, "limit").and_then(|l| l.parse().ok()).unwrap_or(50usize);
                        let rows = store.list_case(case.as_deref(), limit)?;
                        Ok(serde_json::from_str::<Value>(&report::render(&rows, case.as_deref().unwrap_or("all"), "json")?)?["runs"].clone())
                    }
                    (_, p) if p.starts_with("/v1/runs/") => {
                        let id: i64 = p.trim_start_matches("/v1/runs/").parse()?;
                        let r = store.get(id)?.ok_or_else(|| anyhow::anyhow!("no run #{id}"))?;
                        Ok(serde_json::from_str::<Value>(&report::render(&[r.clone()], &r.case_name, "json")?)?["runs"][0].clone())
                    }
                    (_, "/v1/report") => {
                        let case = query(&url, "case").unwrap_or_else(|| "general".into());
                        let format = query(&url, "format").unwrap_or_else(|| "json".into());
                        let rows = store.list_case(Some(&case), 100_000)?;
                        Ok(json!({"case": case, "format": format, "report": report::render_branded(&rows, &case, &format, &report::Brand::from_home(&home))?}))
                    }
                    (_, "/v1/run") => {
                        let name = input["component"].as_str().unwrap_or_default();
                        let c = registry::find(name).ok_or_else(|| anyhow::anyhow!("no component '{name}'"))?;
                        if c.interactive { bail!("{name} needs a terminal; run it from the Oz app") }
                        let args: Vec<String> = input["args"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
                        let case = input["case"].as_str().unwrap_or("general").to_string();
                        let (tx, rx) = mpsc::unbounded_channel();
                        tokio::spawn(runner::run(home, c, args, case, store.clone(), tx, 0, false));
                        let (ids, lines) = collect(rx).await;
                        match ids.first().and_then(|id| store.get(*id).ok().flatten()) {
                            Some(r) => Ok(json!({"id": r.id, "case": r.case_name, "component": r.comp, "exit": r.code, "output": r.output})),
                            None => bail!("{}", lines.join("\n")),
                        }
                    }
                    (_, "/v1/playbook") => {
                        let name = input["name"].as_str().unwrap_or_default();
                        let pb = playbook::find(name).ok_or_else(|| anyhow::anyhow!("no playbook '{name}'"))?;
                        let target = input["target"].as_str().unwrap_or_default().to_string();
                        if target.is_empty() { bail!("target required") }
                        let case = input["case"].as_str().unwrap_or("general").to_string();
                        let (tx, rx) = mpsc::unbounded_channel();
                        tokio::spawn(playbook::run(home, pb, target, case.clone(), store, tx, 0, false));
                        let (ids, lines) = collect(rx).await;
                        Ok(json!({"case": case, "runs": ids, "log": lines}))
                    }
                    _ => bail!("not found"),
                }
            });
            match res {
                Ok(v) => reply(req, 200, json!({"ok": true, "data": v})),
                Err(e) => {
                    let code = if e.to_string() == "not found" { 404 } else { 400 };
                    reply(req, code, json!({"ok": false, "error": format!("{e:#}")}))
                }
            }
        }
    }).await?;
    Ok(())
}

