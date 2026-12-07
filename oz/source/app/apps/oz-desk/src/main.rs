//! Oz Desk — the Oz desktop app (egui, the same toolkit as the Craft App Suite).
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, Color32, RichText};
use oz_core::{home::{KEY_NAMES, SWITCHES}, playbook, registry, report, runner, scope, Comp, Event, Home, Kind, Row, Status, Store};
use std::{collections::HashMap, sync::Arc};
use tokio::{runtime::Runtime, sync::mpsc};

const ACCENT: Color32 = Color32::from_rgb(45, 214, 174);
const PURPLE: Color32 = Color32::from_rgb(155, 129, 182);
const DIM: Color32 = Color32::from_rgb(120, 130, 120);
const BG: Color32 = Color32::from_rgb(8, 11, 11);
const PANEL: Color32 = Color32::from_rgb(13, 17, 17);

#[derive(PartialEq, Clone, Copy)]
enum Tab { Run, Playbooks, History, Settings }

struct Live { id: i64, pid: Option<u32> }

struct Desk {
    rt: Runtime,
    home: Arc<Home>,
    store: Store,
    comps: Vec<Comp>,
    sel: usize,
    args: HashMap<usize, String>,
    out: HashMap<usize, Vec<String>>,
    live: HashMap<usize, Live>,
    tx: mpsc::UnboundedSender<Event>,
    rx: mpsc::UnboundedReceiver<Event>,
    tab: Tab,
    history: Vec<Row>,
    viewing: Option<Row>,
    keys: Vec<(String, String)>,
    note: String,
    case: String,
    cases: Vec<(String, i64, String)>,
    scope_text: String,
    pb_target: String,
    pb_sel: usize,
    scope_guard: bool,
    tor_route: bool,
}

fn main() -> eframe::Result {
    let home = match Home::discover() {
        Ok(h) => Arc::new(h),
        Err(e) => { eprintln!("{e:#}"); std::process::exit(1) }
    };
    let store = Store::open(&home.db_path()).expect("open run log");
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("Oz").with_inner_size([1180.0, 760.0]).with_min_inner_size([760.0, 480.0]),
        ..Default::default()
    };
    eframe::run_native("Oz", opts, Box::new(move |cc| {
        style(&cc.egui_ctx);
        let (tx, rx) = mpsc::unbounded_channel();
        let mut d = Desk {
            rt: Runtime::new().expect("tokio runtime"), home, store, comps: registry::all(), sel: 0,
            args: HashMap::new(), out: HashMap::new(), live: HashMap::new(), tx, rx, tab: Tab::Run,
            history: Vec::new(), viewing: None, keys: Vec::new(), note: String::new(),
            case: "general".into(), cases: Vec::new(), scope_text: String::new(), pb_target: String::new(), pb_sel: 0, scope_guard: false, tor_route: false,
        };
        d.cases = d.store.cases().unwrap_or_default();
        d.load_keys();
        Ok(Box::new(d))
    }))
}

fn style(ctx: &egui::Context) {
    ctx.set_visuals(egui::Visuals::dark());
    ctx.global_style_mut(|s| {
        s.visuals.panel_fill = BG;
        s.visuals.window_fill = PANEL;
        s.visuals.extreme_bg_color = Color32::from_rgb(5, 9, 9);
        s.visuals.selection.bg_fill = Color32::from_rgb(18, 70, 60);
        s.visuals.hyperlink_color = ACCENT;
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
    });
}

impl Desk {
    fn load_keys(&mut self) {
        let mut h = Home::discover().unwrap_or_else(|_| unreachable!());
        h.reload_keys();
        self.keys = KEY_NAMES.iter().filter(|k| !SWITCHES.contains(k)).map(|k| (k.to_string(), h.key(k).unwrap_or("").to_string())).collect();
        self.scope_guard = h.scope_on();
        self.tor_route = h.tor_on();
        self.scope_text = std::fs::read_to_string(scope::file(&h)).unwrap_or_else(|_| scope::TEMPLATE.to_string());
    }

    fn save_keys(&mut self) {
        let body: String = std::iter::once("# Oz API keys — edited in Oz Desk\n".to_string())
            .chain(self.keys.iter().map(|(k, v)| format!("{k}={}\n", v.trim())))
            .chain([format!("OZ_SCOPE_GUARD={}\n", if self.scope_guard { "on" } else { "off" }), format!("OZ_TOR={}\n", if self.tor_route { "on" } else { "off" })])
            .collect();
        match std::fs::write(self.home.keys_file(), body) {
            Ok(_) => {
                let _ = std::fs::write(scope::file(&self.home), &self.scope_text);
                if let Ok(mut h) = Home::discover() { h.reload_keys(); self.home = Arc::new(h) }
                let n = scope::load(&self.home).len();
                self.note = format!("settings saved · {n} authorized target(s) in scope");
            }
            Err(e) => self.note = format!("could not save keys: {e}"),
        }
    }

    fn push(&mut self, i: usize, s: String) {
        let b = self.out.entry(i).or_default();
        b.push(s);
        if b.len() > 8000 { b.drain(0..2000); }
    }

    fn pump(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::Started { tag, id, pid } => { self.live.insert(tag, Live { id, pid }); }
                Event::Line { tag, text } => self.push(tag, text),
                Event::Done { tag, code } => {
                    let id = self.live.remove(&tag).map(|l| l.id).unwrap_or(0);
                    let code = code.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
                    if tag >= 10_000 { continue } // playbooks print their own closing line
                    self.push(tag, format!("── done · exit {code} · saved as run #{id}"));
                }
            }
        }
    }

    fn launch(&mut self) {
        let i = self.sel;
        let c = self.comps[i].clone();
        if self.live.contains_key(&i) { return }
        let raw = self.args.get(&i).cloned().unwrap_or_default();
        let Some(args) = shlex::split(&raw) else { self.note = "unbalanced quotes".into(); return };
        self.push(i, format!("$ oz {} {}", c.name, args.join(" ")));
        if c.interactive { self.open_terminal(&c, &args, i); return }
        self.rt.spawn(runner::run(self.home.clone(), c, args, self.case.clone(), self.store.clone(), self.tx.clone(), i, true));
    }

    /// Consoles get a real terminal window, running the `oz` command that sits beside this app.
    fn open_terminal(&mut self, c: &Comp, args: &[String], i: usize) {
        let oz = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.join("oz"))).unwrap_or_else(|| "oz".into());
        let mut parts = vec![oz.display().to_string(), "--case".to_string(), self.case.clone(), c.name.to_string()];
        parts.extend(args.iter().cloned());
        let line = shlex::try_join(parts.iter().map(String::as_str)).unwrap_or_default();
        let line = format!("OZ_HOME={} {line}", shlex::try_quote(&self.home.root.display().to_string()).unwrap_or_default());
        let r = if cfg!(target_os = "macos") {
            let script = format!("tell application \"Terminal\" to do script \"{}\"", line.replace('\\', "\\\\").replace('"', "\\\""));
            std::process::Command::new("osascript").args(["-e", &script, "-e", "tell application \"Terminal\" to activate"]).spawn()
        } else {
            std::process::Command::new("x-terminal-emulator").args(["-e", "bash", "-c", &line]).spawn()
        };
        let msg = match r { Ok(_) => "── opened in a terminal window".to_string(), Err(e) => format!("✘ could not open a terminal ({e}); run: {line}") };
        self.push(i, msg);
    }

    fn open(&mut self) {
        let url = match self.comps[self.sel].kind {
            Kind::Web(p) => format!("http://127.0.0.1:{p}"),
            Kind::Link(u) => u.to_string(),
            _ => return,
        };
        if let Err(e) = runner::open_url(&url) { self.note = format!("{url} ({e})") }
    }

    fn dot(&self, i: usize) -> Color32 {
        if self.live.contains_key(&i) { return Color32::from_rgb(90, 200, 255) }
        match self.comps[i].status(&self.home) {
            Status::Ready => ACCENT,
            Status::NeedsKey(_) => Color32::from_rgb(240, 200, 60),
            Status::NotBuilt => Color32::from_rgb(240, 80, 70),
        }
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            let mut last = "";
            for i in 0..self.comps.len() {
                let (group, name) = (self.comps[i].group, self.comps[i].name);
                if group != last {
                    ui.add_space(8.0);
                    ui.label(RichText::new(group.to_uppercase()).small().strong().color(DIM));
                    last = group;
                }
                let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 24.0), egui::Sense::click());
                let selected = i == self.sel;
                let p = ui.painter();
                if selected { p.rect_filled(rect, egui::CornerRadius::same(5), Color32::from_rgb(16, 58, 50)); }
                else if r.hovered() { p.rect_filled(rect, egui::CornerRadius::same(5), Color32::from_rgb(22, 34, 32)); }
                p.circle_filled(rect.left_center() + egui::vec2(12.0, 0.0), 4.0, self.dot(i));
                p.text(rect.left_center() + egui::vec2(26.0, 0.0), egui::Align2::LEFT_CENTER, name,
                    egui::FontId::monospace(13.5), if selected { Color32::WHITE } else { Color32::from_gray(195) });
                if r.clicked() { self.sel = i; self.tab = Tab::Run }
            }
        });
    }

    fn run_view(&mut self, ui: &mut egui::Ui) {
        let i = self.sel;
        let c = self.comps[i].clone();
        let running = self.live.contains_key(&i);
        let status = if running { "running".to_string() } else {
            match c.status(&self.home) {
                Status::Ready => "ready".into(),
                Status::NeedsKey(k) => format!("needs {}", k.join(", ")),
                Status::NotBuilt => "not built — run ./install.sh".into(),
            }
        };
        ui.horizontal(|ui| {
            ui.label(RichText::new(c.name).size(26.0).strong().color(ACCENT));
            ui.label(RichText::new(format!("{}  ·  {}", c.kind_label(), status)).color(DIM));
        });
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let mut buf = self.args.remove(&i).unwrap_or_default();
            let te = ui.add(egui::TextEdit::singleline(&mut buf).hint_text(c.hint).font(egui::TextStyle::Monospace)
                .desired_width((ui.available_width() - 220.0).max(120.0)));
            let enter = te.lost_focus() && ui.input(|k| k.key_pressed(egui::Key::Enter));
            self.args.insert(i, buf);
            let run = ui.add_enabled(!running, egui::Button::new(RichText::new("  Run  ").strong().color(Color32::BLACK)).fill(ACCENT));
            if run.clicked() || (enter && !running) { self.launch() }
            if ui.add_enabled(running, egui::Button::new("Stop")).clicked() {
                if let Some(p) = self.live.get(&i).and_then(|l| l.pid) { runner::stop(p) }
            }
            let openable = matches!(c.kind, Kind::Web(_) | Kind::Link(_));
            if ui.add_enabled(openable, egui::Button::new("Open")).clicked() { self.open() }
            if ui.button("Clear").clicked() { self.out.remove(&i); }
        });
        ui.add_space(8.0);
        egui::Frame::new().fill(Color32::from_rgb(5, 9, 9)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
            egui::ScrollArea::both().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
                match self.out.get(&i) {
                    Some(lines) => for l in lines {
                        let col = if l.starts_with("$ ") { ACCENT } else if l.starts_with("──") { DIM }
                            else if l.starts_with('✘') { Color32::from_rgb(240, 90, 80) } else { Color32::from_gray(215) };
                        ui.label(RichText::new(l).monospace().color(col));
                    },
                    None => { ui.label(RichText::new(format!("oz {} {}", c.name, c.hint)).monospace().color(DIM)); }
                }
            });
        });
    }

    fn history_view(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("History · case {}", self.case)).size(22.0).strong().color(ACCENT));
            if ui.button("Refresh").clicked() { self.history = self.store.list_case(Some(&self.case), 500).unwrap_or_default() }
            if ui.add(egui::Button::new(RichText::new("  Export report  ").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() { self.export() }
        });
        ui.add_space(6.0);
        if let Some(r) = self.viewing.clone() {
            if ui.button("← all runs").clicked() { self.viewing = None }
            ui.label(RichText::new(format!("run #{} · {} {} · {} · exit {}", r.id, r.comp, r.args, r.started,
                r.code.map(|c| c.to_string()).unwrap_or_else(|| "—".into()))).monospace());
            egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| { ui.label(RichText::new(&r.output).monospace()); });
            return;
        }
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            egui::Grid::new("runs").striped(true).num_columns(5).spacing([18.0, 6.0]).show(ui, |ui| {
                for h in ["run", "component", "started", "exit", "args"] { ui.label(RichText::new(h).strong().color(ACCENT)); }
                ui.end_row();
                let mut open = None;
                for r in &self.history {
                    if ui.link(format!("#{}", r.id)).clicked() { open = Some(r.clone()) }
                    ui.label(&r.comp);
                    ui.label(RichText::new(&r.started).color(DIM));
                    ui.label(r.code.map(|c| c.to_string()).unwrap_or_else(|| "—".into()));
                    ui.label(RichText::new(&r.args).monospace());
                    ui.end_row();
                }
                if open.is_some() { self.viewing = open }
            });
        });
    }

    fn export(&mut self) {
        let rows = self.store.list_case(Some(&self.case), 100_000).unwrap_or_default();
        if rows.is_empty() { self.note = format!("case {} has no runs yet", self.case); return }
        let dir = std::env::var("HOME").map(std::path::PathBuf::from).unwrap_or_else(|_| self.home.root.clone()).join("Oz Reports");
        let _ = std::fs::create_dir_all(&dir);
        let safe: String = self.case.chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
        let path = dir.join(format!("{safe}-{}.html", chrono_stamp()));
        match report::render_branded(&rows, &self.case, "html", &report::Brand::from_home(&self.home)).map_err(|e| e.to_string()).and_then(|t| std::fs::write(&path, t).map_err(|e| e.to_string())) {
            Ok(_) => { let _ = runner::open_url(&path.display().to_string()); self.note = format!("report saved: {}", path.display()) }
            Err(e) => self.note = format!("export failed: {e}"),
        }
    }

    fn playbooks_view(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Playbooks").size(22.0).strong().color(ACCENT));
        ui.label(RichText::new(format!("One target in, every step runs in order and files under case {}.", self.case)).color(DIM));
        ui.add_space(10.0);
        let pbs = playbook::all();
        ui.horizontal_wrapped(|ui| {
            for (n, p) in pbs.iter().enumerate() {
                if ui.selectable_label(self.pb_sel == n, RichText::new(format!("  {}  ", p.title)).strong()).clicked() { self.pb_sel = n }
            }
        });
        let p = &pbs[self.pb_sel.min(pbs.len() - 1)];
        ui.add_space(8.0);
        ui.label(RichText::new(p.steps.iter().map(|s| s.comp).collect::<Vec<_>>().join("  →  ")).monospace().color(PURPLE));
        let tag = 10_000 + self.pb_sel;
        let running = self.live.contains_key(&tag);
        ui.horizontal(|ui| {
            ui.add(egui::TextEdit::singleline(&mut self.pb_target).hint_text(p.target).font(egui::TextStyle::Monospace).desired_width(380.0));
            if ui.add_enabled(!running && !self.pb_target.trim().is_empty(), egui::Button::new(RichText::new("  Run playbook  ").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() {
                let pb = playbook::find(p.name).unwrap();
                self.out.insert(tag, vec![format!("$ oz --case {} play {} {}", self.case, p.name, self.pb_target.trim())]);
                self.live.insert(tag, Live { id: 0, pid: None });
                self.rt.spawn(playbook::run(self.home.clone(), pb, self.pb_target.trim().to_string(), self.case.clone(), self.store.clone(), self.tx.clone(), tag, true));
            }
        });
        ui.add_space(8.0);
        egui::Frame::new().fill(Color32::from_rgb(5, 9, 9)).corner_radius(6.0).inner_margin(10.0).show(ui, |ui| {
            egui::ScrollArea::both().stick_to_bottom(true).auto_shrink(false).show(ui, |ui| {
                for l in self.out.get(&tag).cloned().unwrap_or_default() {
                    let col = if l.starts_with("$ ") { ACCENT } else if l.starts_with("──") { DIM } else if l.starts_with('✘') { Color32::from_rgb(240, 90, 80) } else { Color32::from_gray(215) };
                    ui.label(RichText::new(l).monospace().color(col));
                }
            });
        });
    }

    fn keys_view(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new("Settings").size(22.0).strong().color(ACCENT));
        ui.label(RichText::new("Keys are saved to oz.keys in your Oz folder; components that need one light up green once it is set.").color(DIM));
        ui.add_space(10.0);
        egui::Grid::new("keys").num_columns(2).spacing([16.0, 8.0]).show(ui, |ui| {
            for (k, v) in self.keys.iter_mut() {
                ui.label(RichText::new(k.as_str()).monospace());
                ui.add(egui::TextEdit::singleline(v).password(!k.starts_with("OZ_REPORT")).desired_width(360.0));
                ui.end_row();
            }
        });
        ui.add_space(16.0);
        ui.label(RichText::new("Switches").strong().color(ACCENT));
        ui.checkbox(&mut self.tor_route, "Route through Tor — every tool's traffic goes through Tor (start the tor component first)");
        ui.checkbox(&mut self.scope_guard, "Scope guard — scanners only run against the targets listed below");
        ui.add_space(12.0);
        ui.label(RichText::new("Scope — authorized targets").strong().color(ACCENT));
        ui.label(RichText::new("Used when the scope guard is on: one IP, range (10.0.0.0/24) or domain per line.").color(DIM));
        ui.add(egui::TextEdit::multiline(&mut self.scope_text).font(egui::TextStyle::Monospace).desired_rows(6).desired_width(520.0));
        ui.add_space(10.0);
        if ui.add(egui::Button::new(RichText::new("  Save settings  ").strong().color(Color32::BLACK)).fill(ACCENT)).clicked() { self.save_keys() }
    }
}

fn chrono_stamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    secs.to_string()
}

impl eframe::App for Desk {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.pump();
        let ctx = ui.ctx().clone();
        if !self.live.is_empty() { ctx.request_repaint_after(std::time::Duration::from_millis(80)) }

        egui::Panel::top("bar").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 8))).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new(" OZ ").size(20.0).strong().color(Color32::BLACK).background_color(ACCENT));
                ui.label(RichText::new(" BilloTech ").small().strong().color(Color32::BLACK).background_color(PURPLE));
                ui.add_space(12.0);
                for (t, label) in [(Tab::Run, "Run"), (Tab::Playbooks, "Playbooks"), (Tab::History, "History"), (Tab::Settings, "Settings")] {
                    if ui.selectable_label(self.tab == t, RichText::new(label).strong()).clicked() {
                        self.tab = t;
                        if t == Tab::History { self.history = self.store.list_case(Some(&self.case), 500).unwrap_or_default(); self.viewing = None }
                        if t == Tab::Settings { self.load_keys() }
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(format!("{} components · {} running", self.comps.len(), self.live.len())).color(DIM));
                    let resp = ui.add(egui::TextEdit::singleline(&mut self.case).desired_width(140.0).hint_text("case"));
                    if resp.lost_focus() {
                        let c = self.case.trim().to_string();
                        self.case = if c.is_empty() { "general".into() } else { c };
                        self.cases = self.store.cases().unwrap_or_default();
                        self.note = format!("case: {}", self.case);
                    }
                    let known: Vec<String> = self.cases.iter().map(|c| c.0.clone()).collect();
                    egui::ComboBox::from_id_salt("cases").selected_text("Case").width(70.0).show_ui(ui, |ui| {
                        for k in known { if ui.selectable_label(self.case == k, &k).clicked() { self.case = k } }
                    });
                });
            });
        });
        egui::Panel::bottom("note").frame(egui::Frame::new().fill(PANEL).inner_margin(egui::Margin::symmetric(14, 4))).show(ui, |ui| {
            ui.label(RichText::new(if self.note.is_empty() { self.home.root.display().to_string() } else { self.note.clone() }).small().color(DIM));
        });
        egui::Panel::left("comps").frame(egui::Frame::new().fill(PANEL).inner_margin(10.0)).exact_size(210.0).resizable(false)
            .show(ui, |ui| self.sidebar(ui));
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BG).inner_margin(18.0)).show(ui, |ui| match self.tab {
            Tab::Run => self.run_view(ui),
            Tab::History => self.history_view(ui),
            Tab::Playbooks => self.playbooks_view(ui),
            Tab::Settings => self.keys_view(ui),
        });
    }

    fn on_exit(&mut self) {
        for l in self.live.values() { if let Some(p) = l.pid { runner::stop(p) } }
    }
}
