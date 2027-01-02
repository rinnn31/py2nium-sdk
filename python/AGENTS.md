# AGENTS.md (Python SDK)

Read `../AGENTS.md` first. This file adds Python-specific rules only.

## Checks

Run from `python/`. All must pass before finishing:

```text
uv sync
uvx ruff format --check .
uvx ruff check .
uv run mypy
uv run pytest
```

Device tests are opt-in: `uv run pytest -m integration`.

## Conventions

- Prefer the standard library; ask before adding a runtime dependency; never edit `uv.lock` by hand.
- Keep the API synchronous unless async is requested. `CommandHandler` is a `typing.Protocol`; HTTP library imports stay inside the default HTTP handler.
- Use immutable dataclasses for commands, responses, and models; keyword-only optional args (`None` = omitted); properties for local values, methods for server calls.
- Full strict type hints (`mypy` strict, no `Any` in public signatures); every suppression comment states its reason.
- Top-level exports in `src/py2nium/__init__.py` define the public surface (renaming or moving them is breaking). Invalid arguments raise `ValueError`; SDK errors derive from `Py2niumError`.
- Write docstrings on public APIs. Use `logging` (never `print`) without configuring handlers in the library.
