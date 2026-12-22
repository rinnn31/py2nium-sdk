# AGENTS.md (Python SDK)

Read `../AGENTS.md` and `../PROTOCOL.md` first. This file adds Python rules only.

Keep it that way: no file trees, endpoint lists or version numbers. `pyproject.toml` and the code record those.

## Toolchain

* `uv` for environments, dependencies and builds; `ruff` for format and lint; `mypy` in strict mode; `pytest`.
* Supported Python versions come from `requires-python` in `pyproject.toml`.
* Prefer the standard library. Ask before adding a runtime dependency. Never edit `uv.lock` by hand.

## Commands

Run from this folder. All must pass before a task is finished.

```
uv sync
uv run ruff format .
uv run ruff check .
uv run mypy
uv run pytest
```

Device tests run only on request: `uv run pytest -m integration`.

## Where code goes

* Follow the layout already in `src/`. Source lives under `src/`, tests under `tests/`.
* One module, one responsibility. Split a module into a package when it covers several.
* Keep the layers from `../AGENTS.md` in separate modules, with imports pointing only toward the handler interface.
* HTTP library imports stay inside the default HTTP handler.
* Behavior shared by several classes gets its own module rather than being copied.
* The public surface is what the top-level package exports. Treat everything else as internal.
* Moving or renaming a public name is a breaking change.

## Style

* Synchronous API unless a task asks for async.
* The command handler is a `typing.Protocol`, so custom handlers need not inherit from anything.
* Command, response and data models are immutable dataclasses.
* Optional arguments are keyword-only; `None` means "not sent".
* Local values are properties. Anything that calls the server is a method.
* Full type hints; no `Any` in public signatures. Every suppression comment states its reason.
* All SDK errors derive from one base class. Invalid arguments raise `ValueError`.
* Docstrings on the public API. Use `logging`, never `print`, and configure no handlers in the library.
