# Roadmap

Order set by the PM on CireSnave's proposal (2026-10-28); ruling 2026-11-20 (CireSnave, board 473, option B): a host layer
over a pinned rmcp, own protocol core deferred. State at 2026-11-26:

1. **Done:** design note with a build-or-adopt comparison (`docs/DESIGN.md`).
2. **Done as the host layer; deferred as the own core.** Built: six opt-in features (`backend`, `truncate`, `channel`, `http`,
   `limits`, `namespace`), a stdio hello-world, a conformance suite that runs rmcp against each spec revision's schema,
   spikes mounting rmcp on HTTPAnt. Not built: own per-spec-version protocol core (DESIGN 4b), client half. `serve_http` is built as `BackendServer::mount_http` (`docs/SERVE-HTTP.md`).
3. **Done: first publish and first consumers** (read from the crates.io index, 2026-12-25).
   - **3a. rust-analyzer-mcp-server: done.** Its 0.3.0 depends on `mcpant ^0.1.0` (`backend`).
   - **3b. json-mcp-server: done.** Its 0.5.0 depends on `mcpant ^0.2.0` (`backend`); merged as its #24.
   - Open: the MoCoPr end-of-life README pointer (no yank), which waited for the first consumer to ship.
4. **Done (0.0.8):** the `RUSTSEC-2026-0543` ignore is gone from `deny.toml`; `chrono` is no longer in the lockfile.
