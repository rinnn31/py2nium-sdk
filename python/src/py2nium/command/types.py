from collections.abc import Mapping
from dataclasses import dataclass
from typing import Literal

from py2nium.common.errors import ProtocolError


def require[T](data: Mapping[str, object], key: str, kind: type[T]) -> T:
    value = data.get(key)
    if not isinstance(value, kind) or (kind is int and isinstance(value, bool)):
        raise ProtocolError(f"field {key!r}: expected {kind.__name__}")
    return value


def optional[T](data: Mapping[str, object], key: str, kind: type[T]) -> T | None:
    if data.get(key) is None:
        return None

    return require(data, key, kind)


@dataclass(frozen=True, slots=True)
class Response:
    """Raw transport response with its status code, headers, and body bytes."""

    status: int
    headers: Mapping[str, str]
    body: bytes


@dataclass(frozen=True, slots=True)
class CommandInfo:
    """Transport request to a path relative to the API base URL.

    Attributes:
        method: HTTP method to use.
        path: Request path starting with a slash, without the API base URL.
        data: GET query fields or a POST JSON payload; None omits the payload.
        timeout_s: Transport timeout in seconds, or None to use the handler default.
    """

    method: Literal["POST", "GET"]
    path: str
    data: object = None
    timeout_s: float | None = None
