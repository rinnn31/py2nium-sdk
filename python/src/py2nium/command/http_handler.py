import requests

from py2nium.command.handler import CommandHandler
from py2nium.command.types import CommandInfo, Response
from py2nium.common.errors import TransportError

# Preserve the default for commands that do not specify a timeout.
DEFAULT_HANDLE_TIMEOUT: float | None = None


class HttpHandler(CommandHandler):
    def __init__(self, base_url: str):
        self._base_url = base_url
        self._session = requests.Session()

    def handle(self, command: CommandInfo, *, timeout: float | None = None) -> Response:
        if timeout is None:
            timeout = command.timeout_s
        is_get = command.method == "GET"
        try:
            response = self._session.request(
                method=command.method,
                url=self._base_url + command.path,
                params=command.data
                if is_get and isinstance(command.data, dict)
                else None,
                json=None if is_get else command.data,
                timeout=DEFAULT_HANDLE_TIMEOUT if timeout is None else timeout,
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
        self._session.close()
