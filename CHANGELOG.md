# Changelog

## [0.2.6] - 2026-12-28 (allocated by pm-assist; additive, not breaking)

- New `client` feature: `Client::connect_io`, `list_tools`, `call`.
- `channel`: `BackendServer::with_peer_hook`, `with_experimental_capability` and `with_protocol_cap`.
- `easyants-card.toml` for the easyants registry.

## [0.2.5] - 2026-12-27 (allocated by pm-assist; tests, docs and README, not breaking)

- Tests, README and docs.

## [0.2.4] - 2026-12-26 (allocated by pm-assist; additive: http feature, not breaking)

- New `http` feature (implies `backend`, adds `httpant`): `BackendServer::mount_http` adds the MCP Streamable HTTP routes to an HTTPAnt `Server`. Additive, not breaking.

## [0.2.3] - 2026-12-25 (allocated by pm-assist; dependency updates, not breaking)

- Dependencies at their latest: the `rmcp` minimum rises from 3.12 to 3.17; dev-dependencies `httpant` and `httpant-core` 0.9 to 0.10 and `jsonschema` 0.64 to 0.67; lockfile refreshed. `rust-version` stays 1.89. No code change.

## [0.2.2] - 2026-12-17 (allocated by pm-assist; CI only; not breaking)

- CI: the `deny` job's cargo-deny action is repinned to the composite action's fixed defaults (`--all-features`, the Docker action's argument order).

## [0.2.1] - 2026-12-17 (allocated by pm-assist)

- CI: the `deny` job runs cargo-deny from the checksummed release binary of CodeRipper's composite action (no Docker Hub pull).

## [0.2.0] - 2026-12-15 (allocated by pm-assist; **BREAKING**)

- **Breaking:** `ToolBackend::call` returns `ToolReply` instead of `serde_json::Value`, so a tool can answer with prose, with `structuredContent` beside the text, or with a prose error result. `Ok(value.into())` sends what 0.1.0 sent.
- `BackendServer::serve_io` serves over any byte streams; `serve_stdio` uses it.
- Fixed: closing stdin before `initialize` is no longer an error, and calls still running when stdin closes are answered (rmcp alone drops them after 5 seconds); the wait is capped at 60 seconds.
- CI: CodeRipper portfolio pin to 45a0463 (0.48.27).

## [0.1.0] - 2026-12-08

- **Breaking:** `rust-version` rises from 1.88 to 1.89. The stated 1.88 was not true for `channel`, `backend` or `limits`: rmcp's `server` feature pulls `uuid`, whose current release needs 1.89. CI now checks all targets and features on 1.89.
- Tests and docs: `httpant` dev-dependencies 0.7 to 0.9; MRTR `inputRequests` round-trip (rmcp sends them without a declared capability); a client `read_timeout` under the 15 s keep-alive ends an idle stream.

## [0.0.9] - 2026-12-07

- `serde_json` minimum raised to 1.0.157 (RUSTSEC-2026-0649, RUSTSEC-2026-0650); the `jsonschema` dev-dependency moves to 0.64. No code change. Stamped by pm-assist; the PR carried no version.

## [0.0.8] - 2026-11-29

- `deny.toml`: the RUSTSEC-2026-0543 ignore (chrono unmaintained) is removed: since 0.0.7 `chrono` is no longer in the lockfile, so `cargo deny check advisories` passes without it (the lane's run: before the removal it passed with an advisory-not-detected warning, after it passes clean). No code change. Stamped by pm-assist; the PR carried no version.

## [0.0.7] - 2026-11-29

- Dependencies only, no code change: the `rmcp` dev-dependency takes `default-features = false`, so `chrono` (RUSTSEC-2026-0543, unmaintained) leaves the lockfile: `cargo tree -i chrono --all-features` no longer matches any package (control: `cargo tree -i serde` resolves), and fmt, clippy `-D warnings` and `cargo test --all-features` pass locally (the lane's run, not re-run by the gate). PM ruling d8 via pm-platform. `deny.toml` untouched. Stamped by pm-assist; the PR carried no version.

## [0.0.6] - 2026-11-27

- `backend`: `BackendServer::serve_stdio()`, `BackendServer::with_server_info(name, version)`, `tool()` helper and `ToolDefinition` re-export, so a hello-world needs no direct rmcp dependency (found by timing it from a clean project). `backend` now pulls tokio (`io-std`). Minor, additive.
- `examples/hello.rs`, the README hello-world, built by CI. README and ROADMAP now say what exists and what is deferred.
- rmcp 3.11 to 3.12 (lockfile; the `3.11` requirement already allowed it); `rust-version = "1.88"` stated; package description updated.
- CodeRipper portfolio pin to 467fd259 (0.48.1).

## [0.0.5] - 2026-11-24

- Docs and CI only: `docs/DESIGN.md` update; the CodeRipper portfolio pin moves to dc45e36 (0.47.15). Allocated by pm-assist.

## [0.0.4] - 2026-11-23

- Docs and tests only: the rate-limit pointer in `src/limits.rs` now names a keyed limiter with a worked example in `tests/http_rate_limit.rs`; HTTP stream edge tests; `docs/DESIGN.md`; `LICENSE-APACHE` replaced with the canonical Apache-2.0 text (11358 bytes, sha256 cfc7749b). Allocated by pm-assist 2026-11-23.

## [0.0.3] - 2026-11-22

- Host layer over a pinned rmcp 3.11, each layer an opt-in cargo feature, none on by default (DESIGN s4b): `truncate` (sageant's `within_budget`/`fit` lifted with credit, plus reported variants), `channel` (`claude/channel` capability, `escape`, `notify`), `backend` (transport-free `ToolBackend` served as an rmcp server; shape lifted from sageant-mcp), `limits` (per-call timeout that cancels, concurrency cap), `namespace` (`<server>__<tool>`).
- Spikes as tests: rmcp's `StreamableHttpService` mounts on HTTPAnt types; rmcp 3.11 pushes a custom-method notification.

## [0.0.2] - 2026-11-21

- Conformance schemas for 5 spec revisions + SPEC-LICENSE, 2 test files, DESIGN prior-art table; dev-dependencies only, shipped crate unchanged. Allocated by pm-assist.

## [0.0.1] - 2026-11-20

- Docs: `docs/DESIGN.md`, the MCPAnt design note (no code).

## [0.0.0] - 2026-10-28

- Name reserved with an empty placeholder crate.
