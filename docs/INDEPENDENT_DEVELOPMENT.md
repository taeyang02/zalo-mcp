# Independent development and licensing policy

Status: mandatory project engineering policy; not a legal clearance or certification.

## Scope
Build a new Rust MCP application from independently authored requirements and approved public standards. The owner intends to retain the option of commercial exploitation. Do not import or translate code from ardennguyen/zalo-mcp, ardennguyen/zalo-agent-cli, or other unapproved Zalo clients. Do not reuse their tests, proprietary protocol implementation details, assets, data, or expressive documentation. Do not ask a coding agent to reconstruct them from memory.

## Process
1. Requirements: describe user-facing behavior, security properties and public interfaces in original language.
2. Review source eligibility: official API documentation, MCP specifications, Rust documentation, approved public standards, and reviewed dependencies. Record URL, version or revision, license and purpose. Publicly visible does not mean unrestricted.
3. Implementation: use a separate, fresh agent with no access to restricted upstream code or research excerpts; provide only approved requirements. Never copy or mechanically translate an existing implementation. Build original fixtures with synthetic data.
4. Review: independently inspect new code, Git history, generated artifacts, dependency graph, and provenance ledger. Flag uncertain origin or substantial similarities for human legal review.
5. Release gate: generate and commit Cargo.lock; inventory direct, transitive, build, dev, native, frontend and container dependencies; inspect applicable licenses, exceptions and notices; retain required attribution; create SBOM; resolve unknowns before release. Pin reviewed versions; repeat checks on updates.

The prior research agent already inspected upstream code and docs. This history must not be concealed. Existing scaffold was authored independently of intentional upstream copying but has not received independent provenance clearance. Strict clean-room claims require a documented process and evidence; none is made for the existing scaffold.

## Dependency policy
Candidate licenses for case-by-case approval: MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Zlib, 0BSD. Review exact package, version, license text, any dual-license election, native linkage, patent terms, attribution and distribution duties. Other licenses (including MPL, LGPL, GPL, AGPL, SSPL, BUSL, CC-NC and unknown/custom terms) are blocked by default for this project unless the owner explicitly approves after legal review. This is a conservative project policy, not a claim that these licenses universally forbid commercial use.

Use cargo-deny and an SBOM as automated checks, backed by manual review. Automated SPDX detection is not sufficient. No blanket approval of dependencies based on a README. Do not add a project LICENSE or grant redistribution rights without the owner's decision. No upstream-derived implementation is authorized merely because an earlier release had a permissive license.

## Zalo platform boundary
Official Zalo OA OpenAPI is an available candidate for an authorized integration subject to applicable API terms. It is not equivalent to personal inbox access. Do not implement a private Personal adapter until a lawful authorized access path and applicable platform terms have been reviewed. Do not bypass authentication, technical restrictions, or abuse controls. A fully original implementation does not waive platform contracts, patents, trademarks, privacy or data protection requirements. Use independent branding and avoid implying official affiliation.

## References for policy review
- WIPO: https://www.wipo.int/en/web/copyright/protection
- CC BY-NC-SA 4.0 legal text: https://creativecommons.org/licenses/by-nc-sa/4.0/legalcode.en
- Official Zalo developer portal: https://developers.zalo.me/
- Official MCP specification: https://modelcontextprotocol.io/specification/
