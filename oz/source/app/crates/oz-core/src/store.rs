use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};
use std::{path::Path, sync::{Arc, Mutex}};

/// Every run Oz makes is written here: what ran, with what, when, the exit code and the full output.
#[derive(Clone)]
pub struct Store(Arc<Mutex<Connection>>);

#[derive(Clone, Debug)]
pub struct Row {
    pub id: i64,
    pub case_name: String,
    pub comp: String,
    pub args: String,
    pub started: String,
    pub ended: Option<String>,
    pub code: Option<i32>,
    pub output: String,
}

const COLS: &str = "id, comp, args, started, ended, code, output, case_name";

impl Store {
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(d) = path.parent() { std::fs::create_dir_all(d)?; }
        let c = Connection::open(path)?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL;
             CREATE TABLE IF NOT EXISTS runs(
               id INTEGER PRIMARY KEY, comp TEXT NOT NULL, args TEXT NOT NULL,
               started TEXT NOT NULL, ended TEXT, code INTEGER, output TEXT NOT NULL DEFAULT '');
             CREATE INDEX IF NOT EXISTS runs_comp ON runs(comp);",
        )?;
        // Cases arrived in Oz 1.1: add the column to older logs in place.
        let has_case: bool = c.prepare("SELECT 1 FROM pragma_table_info('runs') WHERE name = 'case_name'")?.exists([])?;
        if !has_case { c.execute_batch("ALTER TABLE runs ADD COLUMN case_name TEXT NOT NULL DEFAULT 'general';")?; }
        c.execute_batch("CREATE INDEX IF NOT EXISTS runs_case ON runs(case_name);")?;
        Ok(Self(Arc::new(Mutex::new(c))))
    }

    fn now() -> String { chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string() }

    pub fn start(&self, comp: &str, args: &str, case: &str) -> Result<i64> {
        let c = self.0.lock().unwrap();
        c.execute("INSERT INTO runs(comp, args, started, case_name) VALUES(?1, ?2, ?3, ?4)", params![comp, args, Self::now(), case])?;
        Ok(c.last_insert_rowid())
    }

    pub fn finish(&self, id: i64, code: Option<i32>, output: &str) -> Result<()> {
        self.0.lock().unwrap().execute(
            "UPDATE runs SET ended = ?1, code = ?2, output = ?3 WHERE id = ?4",
            params![Self::now(), code, output, id],
        )?;
        Ok(())
    }

    fn map(r: &rusqlite::Row) -> rusqlite::Result<Row> {
        Ok(Row { id: r.get(0)?, comp: r.get(1)?, args: r.get(2)?, started: r.get(3)?, ended: r.get(4)?, code: r.get(5)?, output: r.get(6)?, case_name: r.get(7)? })
    }

    pub fn list(&self, limit: usize) -> Result<Vec<Row>> { self.list_case(None, limit) }

    pub fn list_case(&self, case: Option<&str>, limit: usize) -> Result<Vec<Row>> {
        let c = self.0.lock().unwrap();
        let mut s = c.prepare(&format!("SELECT {COLS} FROM runs WHERE (?1 IS NULL OR case_name = ?1) ORDER BY id DESC LIMIT ?2"))?;
        let rows = s.query_map(params![case, limit as i64], Self::map)?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    /// Every case with its run count and last activity, newest first.
    pub fn cases(&self) -> Result<Vec<(String, i64, String)>> {
        let c = self.0.lock().unwrap();
        let mut s = c.prepare("SELECT case_name, COUNT(*), MAX(started) FROM runs GROUP BY case_name ORDER BY MAX(id) DESC")?;
        let rows = s.query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    }

    pub fn get(&self, id: i64) -> Result<Option<Row>> {
        let c = self.0.lock().unwrap();
        let row = c.query_row(&format!("SELECT {COLS} FROM runs WHERE id = ?1"), [id], Self::map).optional()?;
        Ok(row)
    }
}
