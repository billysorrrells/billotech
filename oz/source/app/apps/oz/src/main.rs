mod serve;
mod tui;

use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand};
use oz_core::{playbook, registry, report, runner, scope, Event, Home, Status, Store};
use std::sync::Arc;
use tokio::sync::mpsc;

#[derive(Parser)]
#[command(name = "oz", version, about = "Oz by BilloTech — run with no arguments to open the app")]
struct Cli {
    /// Case every run is filed under (or set OZ_CASE)
    #[arg(long, global = true, env = "OZ_CASE", default_value = "general")]
    case: String,
    /// Machine-readable output where supported
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Option<Cmd>,
}

#[derive(Subcommand)]
enum Cmd {
    /// Open the full-screen Oz app (the default)
    App,
    /// Component and key status
    Check,
    /// Diagnose the install and say how to fix anything missing
    Doctor,
    /// Edit API keys
    Keys,
    /// Authorized targets for components that touch a target directly
    Scope {
        #[command(subcommand)]
        op: Option<ScopeOp>,
    },
    /// Turn a switch on or off: oz switch tor on · oz switch scope off
    Switch { name: String, state: String },
    /// Run a playbook: oz play domain example.com
    Play { name: Option<String>, target: Option<String> },
    /// Every case with its run count
    Cases,
    /// Past runs (in --case, or all with --all)
    History {
        #[arg(default_value_t = 25)]
        limit: usize,
        #[arg(long)]
        all: bool,
    },
    /// Full saved output of one run
    Show { id: i64 },
    /// Case report: oz export --case acme --format html -o acme.html
    Export {
        #[arg(long, default_value = "html")]
        format: String,
        #[arg(short, long)]
        out: Option<String>,
    },
    /// Local API for agents and Billo OS (token: OZ_API_TOKEN in oz.keys)
    Serve {
        #[arg(long, default_value_t = 7777)]
        port: u16,
        #[arg(long, default_value = "127.0.0.1")]
        bind: String,
    },
    /// Run any component: `oz nmap -sV host`, `oz harvester -d site.com -b crtsh`
    #[command(external_subcommand)]
    Run(Vec<String>),
}

#[derive(Subcommand)]
enum ScopeOp {
    /// List authorized targets
    List,
    /// Add an IP, range or domain
    Add { entry: String },
    /// Would these targets be allowed? oz scope test 10.0.0.5 example.com
    Test { targets: Vec<String> },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let home = Arc::new(Home::discover()?);
    let store = Store::open(&home.db_path())?;
    let case = cli.case.trim().to_string();
    match cli.cmd.unwrap_or(Cmd::App) {
        Cmd::App => tui::run(home, store, case).await,
        Cmd::Check => check(&home, cli.json),
        Cmd::Doctor => doctor(&home),
        Cmd::Keys => {
            let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".into());
            std::process::Command::new(editor).arg(home.keys_file()).status()?;
            Ok(())
        }
        Cmd::Scope { op } => scope_cmd(&home, op.unwrap_or(ScopeOp::List)),
        Cmd::Switch { name, state } => {
            let key = match name.as_str() { "tor" => "OZ_TOR", "scope" => "OZ_SCOPE_GUARD", _ => bail!("switches: tor, scope") };
            let on = matches!(state.as_str(), "on" | "true" | "1" | "yes");
            let mut h = Home::discover()?;
            h.set(key, if on { "on" } else { "off" })?;
            println!("{name} {}", if on { "on" } else { "off" });
            Ok(())
        }
        Cmd::Play { name, target } => {
            let (Some(name), Some(target)) = (name, target) else {
                for p in playbook::all() {
                    let steps: Vec<_> = p.steps.iter().map(|s| s.comp).collect();
                    println!("{:<8} {:<18} oz play {} {:<20} → {}", p.name, p.title, p.name, p.target, steps.join(" → "));
                }
                return Ok(());
            };
            let pb = playbook::find(&name).with_context(|| format!("no playbook '{name}' — `oz play` lists them"))?;
            let (tx, rx) = mpsc::unbounded_channel();
            tokio::spawn(playbook::run(home, pb, target, case, store, tx, 0, false));
            print_events(rx).await;
            Ok(())
        }
        Cmd::Cases => {
            let cases = store.cases()?;
            if cli.json {
                let v: Vec<_> = cases.iter().map(|(c, n, t)| serde_json::json!({"case": c, "runs": n, "last": t})).collect();
                println!("{}", serde_json::to_string_pretty(&v)?);
            } else {
                for (c, n, t) in cases { println!("{c:<24} {n:>5} runs   last {t}") }
            }
            Ok(())
        }
        Cmd::History { limit, all } => {
            let rows = store.list_case(if all { None } else { Some(&case) }, limit)?;
            if cli.json { println!("{}", report::render(&rows, &case, "json")?); return Ok(()) }
            for r in rows {
                let code = r.code.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
                println!("{:>5}  {:<12} {:<12} {}  exit {:<4} {}", r.id, r.case_name, r.comp, r.started, code, r.args);
            }
            Ok(())
        }
        Cmd::Show { id } => match store.get(id)? {
            Some(r) if cli.json => { println!("{}", report::render(&[r.clone()], &r.case_name, "json")?); Ok(()) }
            Some(r) => { println!("# {} {}  ({}, case {})\n{}", r.comp, r.args, r.started, r.case_name, r.output); Ok(()) }
            None => bail!("no run #{id}"),
        },
        Cmd::Export { format, out } => {
            let rows = store.list_case(Some(&case), 100_000)?;
            if rows.is_empty() { bail!("case '{case}' has no runs — `oz cases` lists them") }
            let text = report::render_branded(&rows, &case, &format, &report::Brand::from_home(&home))?;
            match out {
                Some(path) => { std::fs::write(&path, text)?; eprintln!("[oz] {} runs → {path}", rows.len()) }
                None => print!("{text}"),
            }
            Ok(())
        }
        Cmd::Serve { port, bind } => serve::run(home, store, &bind, port).await,
        Cmd::Run(v) => cli_run(home, store, case, &v[0], v[1..].to_vec()).await,
    }
}

fn status_text(s: Status) -> String {
    match s {
        Status::Ready => "ready".into(),
        Status::NeedsKey(k) => format!("needs {}", k.join(", ")),
        Status::NotBuilt => "not built — run ./install.sh".into(),
    }
}

fn check(home: &Home, json: bool) -> Result<()> {
    let all = registry::all();
    if json {
        let v: Vec<_> = all.iter().map(|c| serde_json::json!({
            "name": c.name, "group": c.group, "kind": c.kind_label(), "status": status_text(c.status(home)), "scoped": c.active })).collect();
        println!("{}", serde_json::to_string_pretty(&v)?);
        return Ok(());
    }
    for c in all { println!("{:<16} {:<8} {:<12} {}", c.name, c.group, c.kind_label(), status_text(c.status(home))) }
    Ok(())
}

fn doctor(home: &Home) -> Result<()> {
    let have = |bin: &str| std::process::Command::new("sh").args(["-c", &format!("command -v {bin}")]).output().map(|o| o.status.success()).unwrap_or(false);
    let mut issues = 0;
    let mut line = |ok: bool, what: &str, fix: &str| {
        if ok { println!("  ✔ {what}") } else { issues += 1; println!("  ✘ {what}\n      fix: {fix}") }
    };
    println!("Oz doctor · {}", home.root.display());
    for (bin, fix) in [("python3", "install Python 3"), ("node", "install Node.js 20+"), ("perl", "install Perl"), ("cargo", "rerun ./install.sh (it installs Rust)")] {
        line(have(bin), &format!("{bin} on PATH"), fix);
    }
    let all = registry::all();
    let unbuilt: Vec<_> = all.iter().filter(|c| c.status(home) == Status::NotBuilt).map(|c| c.name).collect();
    line(unbuilt.is_empty(), &format!("{} of {} components built", all.len() - unbuilt.len(), all.len()),
        &format!("rerun ./install.sh — missing: {} (see logs/)", unbuilt.join(", ")));
    let keyless: Vec<_> = all.iter().filter(|c| matches!(c.status(home), Status::NeedsKey(_))).map(|c| c.name).collect();
    println!("  • {} components waiting on keys{}", keyless.len(), if keyless.is_empty() { String::new() } else { format!(": {} (oz keys)", keyless.join(", ")) });
    let sc = scope::load(home);
    println!("  • scope guard {} ({} target(s) listed) · route through Tor {}", if home.scope_on() { "ON" } else { "off" }, sc.len(), if home.tor_on() { "ON" } else { "off" });
    if home.tor_on() { line(registry::on_path("tor"), "tor installed", "rerun ./install.sh") }
    let free = std::process::Command::new("df").args(["-Pk", &home.root.display().to_string()]).output().ok()
        .and_then(|o| String::from_utf8(o.stdout).ok())
        .and_then(|s| s.lines().nth(1).and_then(|l| l.split_whitespace().nth(3)).and_then(|k| k.parse::<u64>().ok()));
    if let Some(kb) = free { line(kb > 2_000_000, &format!("{:.1} GB free disk", kb as f64 / 1_048_576.0), "free up at least 2 GB") }
    println!("{}", if issues == 0 { "All clear." } else { "Fix the ✘ lines above, then run `oz doctor` again." });
    Ok(())
}

fn scope_cmd(home: &Home, op: ScopeOp) -> Result<()> {
    match op {
        ScopeOp::List => {
            let text = std::fs::read_to_string(scope::file(home)).unwrap_or_default();
            if text.trim().is_empty() { println!("(empty) — oz scope add <ip|range|domain>") } else { print!("{text}") }
        }
        ScopeOp::Add { entry } => { scope::add(home, &entry)?; println!("added {entry}") }
        ScopeOp::Test { targets } => {
            let sc = scope::load(home);
            for t in targets {
                let ok = scope::parse_entry(&t).map(|e| scope::covered(&e, &sc)).unwrap_or(false);
                println!("{} {t}", if ok { "✔ in scope " } else { "✘ outside  " });
            }
        }
    }
    Ok(())
}

async fn print_events(mut rx: mpsc::UnboundedReceiver<Event>) -> (i64, Option<i32>) {
    let (mut id, mut code) = (0, None);
    loop {
        tokio::select! {
            ev = rx.recv() => match ev {
                Some(Event::Started { id: i, .. }) => id = i,
                Some(Event::Line { text, .. }) => println!("{text}"),
                Some(Event::Done { code: c, .. }) => { code = c; break }
                None => break,
            },
            // Ctrl-C reaches the component too; keep draining so the run is still saved.
            _ = tokio::signal::ctrl_c() => {}
        }
    }
    (id, code)
}

async fn cli_run(home: Arc<Home>, store: Store, case: String, name: &str, args: Vec<String>) -> Result<()> {
    let c = registry::find(name).with_context(|| format!("no component '{name}' — `oz check` lists them"))?;
    if c.interactive {
        let code = runner::interactive(&home, &c, &args, &case, &store).await?;
        std::process::exit(code.unwrap_or(1));
    }
    let (tx, rx) = mpsc::unbounded_channel();
    tokio::spawn(runner::run(home, c, args, case.clone(), store, tx, 0, false));
    let (id, code) = print_events(rx).await;
    if id > 0 { eprintln!("[oz] saved as run #{id} · case {case}"); }
    std::process::exit(code.unwrap_or(1));
}
