# AGENTS.md

Py2nium SDK monorepo: client libraries for the Py2nium server, an Appium-style Android automation server with an HTTP/1.1 JSON API. Each top-level SDK folder targets one language.

This file holds the rules shared by every SDK. A folder-level `AGENTS.md` may add language-specific rules (toolchain, commands, style) but must not change the behavior defined here.

## Source of truth

* `PROTOCOL.md` (repository root) defines the wire contract: routes, fields, types, defaults, ranges and errors. Read the relevant section before writing or changing an endpoint. Do not work from memory or from Appium/WebDriver conventions: Py2nium is **not** W3C WebDriver compatible.
* If an SDK disagrees with `PROTOCOL.md`, the SDK is wrong. If the protocol itself looks wrong or ambiguous, stop and report it. Do not guess, and do not edit `PROTOCOL.md` unless asked.
* Never invent endpoints, fields, enum values or server behavior.

## Scope of changes

* Change only the SDK folder(s) the task names.
* A protocol change affects every SDK. Update all of them, or list which ones are still pending.
* SDKs must not import code from one another. Shared material is limited to specifications and test fixtures.

## Public API parity

All SDKs expose the same concepts, with names adapted to each language's casing (`find_element` / `findElement` / `FindElement`).

| Concept     | Responsibility                                                                             |
| ----------- | ------------------------------------------------------------------------------------------ |
| Client      | Command handler or connection settings; ping; entry point to the groups below              |
| `app`       | info, packages, install                                                                    |
| `capture`   | take, match, match\_list                                                                   |
| `device`    | info, shell, source, keys, rotation, network, global action, toast, events                 |
| `clipboard` | get, set, clear                                                                            |
| `gestures`  | click, double\_click, swipe, perform                                                       |
| Element     | Wraps`elementId`; scoped find, children, parent, refresh, delete, attributes, interactions |
| Locator     | `xpath(...)`and`selector(...)`builders producing`ByModel`                                  |

Rules:

* Default base URL is `http://127.0.0.1:8080/py2nium`. Host, port and request timeout are configurable.
* `find_element` returns one Element and raises the SDK's element-not-found error when `data` is `[]`. `find_elements` returns a possibly empty list.
* `get_parent` wraps the returned UUID string in an Element, or returns null/none.
* Use enums or constants for closed sets: locator, match type, strategy, direction, network type, clipboard data type, gesture action, image format.
* Android constants (key codes, global actions, event types, node actions) are plain integers on the wire. Named constants are welcome; raw integers must still be accepted.
* Follow the language's idioms for sync/async, errors, optional values and resource cleanup.

## Architecture: pluggable command handler

The wire contract is HTTP-shaped, but the SDK must not assume it talks to the server directly. Requests may pass through a proxy, relay, device farm, tunnel or test double.

```
Public API -> Command executor -> Command handler (interface) -> ... -> server
```

| Layer            | Owns                                                        | Must not know about                             |
| ---------------- | ----------------------------------------------------------- | ----------------------------------------------- |
| Public API       | Typed methods, models, validation                           | URLs, HTTP libraries, envelopes                 |
| Command executor | Routes, JSON serialization, envelope parsing, error mapping | How bytes travel                                |
| Command handler  | Delivering one command and returning the raw response       | Endpoint meaning, envelopes, server error types |

The handler interface has a single operation, plus the language's usual disposal mechanism:

```
execute(command) -> response
```

* `command`: method, path relative to `/py2nium` (with parameters filled in and encoded), query, body bytes, timeout.
* `response`: status code, headers, body bytes.
* Both types are SDK-owned. No HTTP library type may appear in them or in the public API.

Rules:

* Every SDK **must** ship a default HTTP handler and use it unless the caller supplies another. Normal use never requires creating or knowing about a handler.
* The client accepts any handler implementation. Passing only host and port (or nothing) builds the default HTTP handler.
* The default HTTP handler owns the base URL, connection pooling and HTTP library configuration.
* A handler returns every response it receives, including `4xx` and `5xx`. It raises only transport errors (connection failure, timeout, cancellation).
* Custom handlers must be able to wrap another handler, for logging, authentication toward an intermediary, or tracing.
* A handler honors `command.timeout` and the language's cancellation mechanism.
* The client disposes handlers it created. The caller keeps ownership of handlers it passed in.
* Intermediaries are opaque to the SDK. Add no logic for a specific proxy or relay to the core.

## Transport rules

The command executor implements the response, error and timeout rules once. Endpoint methods must not parse envelopes themselves.

**Requests**

* JSON bodies are UTF-8 with `Content-Type: application/json`, at most 16 MiB.
* Omit unset optional fields so that server defaults apply. Do not send `null`.
* Use `POST` for `click` and `double_click` when sending a body.
* Percent-encode path and query values.
* Wire names are exact and case-sensitive. Most are camelCase (`elementId`, `isAppendMode`), query values are lowercase (`get_all`).

**Responses**

* `GET /ping` returns the plain text `pong`, not an envelope.
* Every other route returns `{"success", "data"?, "error"?}`.
* A missing `data` field is a valid result (void or null), not a parse error.
* Ignore unknown response fields.
* `X-Api-Version` carries the server build version. Expose it; do not reject a version without a documented compatibility rule.

**Errors**

* Map errors by the **simple class name** at the end of `error.errorType`, not by HTTP status alone. `ElementNotFoundException`  return `500`.
* Keep HTTP status, `errorType`, `errorMessage` and `metadata` on the raised error.
* Provide one base SDK error, with distinct types for at least: invalid input, element not found, feature not supported, transport/connection failure, and unknown server error (the fallback).

**Timeouts and retries**

* Units differ. Name parameters or use duration types so they cannot be confused:

| Value                  | Unit                       |
| ---------------------- | -------------------------- |
| Locator`timeout`       | seconds (`0..60000`)       |
| `event/wait` `timeout` | milliseconds (`0..600000`) |
| `duration`,`deltaTime` | milliseconds               |
| `speed`                | pixels per second          |

* The HTTP read timeout must exceed any server-side wait in the request (locator timeout, event wait, gesture duration) plus a margin. Allow longer for `app/install`.
* Do not retry automatically. Clicks, text input, gestures, shell commands and installs are not safe to repeat, and some `GET` routes change state (`delete`, `click`, `global_action`).

## Behavior to keep in mind

* Element IDs live in a server-side LRU cache of 1024 entries and can be evicted. Surface element-not-found; do not silently search again.
* `find_elements` can fill that cache quickly. Do not prefetch elements or attributes the caller did not ask for.
* Paths such as `apkPath`, `savePath` and `imagePath` refer to the **Android device**, not the machine running the SDK. Say so in the docstrings.
* `capture/take` returns Base64, or no data when `savePath` is set. Expose these as clearly separate methods or return types.

## Security

* The API has no authentication and no TLS, and it can run shell commands. Never suggest exposing the port to an untrusted network. Prefer loopback access, for example through `adb forward`.
* Never log Wi-Fi passwords, clipboard content, typed text, shell commands or their output, or Base64 image data by default.
* Do not build shell command strings from unescaped user input inside SDK helpers.

## Validation

Validate on the client only what the protocol states clearly and what is cheap to check: required or conditional fields (`imagePath`/`encodedImage`, `count`/`deltaTime`, `targetElement`/`destX`+`destY`) and documented ranges. Leave everything else to the server.

## Testing

* Unit tests run without a device. Test the public API and executor with a fake command handler, and the default HTTP handler against a mock HTTP server.
* For each endpoint, assert the method, path, query and exact JSON body, then the parsed result.
* Cover success with data, success without data, each mapped error, a non-JSON response and a connection failure.
* Use the same example payloads in every SDK, taken from `PROTOCOL.md`.
* Tests that need a real device are opt-in and excluded from the default run.

## Definition of done

* [ ] Matches `PROTOCOL.md` (names, types, defaults, units).
* [ ] Public API follows the parity rules above.
* [ ] Tests added or updated, and passing.
* [ ] Formatter, linter and type checker of that SDK pass.
* [ ] Public API documented; README or changelog updated if behavior changed.
* [ ] No new runtime dependency without a stated reason.

## Language & Token Efficiency

- Prompts may be in any language (including mixed-language). Interpret intent internally in concise English.
- Always respond, think, and write code comments/commit messages in concise technical English to minimize token usage (only switch language if explicitly requested for user-facing output).
- Omit greetings, filler, apologies, prompt restatements, and verbose explanations.
- Never reprint unchanged code; output only diffs, targeted edits, or direct answers.

## graphify

Each language SDK (e.g., `./python`, `./dotnet`) maintains its own isolated knowledge graph at `<sdk-dir>/graphify-out/` with god nodes, community structure, and cross-file relationships.

When the user types `/graphify`, use the installed graphify skill or instructions before doing anything else.

Rules:

- **Always run from inside `<sdk-dir>`:** Never run `graphify` commands from the monorepo root. Always `cd <sdk-dir>` first so commands target `<sdk-dir>/graphify-out/` only.
- **Query before reading:** When `<sdk-dir>/graphify-out/graph.json` exists, run `graphify query "<question>"` (inside `<sdk-dir>`) before your first grep, search, or source-file read. Include this rule and the exact `<sdk-dir>` in every subagent prompt that explores code. Read raw files only for lines already located by the graph or an earlier read.
- **Targeted commands:** Inside `<sdk-dir>`, use `graphify path "<A>" "<B>"` for relationships, `graphify explain "<concept>"` for focused concepts, and `graphify section "<heading>"` for Markdown sections (avoid opening the full `.md`).
- **Broad navigation:** If `<sdk-dir>/graphify-out/wiki/index.md` exists, use it before raw browsing. Read `<sdk-dir>/graphify-out/GRAPH_REPORT.md` only for broad architecture review or when query/path/explain lack context.
- **Dirty files are normal:** Do not skip graphify because of dirty `graphify-out/` files unless the task is specifically about stale/incorrect graph output or the user opts out.
- **Keep graph updated:** After modifying code in an SDK, run `graphify update .` **inside that `<sdk-dir>`** (AST-only, no API cost).
- **Large diffs are expected:** A committed `graphify-out/graph.json` is rewritten whole on every build. Do not flag large PR diffs to it as churn or suggest skipping rebuilds/hooks.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/):

```text
<type>(<scope>): <description>

[optional body]

[optional footer(s)]
```

* **Type:**`feat`, `fix`, `refactor`, `test`, `docs`, `perf`, `build`, `ci`, `chore`.
* **Scope:** top-level SDK folder (`python`, `rust`, `dotnet`, ...), `protocol` for `PROTOCOL.md`, or omit for repo-wide changes.
* **Description:** imperative mood, lowercase, no trailing period, <= 72 characters (e.g., `feat(rust): add command executor and error mapping`).
* **Body:** leave a blank line after the description. Omit for trivial changes; **include a concise body** whenever the description alone cannot cover the scope, key details, or rationale (e.g., multi-file changes, non-obvious tradeoffs, or pending SDKs after a protocol update). Prefer short bullet points wrapped at \~72 characters.
* **Breaking changes:** append `!` after type/scope (e.g., `feat(python)!: ...`) and explain the migration in a `BREAKING CHANGE:` footer.
* **Atomicity:** keep one logical change per commit; do not mix unrelated SDKs or refactors unless syncing a protocol change.

