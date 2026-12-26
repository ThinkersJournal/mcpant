# README fresh-eyes reader trial

Method: a Sonnet subagent is given `README.md` only (reads nothing else, runs nothing, no web) and lists gaps it could
not get past. The lane then checks each reported gap against the README text and counts only the verified ones. Date of
all rounds: 2026-12-26.

| Round | README | Brief | Reported | Verified |
|---|---|---|---|---|
| 1 | blob before the rewrite (`9b416e0:README.md`) | original | 14 | 9 |
| 2 | working tree after the rewrite, before commit | original | 12 | 9 |
| 3 | working tree after the second fix pass | **changed**: told to skip API-signature gaps, so not comparable | 10 | 5 |
| 4 | `191c412a8a285db56081d5e997eb385813d2dddb` (`0bade74:README.md`) | original (as rounds 1-2) | 11 | 9 |

Round 4's 9: no per-snippet feature line; HTTP snippet not standalone; no httpant version; `bind` not marked as
HTTPAnt's; channel snippet needs a `Peer` that `BackendServer` does not expose; channel value type not given; channel
with `BackendServer` not shown; no `limits` plus `http` code; no `truncate` to `ToolReply` example. Two more were partial
(namespace import and duplicate behaviour; the five spec revisions not named).

Reading: the count is flat (9, 9, 9) but the gaps are not the same ones. Each round's fixes were verified against the
source, and the reader then reports new snippet-level detail. So it is **not converged to 0**, and equal counts here do
not show the README stopped improving. What did change: the README snippets now compile and run
(`tests/readme_snippets.rs`, except the channel one), and the structural gaps (stale install note, HTTP contradiction,
dangling file references) are gone. After round 4 the lane fixed: per-feature dependency note, httpant version, `bind`
ownership, channel value type, the five revisions named. Those fixes have **not** been re-read by a reader.

Not fixable in the README alone: channel push needs an rmcp `Peer` that `BackendServer` does not expose.

## Mutation notes (whole-crate run at 9b416e0, `--all-features`, then rerun after tests)

- Run 1: 115 = 71 caught + 10 missed + 32 unviable + 2 timeout.
- Rerun of the affected mutants after the new tests: 54 = 35 caught + 2 missed + 15 unviable + 2 timeout.
- 2 missed, `truncate.rs:65:45` (`- to +`, `- to /`): equivalent by reasoning (the first binary-search midpoint is the same),
  **reasoned, not proven**.
- 2 timeouts, `truncate.rs:66`: **detected by hang** (the loop never ends), one baseline sample, baseline test time 46 s
  against a 231 s limit (5x). Not "caught by a test".
