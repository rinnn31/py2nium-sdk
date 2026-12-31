from math import isfinite

import requests

from py2nium.command.handler import CommandHandler
from py2nium.command.types import CommandInfo, Response
from py2nium.common.errors import TransportError

# Preserve the default for commands that do not specify a timeout.
DEFAULT_HANDLE_TIMEOUT: float | None = None


class HttpHandler(CommandHandler):
    """Default transport using a reusable HTTP session."""

    def __init__(
        self, base_url: str, *, timeout: float | None = DEFAULT_HANDLE_TIMEOUT
    ) -> None:
        if timeout is not None and (not isfinite(timeout) or timeout <= 0):
            raise ValueError("timeout must be finite and positive")
        self._base_url = base_url.rstrip("/")
        self._timeout = timeout
        self._session = requests.Session()

    def handle(self, command: CommandInfo, *, timeout: float | None = None) -> Response:
        """Send one command over HTTP.

        Args:
            command: SDK request to deliver.
            timeout: Transport timeout override in seconds, or None to use the command's
                timeout or the handler default.

        Returns:
            HTTP status, lowercase header names, and body bytes, including for errors.

        Raises:
            TransportError: The HTTP request failed or timed out.
        """
        if timeout is None:
            timeout = command.timeout_s
        if timeout is None:
            timeout = self._timeout
        is_get = command.method == "GET"
        try:
            response = self._session.request(
                method=command.method,
                url=self._base_url + command.path,
                params=command.data
                if is_get and isinstance(command.data, dict)
                else None,
                json=None if is_get else command.data,
                timeout=timeout,
            )
        except requests.Timeout as exc:
            raise TransportError(f"{command.method} {command.path} timed out") from exc
        except requests.RequestException as exc:
            raise TransportError(
                f"{command.method} {command.path} failed: {exc}"
            ) from exc

        return Response(
            status=response.status_code,
            headers={name.lower(): value for name, value in response.headers.items()},
            body=response.content,
        )

    def close(self) -> None:
        """Close the HTTP session and release its connections.

        Returns:
            None.
        """
        self._session.close()
