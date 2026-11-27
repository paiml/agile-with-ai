# Agile With AI: labs

Hands-on material for the course Agile With AI.

| Lab | Folder | What you do |
|---|---|---|
| Module 5 | [`labs/agile-with-ai/lab-5-split-and-five-whys`](labs/agile-with-ai/lab-5-split-and-five-whys/README.md) | Split a backlog of ten tickets into 4-hour tasks, run a five whys on one failure, write a weekly demo note |

The tickets, the team and the failure are a practice scenario.

## Maintainers

`make gate` runs format, lint, tests, a 100 percent coverage floor, the lab proof
(the starter fails every test, the solution passes every test) and the `pv`
contract and ontology checks. It needs `cargo llvm-cov`, `pv` and `jq`.
Captured command output is in [`RUNS.md`](labs/agile-with-ai/lab-5-split-and-five-whys/RUNS.md).

## License

MIT
