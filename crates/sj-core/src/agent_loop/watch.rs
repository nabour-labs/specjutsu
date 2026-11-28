//! `sj watch`: a live feed of the agent's work, built by polling the ledger and `tasks.md`.
//!
//! This is the testable core: no sleeping and no printing. The CLI calls [`WatchState::poll`]
//! on an interval and prints each [`Line`] after a local `HH:MM:SS` timestamp.

use std::collections::BTreeMap;
use std::fmt;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use super::task_number;
use crate::authoring::{self, Change};
use crate::ledger::{self, LedgerResult, Record};

/// One feed line, without its timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Line {
    /// A new ledger record: `test <IDs> <result>`, plus ` (was <prev>)` when the IDs' previous
    /// result differs. Several IDs are joined with `, `. `was` is shown only when every ID
    /// that has a previous record agrees on it.
    Test {
        ids: Vec<String>,
        result: LedgerResult,
        was: Option<LedgerResult>,
    },
    /// A task checked since the last poll: `task <number> done <checked>/<total>`.
    Task {
        number: String,
        checked: usize,
        total: usize,
    },
}

impl fmt::Display for Line {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Line::Test { ids, result, was } => {
                write!(f, "test {} {}", ids.join(", "), result.as_str())?;
                if let Some(was) = was {
                    write!(f, " (was {})", was.as_str())?;
                }
                Ok(())
            }
            Line::Task {
                number,
                checked,
                total,
            } => write!(f, "task {number} done {checked}/{total}"),
        }
    }
}

/// What the last poll saw. The first poll only fills it in and reports nothing.
#[derive(Debug)]
pub struct WatchState {
    root: PathBuf,
    change: Change,
    baseline_taken: bool,
    /// Bytes of the ledger already read (always at a line end).
    ledger_offset: u64,
    /// Each ID's latest ledger result.
    latest: BTreeMap<String, LedgerResult>,
    /// Task number to checked, as of the last poll.
    tasks: BTreeMap<String, bool>,
}

impl WatchState {
    pub fn new(root: &Path, change: Change) -> Self {
        WatchState {
            root: root.to_path_buf(),
            change,
            baseline_taken: false,
            ledger_offset: 0,
            latest: BTreeMap::new(),
            tasks: BTreeMap::new(),
        }
    }

    /// Read what changed since the last poll and return its lines, in order: test lines in
    /// ledger order, then task lines in tasks.md order.
    pub fn poll(&mut self) -> Result<Vec<Line>> {
        let report = self.baseline_taken;
        self.baseline_taken = true;
        let mut out = Vec::new();
        for r in self.new_records()? {
            let line = self.apply(&r);
            if report {
                out.push(line);
            }
        }
        out.extend(self.task_lines(report)?);
        Ok(out)
    }

    /// Records appended since the last poll. A trailing partial line is left for the next poll.
    fn new_records(&mut self) -> Result<Vec<Record>> {
        let p = ledger::path(&self.root);
        let mut f = match std::fs::File::open(&p) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e).with_context(|| format!("opening {}", p.display())),
        };
        let len = f.metadata()?.len();
        if len < self.ledger_offset {
            // The ledger was replaced or truncated: read it again from the start.
            self.ledger_offset = 0;
        }
        f.seek(SeekFrom::Start(self.ledger_offset))?;
        let mut buf = Vec::new();
        f.read_to_end(&mut buf)
            .with_context(|| format!("reading {}", p.display()))?;
        let Some(end) = buf.iter().rposition(|&b| b == b'\n') else {
            return Ok(Vec::new());
        };
        self.ledger_offset += end as u64 + 1;
        Ok(String::from_utf8_lossy(&buf[..end])
            .lines()
            .filter_map(|l| serde_json::from_str::<Record>(l).ok())
            .filter(|r| r.v == ledger::FORMAT)
            .collect())
    }

    /// Update each ID's latest result and describe the record.
    fn apply(&mut self, r: &Record) -> Line {
        let mut prev: Vec<LedgerResult> = Vec::new();
        for p in r.ids.iter().filter_map(|id| self.latest.get(id).copied()) {
            if !prev.contains(&p) {
                prev.push(p);
            }
        }
        let was = match prev[..] {
            [p] if p != r.result => Some(p),
            _ => None,
        };
        for id in &r.ids {
            self.latest.insert(id.clone(), r.result);
        }
        Line::Test {
            ids: r.ids.clone(),
            result: r.result,
            was,
        }
    }

    /// Re-read tasks.md; a line for each task that was unchecked last poll and is checked now.
    fn task_lines(&mut self, report: bool) -> Result<Vec<Line>> {
        let tasks = authoring::tasks(&self.change.dir.join("tasks.md"))?;
        let total = tasks.len();
        let checked = tasks.iter().filter(|t| t.done).count();
        let mut out = Vec::new();
        let mut now = BTreeMap::new();
        for t in &tasks {
            let number = task_number(&t.text).to_string();
            if report && t.done && self.tasks.get(&number) == Some(&false) {
                out.push(Line::Task {
                    number: number.clone(),
                    checked,
                    total,
                });
            }
            now.insert(number, t.done);
        }
        self.tasks = now;
        Ok(out)
    }
}
