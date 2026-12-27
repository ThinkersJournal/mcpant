# README claims census

What each claim in `README.md` rests on. Read by hand on 2026-12-25 against `main` at `b89eeef`; updated 2026-12-26 on branch `work/mcpant-next10` at `e342cab` (README rewritten, tests added), not yet on `main`. "Tested" means a named test fails if the claim stops being true. "By hand" means someone checked it and nothing would catch a change. "Untested" means neither.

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
| The README's `truncate`, `limits`, `namespace` and `http` code snippets compile and run | `truncate_snippet`, `limits_snippet`, `namespace_snippet`, `http_snippet` in `tests/readme_snippets.rs` (`channel_snippet` covers the `channel` snippet; the `client` snippet is a `cargo add` line, no code; the hello-world is `examples/hello.rs`, built by CI) |
| `serve_stdio` answers `initialize` on a real process's stdout and ends when stdin closes | `serve_stdio_answers_initialize_on_stdout_and_ends_when_stdin_closes` (the test re-runs its own binary; it reads the first protocol line and does not prove stdout holds nothing else) |
| A JSON-RPC error reply clears a pending request, so closing stdin does not wait the full 60 s | `a_request_answered_with_a_jsonrpc_error_is_not_waited_for` |
| `BackendServer::with_peer_hook` hands over the connection's `Peer` once, after `notifications/initialized` and not before; the `Peer` reports `is_transport_closed` false then true, and its `send_notification` reaches the client | `the_peer_arrives_once_after_the_client_says_initialized_and_not_before`, `the_peer_reports_open_then_closed_when_the_client_goes_away`, `the_handed_over_peer_can_push_a_notification_the_client_reads` (`tests/peer_hook.rs`) |
| `with_experimental_capability(key, map)` puts the key (with its map, `{}` for `claude/channel`) next to `tools` in the `initialize` result; with none declared there is no `experimental` entry | `a_declared_experimental_capability_is_in_the_initialize_result`, `the_value_and_several_keys_pass_through`, `without_one_there_is_no_experimental_key` (`tests/experimental_capability.rs`) |
| `with_instructions` reaches the client; `with_protocol_cap(v)` answers a newer request with `v` and grants an older one as asked | `instructions_reach_the_client`, `a_cap_answers_a_newer_request_with_the_cap`, `a_cap_still_grants_an_older_version_at_or_below_it`, `without_a_cap_the_newer_version_the_client_asks_for_is_granted` (`tests/server_info.rs`) |
| `client::Client` lists a server's tools and returns a call's text and structured content; an error result without a code is a `ToolReply` with `is_error`; a coded failure is `CallError::Failed(ToolFailure)` | `lists_the_servers_tools`, `a_call_returns_the_text_and_structured_content`, `an_error_result_without_a_code_is_a_reply_marked_as_error`, `a_coded_failure_comes_back_as_the_tool_failure` (`tests/client_wire.rs`) |
| `protocol::Revision` names the five revisions and round-trips their dates; `negotiate` answers a supported date with itself and any other with the latest | `the_five_revisions_round_trip_through_their_dates`, `all_is_oldest_first_and_latest_is_the_last`, `a_supported_version_is_answered_with_itself`, `an_unsupported_version_is_answered_with_the_latest` (`tests/protocol_core.rs`) |
| `Message::parse` sorts a JSON-RPC 2.0 value into request, notification, result or error, and refuses other values | `a_request_has_a_method_and_an_id_of_either_kind`, `a_notification_has_a_method_and_no_id`, `a_result_has_an_id_and_a_result`, `an_error_carries_code_and_message_and_may_have_a_null_id`, `values_that_are_not_messages_are_refused` (`tests/protocol_core.rs`) |
| rmcp lists the same five revisions | `rmcp_knows_the_same_revisions` (`tests/protocol_core.rs`) |
| Over `mount_http` the hook runs once per session, after that session's `notifications/initialized` | `the_hook_runs_once_per_session_after_that_sessions_initialized` (`tests/peer_hook_http.rs`) |
| `Limited` offers the inner backend's tools unchanged | `limits_pass_the_inner_definitions_through_unchanged` |
| rmcp is correct on the tools path in all five spec revisions | `rmcp_311_differential_report` and `rmcp_311_resources_prompts_and_cache_hints_report` fail on any `DIFF` line (`a_report_holding_a_diff_line_fails` holds that rule). |

## By hand

| Claim | What was checked |
|---|---|
| The README hello-world is `examples/hello.rs` | Identical on 2026-12-25 apart from the file's doc comment. CI builds the example, not the README block. |
| `channel`, `client` and `protocol` pull in only what the README says (`channel` = serde_json + rmcp; `protocol` = serde_json only; `client` = `backend` + rmcp client) | `[features]` in `Cargo.toml`, read 2026-12-27 at `bc75ef5`. Nothing would fail if a dependency were added. |
| `channel::capability()` is `("claude/channel", {})` | Read in `src/channel.rs:25`; `channel_snippet` and the wire tests pass it to rmcp but do not assert its value. |
| MSRV 1.89 | CI runs `cargo +1.89 check` (a check, not a test run). |
| No feature is on by default; `limits` implies `backend` | `[features]` in `Cargo.toml`. |
| rmcp sends `inputRequests` to a client that did not declare the capability | The report test prints the reply; it does not assert it. |

## Untested

| Claim | Note |
|---|---|
| The README's feature-by-feature prose (budget bytes, `busy`/`timeout` codes, sanitising rule, loopback `Host`) | Checked against the source on 2026-12-26 while writing it; only the behaviours named in the Tested table would fail a test. |
| Tool output on stdio carries only the protocol (stdout) | `serve_stdio_process.rs` runs a real process but only checks the first line; nothing asserts that no other byte reaches stdout. |
| `truncate` is lifted from sageant, credited | Provenance, recorded in `docs/DESIGN.md` section 7. |
| `meta` keys must be identifiers and Claude Code turns them into tag attributes | The first half is an obligation on the caller: `channel::params` does not check keys (`src/channel.rs:55-62`). The second half is a claim about Claude Code that no test here reaches. |
| A real Claude Code client on the channel, and minutes-long SSE streams | Listed by the README as unexercised. |

## Stale in the README at `b89eeef`

Both fixed on the branch (the README no longer carries either line): "rmcp 3.12 at this writing" is now 3.17; "0.1.0 is on crates.io" is now "Published releases are on crates.io" with a CHANGELOG link. The "5 commands plus one paste, 49 s" measurement was removed.

## Mutation testing, whole crate at `9b416e0`, `--all-features`

115 mutants: 71 caught, 10 missed, 32 unviable, 2 timeouts. After the new tests, the affected 54: 35 caught, 2 missed (`truncate.rs:65:45`, equivalent by reasoning, not proven), 15 unviable, 2 timeouts (`truncate.rs:66`, detected by hang; one baseline sample, 46 s against a 231 s limit). The README reader trial, five rounds, is in `docs/README-TRIAL.md` and is not converged.
