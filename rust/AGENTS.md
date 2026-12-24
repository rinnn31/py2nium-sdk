# Rust SDK rules

Read [the monorepo rules](../AGENTS.md) and [the protocol](../PROTOCOL.md) first. Target Python SDK feature parity initially, but treat the protocol as the wire source of truth. Report protocol ambiguities instead of guessing.

## Wire contract

- Omit unset `Option` fields from JSON; never serialize `None` as `null` for request optionals.
- App install accepts a local `Option<Duration>` request timeout. Do not serialize it into the install body.
- `ping` sends `GET /ping` and returns `Result<bool, Error>`: a successful response with plain-text `pong` is `Ok(true)`, another successful body is `Ok(false)`, and failures return `Err`.
- Use `POST` for body-bearing `click` and `double_click`. Do not expose or send a duration for `double_click`.
- Map the exact simple server error name `UnknowPathException` to `Error::UnknownPath`; do not correct the wire spelling.
- Validate only documented constraints. Never retry commands automatically.

## Architecture and public API

- Keep the SDK synchronous; use `ureq` in the default HTTP handler only. No HTTP crate types may leak into the public API or handler interface.
- Separate the public API, command executor, and command handler. Public methods own typed inputs and validation. Keep endpoint declarations and shared request types in `command/routes.rs`. Private endpoint adapters next to each driver or service select routes and decoders and build requests. The executor handles serialization, envelope parsing, error mapping, and effective timeout selection.
- The pluggable handler accepts an SDK-owned command and returns an SDK-owned raw response (status, headers, body), including HTTP errors. Only transport failures are handler errors. Honor the command timeout.
- Keep items private by default. Use `pub(crate)` for shared internals and deliberately re-export the supported API from `lib.rs`.
- Use required arguments for required inputs, `Option` for simple optionals, and parameter structs for larger request shapes. Use builders sparingly, where they improve ergonomics.
- Expose one typed SDK error with distinct variants for transport, input, and server failures. Preserve server error details as required by the monorepo rules.

## Dependencies, docs, and checks

- Keep runtime dependencies minimal: `serde`, `serde_json`, and `ureq`; add `thiserror` only if it meaningfully simplifies error handling.
- Write rustdoc for public, user-facing APIs. Skip comments that restate obvious code and routine rustdoc for internals. Document that paths such as `apkPath`, `savePath`, and `imagePath` refer to the Android device, not the SDK host.
- Do not log secrets or sensitive payloads, including Wi-Fi passwords, clipboard contents, typed text, shell commands or output, and Base64 images.
- From the Rust SDK directory, run `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`, and `cargo test`. Keep real-device tests opt-in.
