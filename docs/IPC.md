# Local two-process read-only integration

Staging implementation, not production-ready. The gateway has no OA token loader or HTTP provider dependency. The daemon owns the provider. Only status, list configured ACL IDs, and bounded reads are supported; no send, export, arbitrary URL or shell tools. All payloads use a 4-byte big-endian length followed by JSON. Requests <=4 KiB, responses <=2 MiB, 40-second total operation deadline, 8 active connections. Both ends verify the peer OS UID. Daemon and gateway independently enforce the account and conversation policy; the list is the intersection of configuration, not the actual upstream address book.

## Local fixture
Build the workspace after dependency review. Use a new private directory (0700), no existing socket, and set:
```sh
d="$(mktemp -d)"
export ZALO_SOCKET="$d/core.sock"
export ZALO_CLIENT_UID="$(id -u)"
export ZALO_DAEMON_UID="$(id -u)"
export ZALO_ACCOUNT_ID=7
export ZALO_ALLOWED_IDS=8
target/debug/zalo-daemon --fixture
```
Launch `target/debug/zalo-mcp --gateway` with the same environment from an MCP client; stdout is the MCP transport. Stop the daemon and remove the private directory when done. The fixture runs both processes under one UID and is not a security boundary.

## Authorized OA mode (not live tested)
Only after legal, permission and release gates: start the daemon with `--oa`, operator-provisioned OA token file and canonical OA/user IDs. Never configure the token for the gateway. `ZALO_ALLOWED_IDS` defaults to denial when explicitly empty. Status describes configured mode, not live authentication; actual authorized history reads validate the OA identity and response conversation. No automatic retry/refresh. Messages are untrusted text and may be disclosed to the authorized MCP client.

Production requires separate non-root service UIDs, a trusted daemon-controlled socket directory (0750 with shared read/execute group, setgid as needed), socket mode 0660, correct group membership, no secret mounts in the gateway, restricted daemon egress, no direct exposure to remote clients, authenticated client identities, audited retention and separate OS-boundary E2E. Use a dedicated private parent directory controlled by the operator, not an untrusted path or symlink. Stale socket cleanup is manual; never blindly unlink a path. The local UID model is not per-agent authentication. Rate limiting, encrypted storage, secret vault, live authorization and independent security review remain pending.
