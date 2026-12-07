# Pilot dependency review — BLOCKED for release

Evidence from successful [CI run 47788834760](https://github.com/taeyang02/zalo-mcp/actions/runs/47788834760), commit 7304bcb5a4eb58d6410356775cee656c909ed690, artifact 16045707324 (dependency-review-inputs). Artifact archive SHA-256: ee6ce958b7db2995411ef066cd412cd685b5a4368f332a22545a7f5d6e70ee64. Extracted Cargo.lock SHA-256: 60c6d4ea10d6ecc18eac0d7377644d74830bc6c16a861b7ab22916d8c50a4b6d. The actual archive was downloaded, its digest matched GitHub, and 230 external name/version entries in Cargo.lock matched the inventory; 7 first-party workspace packages. This is a verified evidence snapshot, not an approved lockfile.

## Priorities for manual review

| Component | Metadata expression | Review |
|---|---|---|
| sqlcipher-src 420.0.0+sqlcipher-4.20.0-sqlite-3.54.1-libtomcrypt-1.18.2 | MIT AND BSD-3-Clause AND blessing AND WTFPL | Native bundled sources and all conjunctive obligations, exact source provenance, notice files; no blanket approval |
| aws-lc-sys 0.47.0 | ISC AND (Apache-2.0 OR ISC) AND Apache-2.0 AND MIT AND BSD-3-Clause AND (Apache-2.0 OR ISC OR MIT) AND (Apache-2.0 OR ISC OR MIT-0) | Native crypto and bundled licenses, exact compiled components and notices |
| 20 Unicode-bearing packages (18 Unicode-3.0, 2 mixed expressions) | Unicode-3.0 | Permissive license, outside current candidate list; scoped review and notices |
| webpki-root-certs 1.0.12 | CDLA-Permissive-2.0 | CA data license, outside current candidate list; review data attribution and redistribution |
| r-efi 7.2.0 | MIT OR Apache-2.0 OR LGPL-2.1-or-later | Alternative license choice, not automatic LGPL obligation; select MIT/Apache where applicable and record evidence |
| OpenSSL / native build chain | not fully represented by Cargo metadata | Inspect actual linkage, package provenance and target licenses/advisories |

References: https://www.unicode.org/policies/licensing_policy.html ; https://cdla.dev/permissive-2.0/ ; https://github.com/rustls/webpki-roots ; https://github.com/sqlcipher/sqlcipher/blob/master/SQLITE_LICENSE.md ; https://github.com/rusqlite/rusqlite/blob/master/libsqlite3-sys/Cargo.toml . General primary references do not prove exact packaged source licenses.

Run python3 scripts/review_dependencies.py <downloaded-artifact.zip> (Python 3.11+). Exit 1 means review required, exit 2 invalid evidence. It checks the exact archive/lock hashes and compares full external package identities with inventory, then screens expressions conservatively. It never returns a release PASS. Candidate metadata is not approval; license files and native code must be verified. The archive expires; preserve the exact evidence securely and commit the approved lockfile only after review, never silently re-resolve dependencies. No new dependencies or Rust changes in this documentation/review batch.

Release remains BLOCKED: actual package source/notice audit, approved policy exceptions, advisory scan, native linkage inspection, committed reviewed Cargo.lock, independent security review and isolated live pilot are incomplete. No legal guarantee is claimed. Do not deploy production or use real Zalo data.
