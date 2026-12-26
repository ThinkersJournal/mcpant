# README claims census

What each claim in `README.md` rests on. Read by hand on 2026-12-25 against `main` at `b89eeef`. "Tested" means a named test fails if the claim stops being true. "By hand" means someone checked it and nothing would catch a change. "Untested" means neither.

## Tested

| Claim | Test |
|---|---|
| `backend`: plain functions served over rmcp; failures are `isError` results with a stable `code` | `backend_lists_calls_and_reports_failures_as_error_results` |
| `ToolReply` sends prose, `structuredContent` or an error result | `prose_and_structured_content_reach_the_client` |
| `truncate`: budgeted output with an honest `truncated` flag | `budget_keeps_a_prefix_and_reports_the_cut`, `fit_never_cuts_inside_a_character_and_counts_escapes` |
| `channel`: declares `claude/channel`, pushes escaped, untrusted-labelled events | `notify_pushes_an_escaped_untrusted_event`, `a_body_cannot_close_the_channel_tag_or_hide_controls` |
| `limits`: the timeout cancels the call; there is a concurrency cap | `a_hung_call_is_cancelled_not_just_noticed`, `a_call_past_the_cap_is_refused_busy_and_the_slot_frees_afterwards` |
| `namespace`: `<server>__<tool>` names | `qualify_and_split_round_trip`, `a_collision_after_sanitising_is_refused_and_resolve_returns_the_original` |
| `http`: `mount_http` serves a backend over Streamable HTTP, loopback `Host` only (added with the feature) | the four tests in `tests/http_mount.rs` |
| rmcp's `StreamableHttpService` mounts on HTTPAnt | `rmcp_streamable_http_serves_from_a_running_httpant_server`, `a_channel_event_reaches_an_http_client_and_we_record_which_stream` |
| A keyed rate limit can sit in front of the mount | `a_client_over_budget_gets_429_and_another_client_is_unaffected` |
| rmcp sends MRTR `inputRequests` when asked (with the capability declared) | `rmcp_311_resources_prompts_and_cache_hints_report` |
| rmcp is correct on the tools path in all five spec revisions | `rmcp_311_differential_report` and `rmcp_311_resources_prompts_and_cache_hints_report` fail on any `DIFF` line (`a_report_holding_a_diff_line_fails` holds that rule). |

## By hand

| Claim | What was checked |
|---|---|
| The README hello-world is `examples/hello.rs` | Identical on 2026-12-25 apart from the file's doc comment. CI builds the example, not the README block. |
| MSRV 1.89 | CI runs `cargo +1.89 check` (a check, not a test run). |
| No feature is on by default; `limits` implies `backend` | `[features]` in `Cargo.toml`. |
| rmcp sends `inputRequests` to a client that did not declare the capability | The report test prints the reply; it does not assert it. |

## Untested

| Claim | Note |
|---|---|
| "5 commands plus one paste, 49 s to a running server" | A dated measurement (2026-11-26), with a path dependency. |
| Tool output on stdio carries only the protocol (stdout) | No test captures a real process's stdout; wire tests use in-memory pipes. |
| `truncate` is lifted from sageant, credited | Provenance, recorded in `docs/DESIGN.md` section 7. |
| A real Claude Code client on the channel, and minutes-long SSE streams | Listed by the README as unexercised. |

## Stale in the README at `b89eeef`

- "rmcp 3.12 at this writing": the dependency bump moves it to 3.17.
- "0.1.0 is on crates.io": crates.io shows 0.2.0.
