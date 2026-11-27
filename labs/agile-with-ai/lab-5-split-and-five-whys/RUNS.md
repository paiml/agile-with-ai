# Captured runs

Every command in this lab's README, run in a fresh clone. cargo 1.100.0 (3acc79c0c 2026-11-05).

## Before the learner writes anything

```console
$ cargo run -q -p lab-check -- split backlog.csv starter/plan/tasks.csv
split check FAILED
  DEMO-DRAFT: 0 tasks, split it into at least 2
  SHEET-IMPORT: 0 tasks, split it into at least 2
  CAPACITY-ON-CHANGE: 0 tasks, split it into at least 2
  EVIDENCE-NOT-EMPTY: 0 tasks, split it into at least 2
  BUG-REPORT-TEMPLATE: 0 tasks, split it into at least 2
  DEMO-VIDEO: 0 tasks, split it into at least 2
  BUILD-SERVER: 0 tasks, split it into at least 2
  SPLIT-PROMPT: 0 tasks, split it into at least 2
  NOTES-SUMMARY-CHECK: 0 tasks, split it into at least 2
  OLD-TASK-REPORT: 0 tasks, split it into at least 2
```

Exit code: 1

```console
$ cargo run -q -p lab-check -- week incident/week.csv
week check FAILED
  11 tasks planned, a week holds 10 four-hour blocks (2 a day, 5 days)
  does not fit: OLD-TASK-REPORT / first-cut
```

Exit code: 1

```console
$ cargo run -q -p lab-check -- whys . starter/plan/five-whys.txt
whys check FAILED
  line 2: fill this line in
  line 3: fill this line in
  line 4: fill this line in
  line 5: fill this line in
  line 6: fill this line in
  line 7: fill this line in
  line 8: fill this line in
  line 9: fill this line in
  line 10: fill this line in
  line 11: fill this line in
  line 12: fill this line in
  line 13: fill this line in
```

Exit code: 1

```console
$ cargo run -q -p lab-check -- note starter/plan/demo-note.md
note check FAILED
  a TODO is still in the note
```

Exit code: 1

```console
$ cargo test -q --manifest-path starter/Cargo.toml

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
step_1_every_ticket_is_split_into_tasks_of_four_hours_or_less --- FAILED
step_2_five_whys_with_evidence_ends_in_an_action --- FAILED
step_3_weekly_demo_note_is_complete --- FAILED

failures:

---- step_1_every_ticket_is_split_into_tasks_of_four_hours_or_less stdout ----

thread 'step_1_every_ticket_is_split_into_tasks_of_four_hours_or_less' (703225) panicked at tests/lab.rs:21:9:
not yet:
  DEMO-DRAFT: 0 tasks, split it into at least 2
  SHEET-IMPORT: 0 tasks, split it into at least 2
  CAPACITY-ON-CHANGE: 0 tasks, split it into at least 2
  EVIDENCE-NOT-EMPTY: 0 tasks, split it into at least 2
  BUG-REPORT-TEMPLATE: 0 tasks, split it into at least 2
  DEMO-VIDEO: 0 tasks, split it into at least 2
  BUILD-SERVER: 0 tasks, split it into at least 2
  SPLIT-PROMPT: 0 tasks, split it into at least 2
  NOTES-SUMMARY-CHECK: 0 tasks, split it into at least 2
  OLD-TASK-REPORT: 0 tasks, split it into at least 2

---- step_2_five_whys_with_evidence_ends_in_an_action stdout ----

thread 'step_2_five_whys_with_evidence_ends_in_an_action' (703226) panicked at tests/lab.rs:21:9:
not yet:
  line 2: fill this line in
  line 3: fill this line in
  line 4: fill this line in
  line 5: fill this line in
  line 6: fill this line in
  line 7: fill this line in
  line 8: fill this line in
  line 9: fill this line in
  line 10: fill this line in
  line 11: fill this line in
  line 12: fill this line in
  line 13: fill this line in
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace

---- step_3_weekly_demo_note_is_complete stdout ----

thread 'step_3_weekly_demo_note_is_complete' (703227) panicked at tests/lab.rs:21:9:
not yet:
  a TODO is still in the note


failures:
    step_1_every_ticket_is_split_into_tasks_of_four_hours_or_less
    step_2_five_whys_with_evidence_ends_in_an_action
    step_3_weekly_demo_note_is_complete

test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

error: test failed, to rerun pass `--test lab`
```

Exit code: 101

## With the three files filled in (the worked answer copied into starter/plan)

```console
$ cargo run -q -p lab-check -- split backlog.csv starter/plan/tasks.csv
split check OK
```

Exit code: 0

```console
$ cargo run -q -p lab-check -- whys . starter/plan/five-whys.txt
whys check OK
```

Exit code: 0

```console
$ cargo run -q -p lab-check -- note starter/plan/demo-note.md
note check OK
```

Exit code: 0

```console
$ cargo test -q --manifest-path starter/Cargo.toml

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 3 tests
...
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
```

Exit code: 0
