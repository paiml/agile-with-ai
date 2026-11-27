//! The `lab-check` command line. Exit 0 accepted, 1 refused, 2 usage or read error.

use std::io::Write;
use std::path::Path;

use crate::{check_backlog, check_note, check_split, check_week, check_whys};
use crate::{parse_backlog, parse_tasks};

pub const USAGE: &str = "usage:
  lab-check backlog <backlog.csv>
  lab-check split   <backlog.csv> <tasks.csv>
  lab-check week    <week.csv>
  lab-check whys    <lab-folder> <five-whys.txt>
  lab-check note    <demo-note.md>";

fn read(path: &str) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// The outer error is a usage or read error, the inner one a refusal.
fn check(args: &[&str]) -> Result<Result<(), Vec<String>>, String> {
    Ok(match args {
        ["backlog", b] => check_backlog(&parse_backlog(&read(b)?)?),
        ["split", b, t] => check_split(&parse_backlog(&read(b)?)?, &parse_tasks(&read(t)?)?),
        ["week", w] => check_week(&parse_tasks(&read(w)?)?),
        ["whys", root, f] => check_whys(&read(f)?, Path::new(root)),
        ["note", f] => check_note(&read(f)?),
        _ => return Err(USAGE.to_string()),
    })
}

/// Runs one command, writes its report to `out` and returns the exit code.
pub fn run(args: &[&str], out: &mut dyn Write) -> std::io::Result<i32> {
    let name = args.first().copied().unwrap_or_default();
    match check(args) {
        Ok(Ok(())) => {
            writeln!(out, "{name} check OK")?;
            Ok(0)
        }
        Ok(Err(problems)) => {
            writeln!(out, "{name} check FAILED")?;
            for p in problems {
                writeln!(out, "  {p}")?;
            }
            Ok(1)
        }
        Err(e) => {
            writeln!(out, "{e}")?;
            Ok(2)
        }
    }
}
