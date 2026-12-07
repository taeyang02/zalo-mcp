# Personal-first development

Primary product goal: read and search owner-authorized personal direct/group conversations, local-first, through MCP. OA remains a separate optional adapter; it is not personal inbox access.

## Live feasibility — BLOCKED
Official [Social API](https://docs.zaloplatforms.com/docs/Social) documents login/profile access; [Open APIs](https://docs.zaloplatforms.com/open-apis) covers OA/ZBS. No public authorized personal inbox history API was identified. [Terms 4.7](https://zalo.me/dieukhoan/) restrict unapproved third-party clients. Official [backup documentation](https://help.zalo.me/huong-dan/chuyen-muc/quan-ly-tai-khoan-zalo/sao-luu-va-khoi-phuc/chi-tiet-ve-cac-du-lieu-duoc-zalo-sao-luu/) is not evidence of a downloadable conversation export API. Obtain explicit platform authorization and independently implement only approved interfaces. No copied protocol or upstream code, QR replay, session extraction, private DB decryption, or stealth automation. Do not claim Social login grants message access.

## Implemented staging path: user-provided snapshot
Original project JSON schema, not a Zalo export format. The operator manually selects and prepares text they are entitled to process, with consent as applicable. IDs are local canonical positive decimal strings, not verified Zalo IDs. Version 1 contains account_id and conversations (id, title, direct/group kind, messages with id, sender, timestamp_ms, text). Exact account and conversation allowlist enforced at load and gateway/daemon. All conversations in the file must be approved. Read newest-first; search case-insensitive literal Unicode substring (not accent folding). No network, live login, refresh, automatic sync, attachment access, send or delete. Plaintext source file is owner-protected, not encrypted; parsed data in memory, no SQLCipher cache. Memory is not guaranteed erased on exit; protect OS access, swap and crash dumps. Only synthetic/redacted data until review. Treat MCP outputs as untrusted and potentially private; GPT may process them remotely.

Use the existing CI lockfile as a starting point; the first-party dependency edge for serde changes, so update the lockfile deliberately on an authorized local Rust runner and review the diff. No new external crate declared. Follow LOCAL_DEBUG.md and run scripts/check.sh. Create a new private directory outside Git, copy the synthetic example, chmod 0600, then:
```sh
python3 scripts/local_fixture.py --snapshot /absolute/private/snapshot.json --account 7 --allow 8,9
```
Register this exact command with a local STDIO client. Do not connect the snapshot daemon to a remote HTTP gateway, or import real data, until consent and independent security review. The local-only constraint is a deployment rule, not an enforced network boundary against a separately configured gateway.

The new branch is not validated by Rust compilation or smoke tests yet. No hosted CI dispatched. No production installation. No real personal login or live conversation access. A live provider is a separate gate, not a rename of this offline adapter.
