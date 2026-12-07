//! The full-screen Oz app in the terminal.
use anyhow::Result;
use crossterm::{
    event::{self, Event as CEvent, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use oz_core::{registry, runner, Comp, Event, Home, Kind, Row, Status, Store};
use ratatui::{prelude::*, widgets::*};
use std::{collections::HashMap, io, sync::Arc, time::Duration};
use tokio::sync::mpsc::{self, UnboundedSender};

type Term = Terminal<CrosstermBackend<io::Stdout>>;
const ACCENT: Color = Color::Rgb(45, 214, 174);
const PURPLE: Color = Color::Rgb(155, 129, 182);
const DIM: Color = Color::Rgb(110, 120, 110);

#[derive(PartialEq)]
enum Focus { List, Input }

struct Live { id: i64, pid: Option<u32> }

struct App {
    home: Arc<Home>,
    store: Store,
    comps: Vec<Comp>,
    sel: usize,
    input: String,
    focus: Focus,
    out: HashMap<usize, Vec<String>>,
    live: HashMap<usize, Live>,
    scroll: u16,
    follow: bool,
    history: Option<Vec<Row>>,
    note: String,
    case: String,
}

pub async fn run(home: Arc<Home>, store: Store, case: String) -> Result<()> {
    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;
    let mut term = Terminal::new(CrosstermBackend::new(io::stdout()))?;
    let res = main_loop(&mut term, home, store, case).await;
    disable_raw_mode()?;
    execute!(term.backend_mut(), LeaveAlternateScreen)?;
    term.show_cursor()?;
    res
}

const HELP: &str = "↑↓ pick · Tab type args · Enter run · x stop · o open page · h history · c clear · q quit";

async fn main_loop(term: &mut Term, home: Arc<Home>, store: Store, case: String) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let mut app = App {
        home, store, comps: registry::all(), sel: 0, input: String::new(), focus: Focus::List,
        out: HashMap::new(), live: HashMap::new(), scroll: 0, follow: true, history: None, note: HELP.into(), case,
    };
    loop {
        while let Ok(ev) = rx.try_recv() { app.on_event(ev) }
        term.draw(|f| app.draw(f))?;
        if !event::poll(Duration::from_millis(50))? { continue }
        let CEvent::Key(k) = event::read()? else { continue };
        if k.kind != KeyEventKind::Press { continue }
        if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) { break }
        match app.focus {
            Focus::Input => match k.code {
                KeyCode::Esc | KeyCode::Tab => app.focus = Focus::List,
                KeyCode::Enter => { app.launch(term, &tx).await?; app.focus = Focus::List }
                KeyCode::Backspace => { app.input.pop(); }
                KeyCode::Char(ch) => app.input.push(ch),
                _ => {}
            },
            Focus::List => match k.code {
                KeyCode::Char('q') => break,
                KeyCode::Up | KeyCode::Char('k') => { app.sel = app.sel.saturating_sub(1); app.reset_view() }
                KeyCode::Down | KeyCode::Char('j') => { if app.sel + 1 < app.comps.len() { app.sel += 1 } app.reset_view() }
                KeyCode::Tab | KeyCode::Char('i') | KeyCode::Char('/') => app.focus = Focus::Input,
                KeyCode::Enter => app.launch(term, &tx).await?,
                KeyCode::Char('x') => app.stop(),
                KeyCode::Char('o') => app.open(),
                KeyCode::Char('h') => app.toggle_history(),
                KeyCode::Char('c') => { app.out.remove(&app.sel); }
                KeyCode::PageUp => { app.follow = false; app.scroll = app.scroll.saturating_sub(15) }
                KeyCode::PageDown => { app.follow = false; app.scroll = app.scroll.saturating_add(15) }
                KeyCode::End => app.follow = true,
                _ => {}
            },
        }
    }
    for l in app.live.values() { if let Some(p) = l.pid { runner::stop(p) } }
    Ok(())
}

impl App {
    fn cur(&self) -> &Comp { &self.comps[self.sel] }
    fn reset_view(&mut self) { self.scroll = 0; self.follow = true; self.history = None }

    fn push(&mut self, i: usize, s: String) {
        let b = self.out.entry(i).or_default();
        b.push(s);
        if b.len() > 8000 { b.drain(0..2000); }
    }

    fn on_event(&mut self, e: Event) {
        match e {
            Event::Started { tag, id, pid } => { self.live.insert(tag, Live { id, pid }); }
            Event::Line { tag, text } => self.push(tag, text),
            Event::Done { tag, code } => {
                let id = self.live.remove(&tag).map(|l| l.id).unwrap_or(0);
                let code = code.map(|c| c.to_string()).unwrap_or_else(|| "—".into());
                self.push(tag, format!("── done · exit {code} · saved as run #{id}"));
            }
        }
    }

    async fn launch(&mut self, term: &mut Term, tx: &UnboundedSender<Event>) -> Result<()> {
        let i = self.sel;
        let c = self.comps[i].clone();
        if self.live.contains_key(&i) { self.note = format!("{} is running — x stops it", c.name); return Ok(()) }
        let Some(args) = shlex::split(&self.input) else { self.note = "unbalanced quotes".into(); return Ok(()) };
        self.input.clear();
        self.reset_view();
        self.note = HELP.into();
        self.push(i, format!("$ oz {} {}", c.name, args.join(" ")));
        if c.interactive {
            disable_raw_mode()?;
            execute!(io::stdout(), LeaveAlternateScreen)?;
            let r = runner::interactive(&self.home, &c, &args, &self.case, &self.store).await;
            enable_raw_mode()?;
            execute!(io::stdout(), EnterAlternateScreen)?;
            term.clear()?;
            match r {
                Ok(code) => self.push(i, format!("── session ended · exit {}", code.map(|c| c.to_string()).unwrap_or_else(|| "—".into()))),
                Err(e) => self.push(i, format!("✘ {e:#}")),
            }
            return Ok(());
        }
        tokio::spawn(runner::run(self.home.clone(), c, args, self.case.clone(), self.store.clone(), tx.clone(), i, true));
        Ok(())
    }

    fn stop(&mut self) {
        let name = self.cur().name;
        match self.live.get(&self.sel).and_then(|l| l.pid) {
            Some(p) => { runner::stop(p); self.note = format!("stopping {name}") }
            None => self.note = format!("{name} is not running"),
        }
    }

    fn open(&mut self) {
        let url = match self.cur().kind {
            Kind::Web(p) => format!("http://127.0.0.1:{p}"),
            Kind::Link(u) => u.to_string(),
            _ => { self.note = "nothing to open for this one".into(); return }
        };
        self.note = match runner::open_url(&url) { Ok(_) => format!("opened {url}"), Err(e) => format!("{url} ({e})") };
    }

    fn toggle_history(&mut self) {
        self.history = match self.history { Some(_) => None, None => self.store.list_case(Some(&self.case), 300).ok() };
    }

    fn draw(&self, f: &mut Frame) {
        let rows = Layout::vertical([Constraint::Length(1), Constraint::Min(6), Constraint::Length(3), Constraint::Length(1)]).split(f.area());
        let header = Line::from(vec![
            Span::styled(" OZ ", Style::new().fg(Color::Black).bg(ACCENT).bold()),
            Span::styled(" BilloTech ", Style::new().fg(Color::Black).bg(PURPLE)),
            Span::styled(format!("  case {} · {} components · {} running", self.case, self.comps.len(), self.live.len()), Style::new().fg(DIM)),
        ]);
        f.render_widget(Paragraph::new(header), rows[0]);

        let body = Layout::horizontal([Constraint::Length(24), Constraint::Min(30)]).split(rows[1]);
        self.draw_list(f, body[0]);
        if let Some(h) = &self.history { self.draw_history(f, body[1], h) } else { self.draw_output(f, body[1]) }

        let c = self.cur();
        let ib = Block::bordered()
            .title(format!(" oz {} ", c.name))
            .border_style(Style::new().fg(if self.focus == Focus::Input { ACCENT } else { DIM }));
        let shown = if self.input.is_empty() && self.focus != Focus::Input {
            Line::styled(c.hint, Style::new().fg(DIM).italic())
        } else { Line::raw(self.input.as_str()) };
        f.render_widget(Paragraph::new(shown).block(ib), rows[2]);
        if self.focus == Focus::Input {
            f.set_cursor_position((rows[2].x + 1 + self.input.chars().count() as u16, rows[2].y + 1));
        }
        f.render_widget(Paragraph::new(Line::styled(format!(" {}", self.note), Style::new().fg(DIM))), rows[3]);
    }

    fn draw_list(&self, f: &mut Frame, area: Rect) {
        let mut items = Vec::new();
        let mut sel_row = 0;
        let mut last = "";
        for (i, c) in self.comps.iter().enumerate() {
            if c.group != last {
                items.push(ListItem::new(Line::styled(format!(" {}", c.group.to_uppercase()), Style::new().fg(DIM).bold())));
                last = c.group;
            }
            let (dot, col) = if self.live.contains_key(&i) { ("▶", Color::Cyan) } else {
                match c.status(&self.home) {
                    Status::Ready => ("●", ACCENT),
                    Status::NeedsKey(_) => ("●", Color::Yellow),
                    Status::NotBuilt => ("●", Color::Red),
                }
            };
            if i == self.sel { sel_row = items.len() }
            items.push(ListItem::new(Line::from(vec![Span::styled(format!("  {dot} "), Style::new().fg(col)), Span::raw(c.name)])));
        }
        let mut st = ListState::default();
        st.select(Some(sel_row));
        let block = Block::bordered().title(" components ")
            .border_style(Style::new().fg(if self.focus == Focus::List { ACCENT } else { DIM }));
        f.render_stateful_widget(List::new(items).block(block).highlight_style(Style::new().bg(Color::Rgb(18, 52, 46)).bold()), area, &mut st);
    }

    fn draw_output(&self, f: &mut Frame, area: Rect) {
        let c = self.cur();
        let state = if self.live.contains_key(&self.sel) { "running".to_string() } else {
            match c.status(&self.home) {
                Status::Ready => "ready".into(),
                Status::NeedsKey(k) => format!("needs {}", k.join(", ")),
                Status::NotBuilt => "not built — run ./install.sh".into(),
            }
        };
        let lines: Vec<Line> = match self.out.get(&self.sel) {
            Some(b) => b.iter().map(|s| {
                let st = if s.starts_with("$ ") { Style::new().fg(ACCENT).bold() }
                    else if s.starts_with("──") { Style::new().fg(DIM) }
                    else if s.starts_with('✘') { Style::new().fg(Color::Red) }
                    else { Style::new() };
                Line::styled(s.as_str(), st)
            }).collect(),
            None => vec![
                Line::styled(format!("{}  ·  {}", c.name, c.kind_label()), Style::new().fg(ACCENT).bold()),
                Line::raw(""),
                Line::raw(format!("status   {state}")),
                Line::raw(format!("example  oz {} {}", c.name, c.hint)),
                Line::raw(""),
                Line::styled("Tab to type arguments, Enter to run.", Style::new().fg(DIM)),
            ],
        };
        let inner = area.height.saturating_sub(2) as usize;
        let scroll = if self.follow { lines.len().saturating_sub(inner) as u16 } else { self.scroll };
        let block = Block::bordered().title(format!(" {} · {} ", c.name, state)).border_style(Style::new().fg(DIM));
        f.render_widget(Paragraph::new(lines).block(block).scroll((scroll, 0)), area);
    }

    fn draw_history(&self, f: &mut Frame, area: Rect, rows: &[Row]) {
        let body = rows.iter().map(|r| Row_::new(vec![
            r.id.to_string(), r.comp.clone(), r.started.clone(),
            r.code.map(|c| c.to_string()).unwrap_or_else(|| "—".into()), r.args.clone(),
        ]));
        let t = Table::new(body, [Constraint::Length(6), Constraint::Length(13), Constraint::Length(20), Constraint::Length(5), Constraint::Min(10)])
            .header(Row_::new(vec!["run", "component", "started", "exit", "args"]).style(Style::new().fg(ACCENT).bold()))
            .block(Block::bordered().title(format!(" history · case {} · `oz export --case {}` makes the report · h closes ", self.case, self.case)).border_style(Style::new().fg(DIM)));
        f.render_widget(t, area);
    }
}

use ratatui::widgets::Row as Row_;
