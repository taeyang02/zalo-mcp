# Encrypted cache and vault (staging)

Use SQLCipher Community Edition through rusqlite with the bundled-sqlcipher feature and system OpenSSL. Requires Rust >=1.89 and OpenSSL development libraries. At runtime fail closed if cipher_version is not SQLCipher 4.x or the schema cannot be read with the supplied key. No plaintext fallback.

Store and Vault use separate files, account/purpose binding and 32-byte externally supplied random keys. Use distinct random keys and dedicated private directories controlled by the daemon/operator; never pass keys through CLI arguments, logs or Git. This batch implements library interfaces only, not key provisioning, rotation, a credential service or automatic ingestion. Do not put live data in this staging build. SQLCipher uses native code and its own memory; zeroization of Rust buffers does not imply all native copies are erased.

The message cache uses parameterized queries, FTS5 literal phrases and exact ACL on every put/search. Cache age is measured from first insertion; updates do not extend it while a record remains present. Expired records are excluded by search even before purge; a future daemon must run purge periodically. Reinsertion after deletion starts a new cache lifetime. Timestamps used for retention must be supplied by a trusted clock. Deletion is not a guarantee of forensic erasure from backups, disk snapshots or SSDs. No WAL mode is enabled in this batch. Tests check header and fixture marker absence, not a cryptographic audit.

Vault accepts a single scoped OA token, with set/get/clear restricted to a future operator-only daemon boundary. No MCP token export and no API for arbitrary secret names. Caller supplies distinct keys; no automatic key generation or storage. Real integration is blocked pending key lifecycle and license/security review.

License review: SQLCipher CE is BSD-style with notice requirements; rusqlite MIT, native OpenSSL and exact resolved dependency graph must be inspected. CI exports the lockfile and candidate inventory for review, not a PASS license certificate.
