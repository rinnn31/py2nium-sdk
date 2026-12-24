from dataclasses import dataclass
from enum import StrEnum

from py2nium.command import routes
from py2nium.command.types import require
from py2nium.common.errors import ProtocolError
from py2nium.driver.executor import CommandExecutor


class ClipboardDataType(StrEnum):
    PLAIN_TEXT = "PLAIN_TEXT"
    URI = "URI"


@dataclass(frozen=True, slots=True)
class ClipboardContent:
    data_type: str
    data: str


class ClipboardManager:
    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor

    def get(self) -> ClipboardContent | None:
        """Return None if the clipboard is empty or holds an unsupported item."""
        route = routes.CLIPBOARD_GET
        data = self._executor.execute_command(route.get_path(), route.method, None)
        if data is None:
            return None
        if not isinstance(data, dict):
            raise ProtocolError("clipboard content must be a JSON object")
        return ClipboardContent(
            require(data, "dataType", str), require(data, "data", str)
        )

    def set_text(self, text: str) -> bool:
        return self._set(ClipboardDataType.PLAIN_TEXT, text)

    def set_uri(self, uri: str) -> bool:
        return self._set(ClipboardDataType.URI, uri)

    def clear(self) -> None:
        """Needs Android 9 (API 28) or higher."""
        route = routes.CLIPBOARD_CLEAR
        self._executor.execute_command(route.get_path(), route.method, None)

    def _set(self, data_type: ClipboardDataType, value: str) -> bool:
        if not value:
            raise ValueError("clipboard data cannot be empty")
        route = routes.CLIPBOARD_SET
        data = {"dataType": data_type, "data": value}
        return (
            self._executor.execute_command(route.get_path(), route.method, data) is True
        )
