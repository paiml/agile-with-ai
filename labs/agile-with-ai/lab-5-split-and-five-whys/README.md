# Lab: split a backlog into 4-hour tasks with an AI assistant

Practice lab for module 5 of the course Agile With AI. It is not graded.

You need Rust (stable), git and an AI assistant. Run every command from this folder.
Your work goes in `starter/plan/`.

```sh
git clone --branch labs-agile-with-ai-2026-11-27-r3 --depth 1 https://github.com/paiml/agile-with-ai
cd agile-with-ai/labs/agile-with-ai/lab-5-split-and-five-whys
```

## Step 1: take the backlog of ten tickets and split it

`backlog.csv` holds ten tickets and `tickets.md` says what each one asks for.
In this lab one effort point is one hour, so every ticket is more than four hours.

Ask your assistant to split each ticket into tasks of four hours or less. Check
every task yourself, then write them to `starter/plan/tasks.csv`, one line each:
`ticket,task,hours,done_when`.

```sh
cargo run -q -p lab-check -- split backlog.csv starter/plan/tasks.csv
```

The check wants at least two tasks for every ticket, each 1 to 4 hours, with its
own name and a sentence saying how you know it is done. It does not compare the
task hours with the ticket's effort, so check that yourself.

## Step 2: run a five whys on one failure

Reproduce the failure. A team planned a week and one command now fails:

```sh
cargo run -q -p lab-check -- week incident/week.csv
```

It exits with code 1 and prints the text in `incident/EXPECTED.txt`. A week has
ten four-hour blocks, two a day for five days. The check counts tasks: each task
takes a whole block, even when it is shorter than four hours.

With your assistant, ask why it happened, then ask why about each answer until
you have at least five. Check each answer against a file in `incident/`. Write the
chain in `starter/plan/five-whys.txt`: a `Problem:` line, then pairs of `Why:` and
`Evidence:` lines, then an `Action:` line.

```sh
cargo run -q -p lab-check -- whys . starter/plan/five-whys.txt
```

The check cannot tell whether an answer is true. It only sees that each why has a
file behind it. Reading that file is your job.

## Step 3: write and post a weekly demo note

Fill in `starter/plan/demo-note.md` (the headings come from
`demo-note.template.md`): what you planned, what you finished, what the five whys
found and what changes next week.

```sh
cargo run -q -p lab-check -- note starter/plan/demo-note.md
```

Then post the note to your team or study group.

## Check the whole lab

```sh
cargo test --manifest-path starter/Cargo.toml
```

All three tests fail before you start and pass when the three files are complete.
`solution/` holds one worked answer; other answers can pass.
