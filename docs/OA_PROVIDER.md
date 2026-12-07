# Authorized OA read-only adapter

This is a first-party Rust implementation of a published HTTP contract, not a port of another Zalo client. It is not a Personal inbox adapter.

## References (reviewed 2026-12-07)

- OA identity: https://docs.zaloplatforms.com/docs/OA/quan-ly/quan-ly-thong-tin-oa/lay-thong-tin-zalo-official-account
- Conversation: https://docs.zaloplatforms.com/docs/OA/tin-nhan/quan-ly-tin-nhan/lay-thong-tin-tin-nhan-trong-mot-hoi-thoai

The adapter uses GET /v2.0/oa/getoa and GET /v2.0/oa/conversation on openapi.zalo.me, with access_token header. The documented conversation page is limited to 10. The documentation differs between the example (oaid) and field table (oa_id); both accepted only if consistent and equal to operator-configured ID.

## Local operator-only usage

After dependency review and successful build, obtain a scoped access token through the official OA authorization process. Use only an OA and conversations you have permission to access.

Create a token file with owner-only permissions (0600) using a secure local secret provisioning process; never put its contents into CLI arguments, Git, or chat. Configure:
- ZALO_OA_TOKEN_FILE: absolute path to token file.
- ZALO_OA_ID: canonical decimal ID of the authorized OA.
- ZALO_OA_ALLOWED_USER_IDS: comma-separated canonical IDs, no wildcard; required for history.

Run the built executable as a dedicated operator identity:
- `zalo-oa account`: verify the pinned OA identity.
- `zalo-oa history USER_ID 0 10`: read a single page.

History output contains private message text on stdout by design. Do not send it to CI logs or an AI client. This executable is not exposed to MCP or remote clients. It has no write endpoints. There is no token refresh, persistent storage, or automatic login. Sensitive headers are marked, temporary token input is zeroized; the HTTP header copy is not guaranteed to be zeroized. Do not treat this as a production vault.

## Security and limits

Fixed HTTPS origin, no proxies, no redirects, bounded time/body/page, canonical IDs, OA identity check and response conversation validation, minimal response projection. API error messages are not echoed. The CLI rejects disallowed history before loading credentials. The app requires Unix file permissions; operator must supply a trusted path in a private directory.

Network isolation, live E2E, independent review, dependency licenses, and OA terms/permissions are still release gates. No real token or Zalo account was used.
