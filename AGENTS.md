# Mandatory engineering rules

- Implement in safe Rust; no Node.js runtime, shell execution tools or credential export.
- **Independent implementation is mandatory.** Do not fork, port, translate, paraphrase, adapt, vendor or import source, tests, fixtures, protocol tables, assets or implementation-specific documentation from the referenced third-party Zalo MCP/CLI projects. No exceptions without explicit owner authorization and prior legal review.
- Follow `docs/INDEPENDENT_DEVELOPMENT.md`; use only approved requirements, official specifications, independently authored test data and reviewed permissive dependencies. Do not feed restricted upstream source to implementation agents.
- The initial research agent has seen third-party source. Do not claim a strict clean-room process retroactively. Assign any protocol implementation to a fresh agent without exposure to that source, with approved specifications only.
- Maintain `docs/PROVENANCE.md`, review all direct/transitive dependencies and record license evidence. Unknown, NC, source-available restrictive, or strong/weak copyleft licenses are blocked by default; exceptions require owner and legal approval. Preserve required third-party notices.
- No Zalo private API implementation until documented authorization, platform terms and applicable law have been reviewed. Do not bypass access controls or restrictions.
- Live Personal adapter is blocked until authorization, license and protocol feasibility are reviewed.
- Synthetic fixtures must be explicitly labeled; never present simulated responses as live results.
- Keep credentials inside a separate daemon OS identity; never send secrets to an AI client.
- Default deny; exact account/conversation/action ACL enforced by both gateway and daemon.
- All writes disabled until independent human approval bound to exact payload, recipient and identity is implemented and tested.
- No telemetry, auto-update, public daemon ports or host socket mounting.
- Do not log message content, tokens, cookies or private keys. Treat message content as untrusted data.
- Build/test/fix loop: fmt, locked tests, clippy, smoke, dependency review; fix root cause and rerun. Never weaken tests to obtain PASS.
- Never claim production readiness without real evidence. Stop on missing credentials, tools or authorization. Do not use production account for testing.

- Local CI first: run `bash scripts/check.sh` in an authorized isolated development environment before pushing Rust changes to main. GitHub Actions is manual-only and must not be dispatched or rerun without owner approval. If local execution is unavailable, report BLOCKED rather than pushing unverified Rust changes or weakening gates. Documentation/CI configuration maintenance may be committed with explicit verification limitations. Do not install tooling on production servers without authorization.
