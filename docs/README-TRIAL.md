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
| 5 | `2dbdda6555029187c88154b1d090b5dabfbdc5f8` (`a0a164b:README.md`) | original (as rounds 1, 2, 4) | 13 | 7 |
| 6 | `9f83cd96007dc169e1b4b61f29f48c0d62822e09` (`362d87d:README.md`) | original (as rounds 1, 2, 4, 5) | 11 | 4 (+2 partial) |
| 7 | `bb88ea4ad2ce1aa8767830da3db84f85ee6f1072` (`65eb3b2:README.md`) | original (as rounds 1, 2, 4, 5, 6) | 12 | 3 (+1 partial) |
| 8 | `b59b88d88f3fd8a0b7e96b9930f5d2d608f07c37` (`73c8496:README.md`) | original (as rounds 1, 2, 4, 5, 6, 7) | 12 | 2 |

Round 4's 9: no per-snippet feature line; HTTP snippet not standalone; no httpant version; `bind` not marked as
HTTPAnt's; channel snippet needs a `Peer` that `BackendServer` does not expose; channel value type not given; channel
with `BackendServer` not shown; no `limits` plus `http` code; no `truncate` to `ToolReply` example. Two more were partial
(namespace import and duplicate behaviour; the five spec revisions not named).

Round 5's 7 (blob `2dbdda65`): `ToolBackend` bounds and state not stated; `tool()` argument types not given; when
`serve_stdio` returns not stated; no `truncate` to `ToolReply` example (carried over from round 4); namespace use not shown
end to end, and the snippet's handling of `RegisterError` (it does not implement `std::error::Error`; the snippet now
maps it with `.expect(...)`); channel snippet still needs a `Peer` (carried over); the HTTP snippet is a full
`main` while the page called all snippets fragments. Six reported gaps did not hold: `ToolDefinition` "unused import" (it
is used), `Limits` `non_exhaustive` (it is not), budget quoting (the README already says quotes are included), and three
API-reference details (edition, `into()` types, the list of error codes).

Round 6 (blob `9f83cd96`, the README after the round-5 fixes): 4 verified: the `limits` snippet never shows the
backend being served; `channel` still needs a `Peer` (carried over from rounds 4 and 5); `capability()`'s use in rmcp
server info is not shown; `RegisterError`'s second variant (`Unusable`) was not named. Two partial (the truncate reply is
not returned from a `call`; HTTP session and authentication detail), five API-reference detail. Verified counts on the
comparable brief: 9, 9, 9, 7, 4. Two were fixed after round 6 (a serve line in the `limits` snippet; `Unusable` named) and not re-read; the channel gap
stays, since `BackendServer` exposes no `Peer`.

Round 7 (blob `bb88ea4a`, the README with the round-6 fixes re-read): 3 verified: the `channel` feature already depends on
rmcp and the README did not say which rmcp line or feature the handler needs; `channel` still needs a `Peer`
(`BackendServer` does not expose one), and the rule that `meta` keys must be identifiers was not stated; the README did
not say that mcpant does not re-export HTTPAnt, which is why `httpant` is a separate dependency. One partial: advice to
match on `RegisterError` came without its import. Eight reported gaps did not hold or are API-reference detail (`Limits`
is not `non_exhaustive`; `tool()` and `into()` types; `Send` on the call future; `limits` ordering). All four were fixed
after round 7 (rmcp line and feature named, `meta` key rule, no-re-export note, `RegisterError` import) and are not yet
re-read; the `Peer` limitation is stated in the README, not removable by wording.

Round 8 (blob `b59b88d8`, the README with the round-7 fixes re-read): 2 verified. (1) `channel` push cannot be completed from the README
alone because `BackendServer` exposes no `Peer` (the reader raised it three ways: undefined `peer`, capability wiring,
whether `channel` combines with `BackendServer`); the README states this and points to a repository test, and no wording
removes it, only an API addition. (2) The README called the `http` program complete while its `Greeter` is defined in the
hello-world; reworded after round 8, not re-read. Ten reported gaps did not hold or are API-reference detail. One of them
(`ToolReply::text` given a `&str`) is contradicted by a compiling snippet in `tests/readme_snippets.rs`.

**Stopped at 8 rounds, not converged; last edit not re-read by a reader.** Verified counts on the comparable brief are 9,
9, 9, 7, 4, 3, 2. The remaining verified gap is the `channel` `Peer` limitation, the same one in rounds 4 to 8: the README
states it, and only an API addition (`BackendServer` exposing a `Peer`) would remove it; no consumer has asked for one.
The last edit (after round 8: the sentence that the `http` snippet is a whole program once the hello-world `Greeter` is in
scope) was read against the code on 2026-12-26 instead of by another round: the snippet has its own `#[tokio::main] async fn
main` and uses `Greeter`, and the same calls compile and run in `http_snippet` (`tests/readme_snippets.rs`). That is a read
of one sentence, not a reader trial.

**Gap kinds across rounds (what the reader asked about):** (1) worked examples of each headline integration (truncate into
a reply, namespace end to end, channel push), asked in every round and fixed for truncate and namespace only after being
asked twice; (2) trait contracts and lifecycle (`Send + Sync`, when `serve_stdio` returns, what `bind` returns); (3)
snippet completeness and consistency (imports, `Greeter`, error handling in the snippet, fragment versus program);
(4) references to files outside the crates.io package; (5) API-reference detail (argument types, error-code lists) that
docs.rs covers. Kinds 1 to 3 are README's job and keep yielding gaps; kinds 4 and 5 are partly by design.

**Verdict: not converged, trending down.** Verified gaps on the comparable brief: 9, 9, 9, 7, 4, 3, 2; the remaining ones are
mostly the channel limitation and API-reference detail. Round 5 was the first stop; round 6 was run on the post-fix README. The fixes made after round 5 (the truncate
example, the `serve_stdio` lifecycle sentence, the `Send + Sync` note, the `RegisterError` fix, the fragment note) are
**not** re-read by a reader; the truncate, namespace and http snippets compile in `tests/readme_snippets.rs`.

Reading: the count is roughly flat (9, 9, 9, then 7) but the gaps are not the same ones. Each round's fixes were verified against the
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

## Mutation record for code changed since the whole-crate run

`git diff 9b416e0 HEAD -- src` is three added `#[test]` functions (`channel.rs`, `truncate.rs`) and no production line.
`cargo mutants --list --all-features` at HEAD (`362d87d`, 2026-12-26): 115 mutants, the same count as at `9b416e0`
(control: N > 0 and equal). The totals in the section above therefore stand for production code.

## Round 6 (2026-12-27, README at `bc75ef5`, one Sonnet reader, README only, nothing run)

The reader returned 53 items; by its own counts, missing-step 7, undefined-term 8, contradiction 5 to 6, unclear-claim about 27, snippet-gap 6 (items span two kinds, so the counts are approximate). I checked the contradictions against the README and the source:

- Confirmed and fixed: the features table had no `client` or `protocol` row; "independent ... `channel` does not need `backend`" did not say that the channel snippet uses `with_peer_hook` (needs `backend`) and did not list `client` as implying `backend`; the "Not built" list still said the client half was not started and the own core was deferred, while both have a first slice.
- Not checked or not acted on: the other unclear-claim, undefined-term and snippet-gap items (for example `Limits` fields, `RegisterError` import, `list_tools` return type, "oracle", "keyed"). Label: stopped at round 1 of this reader, not converged; about 27 unclear-claim items unverified.
