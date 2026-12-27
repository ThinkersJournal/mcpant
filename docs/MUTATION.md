# Mutants that are not killed

cargo-mutants 27.1.0, `--all-features`. A mutant listed here is missed by the tests; the reason is an argument, not a proof.

## `src/client.rs`: `replace Client::close with ()`

Rerun with `-F 'Client::close'` (list control: 1 mutant): 1 tested, 1 missed, 0 caught, with both tests below present.

Argument: `close(self)` takes the client by value, so the emptied function drops it at once, and dropping a rmcp 3.17
`RunningService` cancels the service through its drop guard (`rmcp-3.17.0/src/service.rs:1606-1616`, "The connection will be
closed asynchronously ... The DropGuard will handle cancellation"). `close` differs only in that it awaits the service's end
(`RunningService::cancel` calls `self.close().await`, `service.rs:1599-1603`), which a test cannot tell apart from the drop path when the
drop path finishes first. Equivalent, reasoned, not proven.

Tests that pin what `close` does (they do not separate it from dropping the client):

- `closing_the_client_ends_the_servers_session` (`tests/client_wire.rs`): the server's session ends after `close`.
- `close_has_shut_the_connection_when_it_returns` (`tests/client_wire.rs`): the server end reads end-of-file at once after `close` returns.
