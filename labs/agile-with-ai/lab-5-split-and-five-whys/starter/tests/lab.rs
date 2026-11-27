//! The lab suite. The same file grades `starter/` and `solution/`.

use std::path::{Path, PathBuf};

use lab_check::{check_note, check_split, check_whys, parse_backlog, parse_tasks};

fn here() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn lab() -> PathBuf {
    here().join("..")
}

fn read(path: PathBuf) -> String {
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn report(r: Result<(), Vec<String>>) {
    if let Err(problems) = r {
        panic!("not yet:\n  {}", problems.join("\n  "));
    }
}

#[test]
fn step_1_every_ticket_is_split_into_tasks_of_four_hours_or_less() {
    let tickets = parse_backlog(&read(lab().join("backlog.csv"))).expect("backlog.csv");
    let tasks = parse_tasks(&read(here().join("plan/tasks.csv"))).expect("plan/tasks.csv");
    report(check_split(&tickets, &tasks));
}

#[test]
fn step_2_five_whys_with_evidence_ends_in_an_action() {
    report(check_whys(&read(here().join("plan/five-whys.txt")), &lab()));
}

#[test]
fn step_3_weekly_demo_note_is_complete() {
    report(check_note(&read(here().join("plan/demo-note.md"))));
}
