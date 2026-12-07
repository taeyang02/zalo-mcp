# Target architecture

Status: proposed, not implemented except the local offline MCP and policy foundation.

AI client -> MCP gateway (rmcp, Axum, OAuth resource server) -> constrained IPC -> core daemon (different OS identity) -> authorized Zalo provider.
Core owns SQLCipher per-account storage and encrypted vault. Gateway cannot read these volumes.
Admin plane provides OIDC/MFA, policy management and independent human approval. Daemon validates ACL and single-use approval itself. No generic shell, HTTP fetch or database export tools.
Deploy rootless Podman with separate identities, default-deny egress, AppArmor/seccomp, private daemon, Traefik TLS and Authentik. Use isolated VM for untrusted protocol tests.
Preferred official provider: Zalo OA OpenAPI. Personal provider remains blocked pending legitimate protocol access and terms review. OA is not equivalent to a personal inbox.

Technology choices: Rust 2024, Tokio, rmcp, Axum, Tower, Serde, reqwest/rustls, tokio-tungstenite where needed, rusqlite/SQLCipher, FTS5, secrecy/zeroize, audited AEAD and OS secret providers. Version selection and lockfile review required before implementation. Vue 3/TypeScript admin is optional after backend security gates.

## Threat model
Malicious messages can inject instructions into AI. Restrict tools and conversation access at both trust boundaries. An authorized read still discloses data to the client; require explicit user consent and retention rules. Compromised daemon can access live session; encryption at rest does not protect it. Supply chain compromise: pin and audit dependencies, build from reviewed source, record SBOM. No account ban guarantee for unofficial API.

## Independent implementation constraint

The architecture is a proposal based on generic software-engineering patterns and owner requirements, not an upstream port. No restricted implementation material may enter code or prompts. The Personal adapter is an unimplemented boundary, not a commitment to reverse-engineer or reproduce a private protocol. Official authorized interfaces are preferred. See [independent development policy](INDEPENDENT_DEVELOPMENT.md).
