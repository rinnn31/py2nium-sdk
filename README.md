# Py2nium SDKs

[![PyPI](https://img.shields.io/pypi/v/py2nium-sdk?include_prereleases&label=PyPI)](https://pypi.org/project/py2nium-sdk/)
[![crates.io](https://img.shields.io/crates/v/py2nium-sdk?include_prereleases&label=crates.io)](https://crates.io/crates/py2nium-sdk)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](./LICENSE)

Official client libraries for the Py2nium Android automation server (HTTP/1.1 JSON API).

## Available SDKs

| Language | Directory | Package | Requirements |
| --- | --- | --- | --- |
| Python | [`python/`](./python) | [`py2nium-sdk`](https://pypi.org/project/py2nium-sdk/) | Python >= 3.12 |
| Rust | [`rust/`](./rust) | [`py2nium-sdk`](https://crates.io/crates/py2nium-sdk) | Rust >= 1.85 (edition 2024) |

## Installation

### Python

```bash
# Latest stable
pip install py2nium-sdk

# Pre-release (beta)
pip install --pre py2nium-sdk
# or with uv
uv add --prerelease=allow py2nium-sdk
```

Import as `py2nium`:

```python
from py2nium import Py2niumDriver
```

### Rust

```bash
cargo add py2nium-sdk@0.1.0-beta.2
```

Or add to `Cargo.toml`:

```toml
[dependencies]
py2nium-sdk = "0.1.0-beta.2"
```

## Documentation

Guides, SDK usage, and protocol reference live on GitBook:

- [Py2nium Documentation](https://py2nium.gitbook.io/py2nium-api-docs)
