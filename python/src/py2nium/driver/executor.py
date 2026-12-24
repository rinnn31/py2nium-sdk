import json
from typing import Literal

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


class CommandExecutor:
    def __init__(self, handler: CommandHandler):
        self._handler = handler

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
        command = CommandInfo(method, path, data, timeout_s)
        response = self._handler.handle(command)

        if path == PING.template and method == PING.method:
            if response.status == 200 and response.body == b"pong":
                return True
            raise ProtocolError(
                f"expected HTTP 200 with pong, got HTTP {response.status}"
            )

        server_api_version = response.headers.get("x-api-version")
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
            return body.get("data")
        else:
            error = require(body, "error", dict)
            error_type = require(error, "errorType", str)
            error_message = require(error, "errorMessage", str)
            metadata = optional(error, "metadata", dict)

            if response.status == 400:
                raise InvalidInputError(error_message)
            elif response.status == 404:
                raise PathNotFoundError(error_message)
            elif response.status == 500:
                raise ServerError(error_type, error_message, metadata)
            else:
                raise Py2niumError("Invalid status code")
