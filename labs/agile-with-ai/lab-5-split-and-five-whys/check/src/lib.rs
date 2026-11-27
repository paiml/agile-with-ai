//! Checks for the Agile With AI module 5 lab: a backlog split into tasks of
//! four hours or less, a five whys chain with evidence, and a weekly demo note.
//!
//! Every check is a pure function of the text it is given (the five whys check
//! also asks whether each evidence file exists).
//!
//! Provable contract: `../contracts/lab-check-v1.yaml`.

pub mod cli;
#[cfg(test)]
mod contract_tests;

use std::collections::BTreeSet;
use std::path::{Component, Path};

/// The longest a task may be, in hours.
pub const MAX_TASK_HOURS: u32 = 4;
/// The highest value or risk score a ticket may carry.
pub const MAX_SCORE: u32 = 10;
/// Four-hour blocks in a week: two a day for five days.
pub const WEEK_BLOCKS: usize = 10;
/// Tickets in the lab backlog.
pub const BACKLOG_TICKETS: usize = 10;
/// Whys a chain needs.
pub const MIN_WHYS: usize = 5;
/// The headings a weekly demo note needs.
pub const NOTE_SECTIONS: [&str; 4] = [
    "## Planned",
    "## Finished",
    "## What the five whys found",
    "## What changes next week",
];

/// One backlog line: `id,value,effort,risk`. In this lab one effort point is one hour.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ticket {
    pub id: String,
    pub value: u32,
    pub effort: u32,
    pub risk: u32,
}

/// One task line: `ticket,task,hours,done_when`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Task {
    pub ticket: String,
    pub task: String,
    pub hours: u32,
    pub done_when: String,
}

/// Lines that carry data, with their 1-based number.
fn data_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(n, l)| (n + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
}

/// True for text a learner has not filled in yet.
fn unfilled(s: &str) -> bool {
    let s = s.trim();
    s.is_empty() || s.contains("TODO")
}

fn number(s: &str, line: usize) -> Result<u32, String> {
    s.trim()
        .parse()
        .map_err(|_| format!("line {line}: '{}' is not a whole number", s.trim()))
}

/// Reads a backlog file.
pub fn parse_backlog(text: &str) -> Result<Vec<Ticket>, String> {
    data_lines(text)
        .map(|(line, raw)| {
            let f: Vec<&str> = raw.split(',').map(str::trim).collect();
            let [id, value, effort, risk] = f.as_slice() else {
                return Err(format!(
                    "line {line}: expected 4 fields: id,value,effort,risk"
                ));
            };
            Ok(Ticket {
                id: (*id).to_string(),
                value: number(value, line)?,
                effort: number(effort, line)?,
                risk: number(risk, line)?,
            })
        })
        .collect()
}

/// Reads a task file. The last field may contain commas.
pub fn parse_tasks(text: &str) -> Result<Vec<Task>, String> {
    data_lines(text)
        .map(|(line, raw)| {
            let f: Vec<&str> = raw.splitn(4, ',').map(str::trim).collect();
            let [ticket, task, hours, done_when] = f.as_slice() else {
                return Err(format!(
                    "line {line}: expected 4 fields: ticket,task,hours,done_when"
                ));
            };
            Ok(Task {
                ticket: (*ticket).to_string(),
                task: (*task).to_string(),
                hours: number(hours, line)?,
                done_when: (*done_when).to_string(),
            })
        })
        .collect()
}

fn verdict(problems: Vec<String>) -> Result<(), Vec<String>> {
    if problems.is_empty() {
        Ok(())
    } else {
        Err(problems)
    }
}

/// The start state: ten distinct tickets, each larger than one task.
pub fn check_backlog(tickets: &[Ticket]) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    if tickets.len() != BACKLOG_TICKETS {
        problems.push(format!(
            "{} tickets, expected {BACKLOG_TICKETS}",
            tickets.len()
        ));
    }
    let mut seen = BTreeSet::new();
    for t in tickets {
        if !seen.insert(t.id.as_str()) {
            problems.push(format!("{}: listed twice", t.id));
        }
        if t.effort <= MAX_TASK_HOURS {
            problems.push(format!("{}: {} hours, nothing to split", t.id, t.effort));
        }
        for (name, score) in [("value", t.value), ("risk", t.risk)] {
            if score > MAX_SCORE {
                problems.push(format!("{}: {name} {score} is not 0-10", t.id));
            }
        }
    }
    verdict(problems)
}

/// A done_when is a sentence: at least three words.
fn is_sentence(s: &str) -> bool {
    s.split_whitespace().count() >= 3
}

/// Every ticket is split into at least two defined tasks of one to four hours.
pub fn check_split(tickets: &[Ticket], tasks: &[Task]) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    let mut seen = BTreeSet::new();
    for t in tasks {
        let name = format!("{} / {}", t.ticket, t.task);
        if !tickets.iter().any(|k| k.id == t.ticket) {
            problems.push(format!("{name}: no such ticket in the backlog"));
        }
        if unfilled(&t.task) || !seen.insert((t.ticket.as_str(), t.task.as_str())) {
            problems.push(format!("{name}: the task needs its own name"));
        }
        if t.hours == 0 || t.hours > MAX_TASK_HOURS {
            problems.push(format!(
                "{name}: {} hours, a task is 1 to {MAX_TASK_HOURS}",
                t.hours
            ));
        }
        if unfilled(&t.done_when) || !is_sentence(&t.done_when) {
            problems.push(format!("{name}: say how you know it is done"));
        }
    }
    for k in tickets {
        let n = tasks.iter().filter(|t| t.ticket == k.id).count();
        if n < 2 {
            problems.push(format!("{}: {n} tasks, split it into at least 2", k.id));
        }
    }
    verdict(problems)
}

/// A week holds ten tasks of at most four hours.
pub fn check_week(tasks: &[Task]) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    if tasks.len() > WEEK_BLOCKS {
        problems.push(format!(
            "{} tasks planned, a week holds {WEEK_BLOCKS} four-hour blocks (2 a day, 5 days)",
            tasks.len()
        ));
        for t in &tasks[WEEK_BLOCKS..] {
            problems.push(format!("does not fit: {} / {}", t.ticket, t.task));
        }
    }
    for t in tasks.iter().filter(|t| t.hours > MAX_TASK_HOURS) {
        problems.push(format!(
            "longer than one block: {} / {} ({} hours)",
            t.ticket, t.task, t.hours
        ));
    }
    verdict(problems)
}

/// True when `name` is a file below `root`, named by a plain relative path.
fn evidence_exists(root: &Path, name: &str) -> bool {
    let path = Path::new(name);
    path.starts_with("incident")
        && path.components().all(|c| matches!(c, Component::Normal(_)))
        && root.join(path).is_file()
}

/// What a five whys file has shown so far.
#[derive(Default)]
struct Chain {
    problems: Vec<String>,
    whys: BTreeSet<String>,
    count: usize,
    has_problem: bool,
    has_action: bool,
    /// The line of a why that still waits for its evidence.
    waiting: Option<usize>,
}

impl Chain {
    /// Reports a why that nothing followed with evidence.
    fn close_why(&mut self) {
        if let Some(w) = self.waiting.take() {
            self.problems
                .push(format!("line {w}: this why has no Evidence line after it"));
        }
    }

    fn why(&mut self, line: usize, text: &str) {
        self.count += 1;
        self.waiting = Some(line);
        if !self.whys.insert(text.to_lowercase()) && !unfilled(text) {
            self.problems
                .push(format!("line {line}: this why repeats an earlier one"));
        }
    }

    fn evidence(&mut self, line: usize, name: &str, root: &Path) {
        if self.waiting.take().is_none() {
            self.problems
                .push(format!("line {line}: Evidence must follow a Why"));
        }
        if !unfilled(name) && !evidence_exists(root, name) {
            self.problems
                .push(format!("line {line}: no file '{name}' under incident/"));
        }
    }

    fn read(&mut self, line: usize, raw: &str, root: &Path) {
        let (key, rest) = raw.split_once(':').unwrap_or((raw, ""));
        let rest = rest.trim();
        if key != "Evidence" {
            self.close_why();
        }
        if unfilled(rest) {
            self.problems
                .push(format!("line {line}: fill this line in"));
        }
        match key {
            "Problem" => self.has_problem = true,
            "Action" => self.has_action = true,
            "Why" => self.why(line, rest),
            "Evidence" => self.evidence(line, rest, root),
            _ => self
                .problems
                .push(format!("line {line}: unknown line '{key}'")),
        }
    }

    fn finish(mut self) -> Vec<String> {
        self.close_why();
        if !self.has_problem {
            self.problems.push("no Problem line".to_string());
        }
        if self.count < MIN_WHYS {
            self.problems
                .push(format!("{} whys, ask at least {MIN_WHYS}", self.count));
        }
        if !self.has_action {
            self.problems.push("no Action line".to_string());
        }
        self.problems
    }
}

/// A chain needs a problem, five or more distinct whys, each followed by an
/// evidence file that exists under `root`, and an action.
pub fn check_whys(text: &str, root: &Path) -> Result<(), Vec<String>> {
    let mut chain = Chain::default();
    for (line, raw) in data_lines(text) {
        chain.read(line, raw, root);
    }
    verdict(chain.finish())
}

/// A demo note has all four sections, each with text, and no TODO left.
pub fn check_note(text: &str) -> Result<(), Vec<String>> {
    let mut problems = Vec::new();
    for heading in NOTE_SECTIONS {
        let mut lines = text.lines().map(str::trim);
        if !lines.any(|l| l == heading) {
            problems.push(format!("missing section '{heading}'"));
            continue;
        }
        let filled = lines
            .take_while(|l| !l.starts_with("## "))
            .any(|l| !l.is_empty());
        if !filled {
            problems.push(format!("section '{heading}' is empty"));
        }
    }
    if text.contains("TODO") {
        problems.push("a TODO is still in the note".to_string());
    }
    verdict(problems)
}
