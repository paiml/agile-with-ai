//! The binary itself: the command the lab text tells the learner to run.

use std::path::Path;
use std::process::Command;

#[test]
fn the_incident_command_exits_one_with_the_captured_output() {
    let lab = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let out = Command::new(env!("CARGO_BIN_EXE_lab-check"))
        .args(["week", "incident/week.csv"])
        .current_dir(&lab)
        .output()
        .expect("run");
    assert_eq!(out.status.code(), Some(1));
    let want = std::fs::read(lab.join("incident/EXPECTED.txt")).expect("capture");
    assert_eq!(out.stdout, want);
}
