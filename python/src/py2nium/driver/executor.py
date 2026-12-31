import json
from collections.abc import Mapping
from typing import Literal, NoReturn

from py2nium.command.handler import CommandHandler
from py2nium.command.routes import PING
from py2nium.command.types import CommandInfo, optional, require
from py2nium.common.errors import (
    InvalidInputError,
    MismatchApiVersionError,
    PathNotFoundError,
    ProtocolError,
    Py2niumError,
    ServerError,
)
from py2nium.common.version import get_support_version_range, is_support

MAX_REQUEST_BODY_BYTES = 16 * 1024 * 1024


class CommandExecutor:
    def __init__(self, handler: CommandHandler):
        self._handler = handler
        self._api_version: str | None = None

    @property
    def api_version(self) -> str | None:
        return self._api_version

    def close(self) -> None:
        self._handler.close()

    def execute_command(
        self,
        path: str,
        method: Literal["GET", "POST"],
        data: object = None,
        *,
        timeout_s: float | None = None,
    ) -> object:
        if method == "POST" and data is not None:
            encoded = json.dumps(data, ensure_ascii=False).encode("utf-8")
            if len(encoded) > MAX_REQUEST_BODY_BYTES:
                raise ValueError("JSON request body exceeds 16 MiB")

        command = CommandInfo(method, path, data, timeout_s)
        response = self._handler.handle(command)

        server_api_version = _header(response.headers, "x-api-version")
        if server_api_version is not None:
            self._api_version = server_api_version

        if path == PING.template and method == PING.method:
            if response.status == 200 and response.body == b"pong":
                return True
            raise ProtocolError(
                f"expected HTTP 200 with pong, got HTTP {response.status}"
            )

        if not is_support(server_api_version):
            min_ver, max_ver = get_support_version_range()
            raise MismatchApiVersionError(server_api_version, min_ver, max_ver)

        try:
            body = json.loads(response.body)
        except (UnicodeDecodeError, json.JSONDecodeError) as exc:
            raise ProtocolError("Invalid JSON data") from exc

        if not isinstance(body, dict):
            raise ProtocolError("Invalid JSON data")

        success = require(body, "success", bool)
        if success:
            if not 200 <= response.status < 300:
                raise ProtocolError(
                    f"success envelope with unexpected HTTP {response.status}"
                )
            return body.get("data")

        error = require(body, "error", dict)
        error_type = require(error, "errorType", str)
        error_message = optional(error, "errorMessage", str) or ""
        metadata = optional(error, "metadata", dict)

        _raise_server_error(response.status, error_type, error_message, metadata)


def _header(headers: Mapping[str, str], name: str) -> str | None:
    for key, value in headers.items():
        if key.lower() == name:
            stripped = value.strip()
            return stripped or None
    return None


def _raise_server_error(
    status: int,
    error_type: str,
    error_message: str,
    metadata: dict[str, object] | None,
) -> NoReturn:
    simple_name = error_type.rsplit(".", 1)[-1]
    if simple_name == "InvalidInputException" or status == 400:
        raise InvalidInputError(error_message)
    if simple_name == "UnknowPathException" or status == 404:
        raise PathNotFoundError(error_message)
    if status == 500:
        raise ServerError(error_type, error_message, metadata)
    raise Py2niumError(f"Unexpected status code {status}: {error_message}")
