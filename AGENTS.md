# AGENTS.md

Py2nium SDK monorepo: HTTP/1.1 JSON client libraries for the Py2nium Android automation server. Each top-level SDK folder targets one language; folder-level `AGENTS.md` files add language-specific rules without overriding this file.

## Scope

- Modify only the SDK folder(s) named in the task. Never import code across SDKs.
- Protocol changes affect every SDK: update all of them, or list which ones remain pending.

## Guardrails

- Py2nium is **not** W3C WebDriver compatible. Never invent endpoints, fields, enum values, or server behavior; stop and report ambiguities instead of guessing.
- Keep HTTP library types out of the public API and command handler interface. Handlers return every raw response (`2xx`/`4xx`/`5xx`) and raise only transport failures; clients dispose only handlers they created.
- Wire rules: UTF-8 JSON bodies <= 16 MiB, omit unset optional fields (never send `null`), percent-encode path/query values, ignore unknown response fields, treat missing `data` as valid (`None`/void), and keep wire spellings exact.
- Enforce strict SemVer 2.0.0 caret (`^`) compatibility on `X-Api-Version` for every route except `/ping`; always record the reported header value.
- Map server errors by simple class name in `error.errorType` (`InvalidInputException`/400, `UnknowPathException`/404, HTTP 500 -> `ServerError`) and preserve server error details.
- Never retry commands automatically. Ensure HTTP read timeouts exceed server-side wait budgets (locator `timeout`: seconds; `event/wait` `timeout`, `duration`, `deltaTime`: milliseconds; `speed`: px/s).
- Paths like `apkPath`, `savePath`, and `imagePath` refer to the **Android device**, not the SDK host; state this in public docstrings.
- Security: prefer loopback/`adb forward` (no auth/TLS on server); never log Wi-Fi passwords, clipboard contents, typed text, shell commands/output, or Base64 images; never build shell strings from unescaped user input.
- Validate only clear, cheap client-side constraints (required/conditional fields, documented ranges); leave the rest to the server.
- No new runtime dependencies without a stated reason. Unit tests must run offline with fakes/mock HTTP; real-device tests stay opt-in.

## graphify

Each SDK maintains an isolated knowledge graph at `<sdk-dir>/graphify-out/`.

- Always `cd <sdk-dir>` before running `graphify` (never from monorepo root).
- When `<sdk-dir>/graphify-out/graph.json` exists, run `graphify query "<question>"` (or `path`/`explain`/`section`) before grepping or reading source files; include this rule in subagent prompts.
- After modifying code in an SDK, run `graphify update .` inside `<sdk-dir>`.

## Commits

Use Conventional Commits: `<type>(<scope>): <description>` (`feat|fix|refactor|test|docs|perf|build|ci|chore`; scope = SDK folder or omitted for repo-wide; imperative, lowercase, <= 72 chars, no trailing period).

- Add a concise bulleted body (wrapped <= 72 chars) for non-trivial changes.
- For breaking changes, append `!` and include a `BREAKING CHANGE:` footer.
- Keep one logical change per commit; do not mix unrelated SDKs unless syncing a protocol change.

## Language & Token Efficiency

- Think and write code, comments, and commit messages in concise technical English.
- Respond in the same language as the user's message.
- Omit greetings, filler, apologies, prompt restatements, and unchanged code reprints.
