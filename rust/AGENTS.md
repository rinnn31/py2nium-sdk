# AGENTS.md (Rust SDK)

Read `../AGENTS.md` first. This file adds Rust-specific rules only.

## Checks

Run from `rust/`. All must pass before finishing:

```text
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

Keep real-device tests opt-in.

## Conventions

- Keep the SDK synchronous; `ureq` stays inside the default HTTP handler only. Keep runtime dependencies minimal (`serde`, `serde_json`, `ureq`, `thiserror`).
- Keep items private by default (`pub(crate)` for shared internals) and deliberately re-export the supported API from `src/lib.rs`.
- Preserve exact wire quirks: `UnknowPathException` maps to `Error::UnknownPath`; use `POST` for body-bearing `click`/`double_click` (no duration on `double_click`); `ping` returns `Ok(true)` only for exact `pong` body; `app/install`'s local `Option<Duration>` timeout is never serialized into JSON.
- Write rustdoc for public APIs (noting Android device paths); skip comments that restate obvious code.
