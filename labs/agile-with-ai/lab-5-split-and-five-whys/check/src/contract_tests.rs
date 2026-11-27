//! Falsification tests for `../contracts/lab-check-v1.yaml`, run against the lab files.

use std::io::{self, Write};
use std::path::{Path, PathBuf};

use crate::{
    check_backlog, check_note, check_split, check_week, check_whys, cli, parse_backlog,
    parse_tasks, Task, Ticket,
};

fn lab() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn file(name: &str) -> String {
    std::fs::read_to_string(lab().join(name)).expect(name)
}

fn refused(r: Result<(), Vec<String>>, needle: &str) {
    let problems = r.expect_err(needle);
    assert!(
        problems.iter().any(|p| p.contains(needle)),
        "{needle} not in {problems:?}"
    );
}

fn tickets() -> Vec<Ticket> {
    parse_backlog(&file("backlog.csv")).expect("backlog")
}

fn solved() -> Vec<Task> {
    parse_tasks(&file("solution/plan/tasks.csv")).expect("tasks")
}

#[test]
fn falsify_backlog_is_ten_tickets_each_above_four_hours() {
    let good = tickets();
    assert_eq!(good.len(), 10);
    assert_eq!(check_backlog(&good), Ok(()));
    refused(check_backlog(&good[..9]), "9 tickets");
    let mut bad = good.clone();
    bad[0].effort = 4;
    refused(check_backlog(&bad), "nothing to split");
    let mut twice = good;
    twice[1].id = twice[0].id.clone();
    refused(check_backlog(&twice), "listed twice");
}

#[test]
fn falsify_bad_lines_are_refused() {
    for (text, needle) in [
        ("A,1,2", "expected 4 fields"),
        ("A,x,2,3", "not a whole number"),
        ("A,1,x,3", "not a whole number"),
        ("A,1,2,x", "not a whole number"),
    ] {
        assert!(parse_backlog(text).expect_err(text).contains(needle));
    }
    assert!(parse_tasks("A,b,1")
        .expect_err("short")
        .contains("expected 4"));
    assert!(parse_tasks("A,b,x,done")
        .expect_err("nan")
        .contains("whole"));
    let ok = parse_tasks("# c\n\nA,b,1,one, two\n").expect("commas");
    assert_eq!(ok[0].done_when, "one, two");
}

#[test]
fn falsify_split_rules() {
    let (k, good) = (tickets(), solved());
    assert_eq!(check_split(&k, &good), Ok(()));
    refused(check_split(&k, &[]), "split it into at least 2");
    refused(check_split(&k, &good[1..]), "1 tasks");
    for hours in [0, 5] {
        let mut t = good.clone();
        t[0].hours = hours;
        refused(check_split(&k, &t), "a task is 1 to 4");
    }
    let mut t = good.clone();
    t[0].ticket = "NOPE".into();
    refused(check_split(&k, &t), "no such ticket");
    let mut t = good.clone();
    t[1].task = t[0].task.clone();
    refused(check_split(&k, &t), "its own name");
    let mut t = good.clone();
    t[0].task = String::new();
    refused(check_split(&k, &t), "its own name");
    let mut t = good;
    t[0].done_when = "TODO".into();
    refused(check_split(&k, &t), "how you know it is done");
}

#[test]
fn falsify_week_over_capacity_is_refused() {
    let week = parse_tasks(&file("incident/week.csv")).expect("week");
    assert_eq!(week.len(), 11);
    refused(check_week(&week), "11 tasks planned");
    refused(check_week(&week), "does not fit");
    assert_eq!(check_week(&week[..10]), Ok(()));
    let mut long = week[..10].to_vec();
    long[0].hours = 5;
    refused(check_week(&long), "longer than one block");
}

#[test]
fn falsify_whys_rules() {
    let root = lab();
    let good = file("solution/plan/five-whys.txt");
    assert_eq!(check_whys(&good, &root), Ok(()));
    let without = |prefix: &str| -> String {
        good.lines()
            .filter(|l| !l.starts_with(prefix))
            .map(|l| format!("{l}\n"))
            .collect()
    };
    refused(check_whys(&without("Problem"), &root), "no Problem line");
    refused(check_whys(&without("Action"), &root), "no Action line");
    refused(check_whys(&without("Evidence"), &root), "no Evidence line");
    refused(check_whys("", &root), "0 whys");
    let four: String = (1..5)
        .map(|n| format!("Why: {n}\nEvidence: backlog.csv\n"))
        .collect();
    refused(check_whys(&four, &root), "4 whys");
    refused(
        check_whys("Why: Same\nEvidence: backlog.csv\nWhy: same\n", &root),
        "repeats",
    );
    refused(check_whys("Why: last one\n", &root), "no Evidence line");
    refused(check_whys("Evidence: backlog.csv\n", &root), "must follow");
    for name in [
        "missing.txt",
        "../starter/Cargo.toml",
        "/etc/hostname",
        "incident",
    ] {
        refused(
            check_whys(&format!("Why: a\nEvidence: {name}\n"), &root),
            "no file",
        );
    }
    refused(check_whys("Problem: TODO\n", &root), "fill this line in");
    refused(check_whys("Because: x\n", &root), "unknown line");
    refused(check_whys("no colon here\n", &root), "unknown line");
}

#[test]
fn falsify_note_rules() {
    let good = file("solution/plan/demo-note.md");
    assert_eq!(check_note(&good), Ok(()));
    refused(check_note(""), "missing section");
    refused(
        check_note("## Planned\n\n## Finished\ndone\n"),
        "'## Planned' is empty",
    );
    refused(check_note(&format!("{good}\nTODO\n")), "TODO");
    refused(check_note(&file("demo-note.template.md")), "TODO");
}

#[test]
fn starter_files_are_refused_and_match_the_template() {
    let root = lab();
    let t = parse_tasks(&file("starter/plan/tasks.csv")).expect("starter tasks");
    assert!(check_split(&tickets(), &t).is_err());
    assert!(check_whys(&file("starter/plan/five-whys.txt"), &root).is_err());
    assert_eq!(
        file("starter/plan/demo-note.md"),
        file("demo-note.template.md")
    );
}

#[test]
fn falsify_incident_output_matches_the_capture() {
    let week = lab().join("incident/week.csv");
    let mut out = Vec::new();
    let code = cli::run(&["week", &week.to_string_lossy()], &mut out).expect("write");
    assert_eq!(code, 1);
    assert_eq!(String::from_utf8_lossy(&out), file("incident/EXPECTED.txt"));
}

#[test]
fn falsify_exit_codes() {
    let root = lab();
    let p = |n: &str| root.join(n).to_string_lossy().into_owned();
    let (b, t, w) = (
        p("backlog.csv"),
        p("solution/plan/tasks.csv"),
        p("incident/week.csv"),
    );
    let (f, n, r) = (
        p("solution/plan/five-whys.txt"),
        p("solution/plan/demo-note.md"),
        p("."),
    );
    let r = r.trim_end_matches("/.").to_string();
    let missing = p("nope");
    let cases: [(&[&str], i32); 12] = [
        (&["backlog", &b], 0),
        (&["split", &b, &t], 0),
        (&["week", &w], 1),
        (&["whys", &r, &f], 0),
        (&["note", &n], 0),
        (&[], 2),
        (&["backlog", &missing], 2),
        (&["split", &b, &missing], 2),
        (&["split", &missing, &t], 2),
        (&["week", &missing], 2),
        (&["whys", &r, &missing], 2),
        (&["note", &missing], 2),
    ];
    for (args, code) in cases {
        let mut out = Vec::new();
        assert_eq!(cli::run(args, &mut out).expect("write"), code, "{args:?}");
        assert!(!out.is_empty());
    }
    // A file of the wrong shape is a read error, not a refusal.
    for args in [
        &["backlog", &n][..],
        &["split", &n, &t],
        &["split", &b, &n],
        &["week", &n],
    ] {
        assert_eq!(
            cli::run(args, &mut Vec::new()).expect("write"),
            2,
            "{args:?}"
        );
    }
}

/// Fails after `0` successful writes.
struct Broken(usize);

impl Write for Broken {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.0 == 0 {
            return Err(io::Error::other("closed"));
        }
        self.0 -= 1;
        Ok(buf.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn falsify_unwritable_report_is_an_error() {
    let w = lab()
        .join("incident/week.csv")
        .to_string_lossy()
        .into_owned();
    let n = lab()
        .join("solution/plan/demo-note.md")
        .to_string_lossy()
        .into_owned();
    assert!(cli::run(&["note", &n], &mut Broken(0)).is_err());
    assert!(cli::run(&[], &mut Broken(0)).is_err());
    // The header is several writes; fail on the first, then on a later one.
    assert!(cli::run(&["week", &w], &mut Broken(0)).is_err());
    assert!(cli::run(&["week", &w], &mut Broken(3)).is_err());
    assert!(Broken(0).flush().is_ok());
}

#[test]
fn falsify_round_two_defects() {
    // Defect 2: done_when must be a sentence, not one word.
    let mut tasks = solved();
    tasks[0].done_when = "done".to_string();
    refused(
        check_split(&tickets(), &tasks),
        "say how you know it is done",
    );
    // Defect 3: evidence must sit under incident/, not anywhere in the lab folder.
    let root = lab();
    let inside = check_whys("Why: a\nEvidence: incident/week.csv\n", &root);
    assert!(!inside.is_err_and(|e| e.iter().any(|p| p.contains("under incident/"))));
    for name in [
        "backlog.csv",
        "solution/plan/five-whys.txt",
        "incident/../backlog.csv",
    ] {
        refused(
            check_whys(&format!("Why: a\nEvidence: {name}\n"), &root),
            "under incident/",
        );
    }
    // Defect 4: value and risk are scores from 0 to 10.
    let mut scores = tickets();
    scores[0].value = 11;
    refused(check_backlog(&scores), "value 11 is not 0-10");
    let mut risks = tickets();
    risks[0].risk = 11;
    refused(check_backlog(&risks), "risk 11 is not 0-10");
}

#[test]
fn falsify_demo_note_names_the_ten_tasks() {
    let note = file("solution/plan/demo-note.md");
    for name in [
        "run-on-change",
        "read-tasks",
        "template",
        "refuse-empty",
        "write-backlog",
    ] {
        assert!(note.contains(name), "{name} not named in the note");
    }
}
