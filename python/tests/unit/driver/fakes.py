import json

from py2nium.command.handler import CommandHandler
from py2nium.command.types import CommandInfo, Response
from py2nium.common.version import SDK_API_VERSION

DEVICE_INFO = {
    "sdk": 34,
    "os": "14",
    "screenSize": "1080x2400",
    "manufacturer": "Google",
    "model": "Pixel 8",
    "product": "shiba",
    "brand": "google",
}


class FakeHandler(CommandHandler):
    def __init__(self) -> None:
        self.commands: list[CommandInfo] = []
        self.data: object = None
        self.closed = False

    def handle(self, command: CommandInfo) -> Response:
        self.commands.append(command)
        body = json.dumps({"success": True, "data": self.data}).encode()
        return Response(
            200, {"x-api-version": f"{SDK_API_VERSION[0]}.{SDK_API_VERSION[1]}"}, body
        )

    def close(self) -> None:
        self.closed = True

    @property
    def last(self) -> tuple[str, str, object]:
        command = self.commands[-1]
        return command.method, command.path, command.data
