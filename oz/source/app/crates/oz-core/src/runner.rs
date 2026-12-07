use crate::{home::Home, native, registry::{Comp, Kind}, scope, store::Store};
use anyhow::{bail, Result};
use std::{process::Stdio, sync::{Arc, Mutex}};
use tokio::{io::{AsyncBufReadExt, AsyncRead, BufReader}, process::Command, sync::mpsc::UnboundedSender};

/// What a run reports back. `tag` is whatever the front end passed in (a list index, say).
#[derive(Debug, Clone)]
pub enum Event {
    Started { tag: usize, id: i64, pid: Option<u32> },
    Line { tag: usize, text: String },
    Done { tag: usize, code: Option<i32> },
}

pub fn missing_keys(h: &Home, c: &Comp) -> Vec<&'static str> {
    c.keys.iter().copied().filter(|k| h.key(k).is_none()).collect()
}

/// The exact process a component launches.
pub fn command(h: &Home, c: &Comp, args: &[String]) -> Command {
    let is_root = std::env::var("USER").map(|u| u == "root").unwrap_or(false);
    let mut cmd = if c.admin && !is_root {
        let mut s = Command::new("sudo");
        s.arg(c.program_path(h));
        s
    } else { Command::new(c.program_path(h)) };
    for a in c.pre {
        match a.strip_prefix('@') { Some(rel) => cmd.arg(h.p(rel)), None => cmd.arg(a) };
    }
    if args.is_empty() { cmd.args(c.defaults); } else { cmd.args(args); }
    if let Some(d) = c.cwd { cmd.current_dir(h.p(d)); }
    cmd.envs(h.keys());
    cmd.env("OZ_HOME", &h.root);
    // Oz's private Java (the version Ghidra asks for): put it first so tools find it without a system install
    let jdk = h.root.join("runtime/jdk-ghidra");
    if jdk.join("bin/java").exists() {
        cmd.env("JAVA_HOME", &jdk);
        let path = std::env::var("PATH").unwrap_or_default();
        cmd.env("PATH", format!("{}:{}", jdk.join("bin").display(), path));
    }
    if h.tor_on() && c.name != "tor" {
        let p = "socks5h://127.0.0.1:9050";
        for k in ["ALL_PROXY", "all_proxy", "HTTPS_PROXY", "https_proxy", "HTTP_PROXY", "http_proxy"] { cmd.env(k, p); }
    }
    cmd
}

async fn init(h: &Home, c: &Comp) {
    if let Some((args, key)) = c.init {
        if let Some(v) = h.key(key) {
            let _ = Command::new(c.program_path(h)).args(args).arg(v)
                .stdout(Stdio::null()).stderr(Stdio::null()).status().await;
        }
    }
}

pub fn open_url(url: &str) -> std::io::Result<()> {
    let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
    std::process::Command::new(opener).arg(url).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map(|_| ())
}

/// Stop a run started with `group = true` (the whole process group, so servers' children go too).
pub fn stop(pid: u32) {
    let _ = std::process::Command::new("kill").args(["-TERM", &format!("-{pid}")]).status();
}

/// Run a component that needs the real terminal. Blocks until it exits.
pub async fn interactive(h: &Home, c: &Comp, args: &[String], case: &str, store: &Store) -> Result<Option<i32>> {
    let m = missing_keys(h, c);
    if !m.is_empty() { bail!("set {} in oz.keys", m.join(", ")) }
    scope::check(h, c, args)?;
    init(h, c).await;
    let id = store.start(c.name, &args.join(" "), case)?;
    let st = command(h, c, args).stdin(Stdio::inherit()).stdout(Stdio::inherit()).stderr(Stdio::inherit()).status().await?;
    store.finish(id, st.code(), "(interactive session)")?;
    Ok(st.code())
}

/// Run a component to completion, streaming every line as an Event and saving the run.
/// Never fails: problems come back as a Line and a Done, so front ends just spawn this.
pub async fn run(h: Arc<Home>, c: Comp, args: Vec<String>, case: String, store: Store, tx: UnboundedSender<Event>, tag: usize, group: bool) {
    if let Err(e) = run_inner(&h, &c, &args, &case, &store, &tx, tag, group).await {
        let _ = tx.send(Event::Line { tag, text: format!("✘ {e:#}") });
        let _ = tx.send(Event::Done { tag, code: None });
    }
}

async fn run_inner(h: &Home, c: &Comp, args: &[String], case: &str, store: &Store, tx: &UnboundedSender<Event>, tag: usize, group: bool) -> Result<()> {
    let m = missing_keys(h, c);
    if !m.is_empty() { bail!("{} needs {} — add it with `oz keys`", c.name, m.join(", ")) }
    scope::check(h, c, args)?;
    let id = store.start(c.name, &args.join(" "), case)?;
    let buf = Arc::new(Mutex::new(String::new()));
    let emit = {
        let (tx, buf) = (tx.clone(), buf.clone());
        move |s: String| {
            { let mut b = buf.lock().unwrap(); b.push_str(&s); b.push('\n'); }
            let _ = tx.send(Event::Line { tag, text: s });
        }
    };

    let code = match c.kind {
        Kind::Link(url) => {
            let _ = tx.send(Event::Started { tag, id, pid: None });
            match open_url(url) { Ok(_) => { emit(format!("opened {url}")); Some(0) } Err(e) => { emit(format!("{url}  ({e})")); Some(1) } }
        }
        Kind::Native => {
            let _ = tx.send(Event::Started { tag, id, pid: None });
            match native::run(c.name, args, h).await {
                Ok(t) => { t.lines().for_each(|l| emit(l.to_string())); Some(0) }
                Err(e) => { emit(format!("✘ {e:#}")); Some(1) }
            }
        }
        Kind::Engine | Kind::Web(_) => {
            init(h, c).await;
            let mut cmd = command(h, c, args);
            cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).kill_on_drop(true);
            #[cfg(unix)]
            if group { cmd.process_group(0); }
            let mut child = match cmd.spawn() {
                Ok(ch) => ch,
                Err(e) => {
                    store.finish(id, Some(127), &format!("failed to start: {e}"))?;
                    bail!("{} failed to start ({e}) — run ./install.sh", c.name)
                }
            };
            let _ = tx.send(Event::Started { tag, id, pid: child.id() });
            if let Kind::Web(p) = c.kind { emit(format!("→ http://127.0.0.1:{p}  (press o to open)")); }
            let pump = |r: Box<dyn AsyncRead + Unpin + Send>, e: Box<dyn Fn(String) + Send>| tokio::spawn(async move {
                let mut lines = BufReader::new(r).lines();
                while let Ok(Some(s)) = lines.next_line().await { e(s) }
            });
            let r1 = pump(Box::new(child.stdout.take().unwrap()), Box::new(emit.clone()));
            let r2 = pump(Box::new(child.stderr.take().unwrap()), Box::new(emit.clone()));
            let code = child.wait().await.ok().and_then(|s| s.code());
            let _ = r1.await;
            let _ = r2.await;
            code
        }
    };
    let out = buf.lock().unwrap().clone();
    store.finish(id, code, &out)?;
    let _ = tx.send(Event::Done { tag, code });
    Ok(())
}
