# The ten tickets

The team in this lab maintains the `lab-check` tool in `check/`. In this lab one
effort point is one hour, so every ticket is more than four hours of work.
`backlog.csv` holds the scores; this file says what each ticket asks for.

| Ticket | Hours | What it asks for |
|---|---|---|
| DEMO-DRAFT | 8 | Add a command that drafts the weekly demo note from a task file, with the four headings of the template. |
| SHEET-IMPORT | 12 | Read a spreadsheet CSV export with named columns and write a backlog file, refusing rows with a missing score. |
| CAPACITY-ON-CHANGE | 6 | Run the week check whenever the week file changes, not only before the demo. |
| EVIDENCE-NOT-EMPTY | 5 | Refuse a five whys chain whose evidence file is empty. |
| BUG-REPORT-TEMPLATE | 5 | Write a bug report template that asks for the exact command, its output and a small file that reproduces it, with one filled example. |
| DEMO-VIDEO | 8 | Plan, record and review a short video that shows one lab-check command failing and then passing. |
| BUILD-SERVER | 10 | Run the format, lint and test commands on a build server for every change, and block a change when one fails. |
| SPLIT-PROMPT | 12 | Write a prompt that splits a ticket into tasks, try it on three tickets, and record which outputs a person had to correct and why. |
| NOTES-SUMMARY-CHECK | 10 | Summarize a week of team notes with an assistant and check each sentence of the summary against the notes. |
| OLD-TASK-REPORT | 7 | Report tasks that have stayed unfinished for more than a week. |
