//! Playbooks: one target in, several components run in order, all filed under one case.
use crate::{home::Home, registry, runner::{self, Event}, store::Store};
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedSender;

pub struct Step { pub comp: &'static str, pub args: &'static [&'static str] }
pub struct Playbook { pub name: &'static str, pub title: &'static str, pub target: &'static str, pub steps: Vec<Step> }

const T: &str = "{target}";

pub fn all() -> Vec<Playbook> {
    vec![
        Playbook { name: "domain", title: "Domain footprint", target: "example.com", steps: vec![
            Step { comp: "dork", args: &[T] },
            Step { comp: "harvester", args: &["-d", T, "-b", "crtsh,hackertarget,rapiddns", "-l", "200"] },
            Step { comp: "ahmia", args: &[T] },
        ]},
        Playbook { name: "host", title: "Host exposure", target: "10.0.0.5", steps: vec![
            Step { comp: "nmap", args: &["-sV", "-Pn", "--top-ports", "200", T] },
            Step { comp: "shodan", args: &["host", T] },
        ]},
        Playbook { name: "breach", title: "Breach check", target: "name@example.com", steps: vec![
            Step { comp: "hibp", args: &[T] },
            Step { comp: "intelx", args: &[T] },
        ]},
        Playbook { name: "file", title: "File metadata", target: "/path/to/file.pdf", steps: vec![
            Step { comp: "exif", args: &["-a", "-G1", T] },
        ]},
    ]
}

pub fn find(name: &str) -> Option<Playbook> { all().into_iter().find(|p| p.name == name) }

/// Run every step in order. Steps that need a missing key are skipped, not failed.
pub async fn run(h: Arc<Home>, pb: Playbook, target: String, case: String, store: Store, tx: UnboundedSender<Event>, tag: usize, group: bool) {
    let total = pb.steps.len();
    for (n, s) in pb.steps.iter().enumerate() {
        let Some(c) = registry::find(s.comp) else { continue };
        let args: Vec<String> = s.args.iter().map(|a| a.replace(T, &target)).collect();
        let _ = tx.send(Event::Line { tag, text: format!("$ [{}/{}] oz {} {}", n + 1, total, c.name, args.join(" ")) });
        let missing = runner::missing_keys(&h, &c);
        if !missing.is_empty() {
            let _ = tx.send(Event::Line { tag, text: format!("── skipped · needs {}", missing.join(", ")) });
            continue;
        }
        // Run the step and forward its events, but only report Done once, at the very end.
        let (stx, mut srx) = tokio::sync::mpsc::unbounded_channel();
        let job = tokio::spawn(runner::run(h.clone(), c, args, case.clone(), store.clone(), stx, tag, group));
        while let Some(ev) = srx.recv().await {
            match ev {
                Event::Done { code, .. } => {
                    let code = code.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
                    let _ = tx.send(Event::Line { tag, text: format!("── step done · exit {code}") });
                }
                other => { let _ = tx.send(other); }
            }
        }
        let _ = job.await;
    }
    let _ = tx.send(Event::Line { tag, text: format!("── playbook {} finished · case {}", pb.name, case) });
    let _ = tx.send(Event::Done { tag, code: Some(0) });
}
