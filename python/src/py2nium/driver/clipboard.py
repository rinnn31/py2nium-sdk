from dataclasses import dataclass, field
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
    """Clipboard item containing a server-reported type and its text or URI."""

    data_type: str
    data: str = field(repr=False)


class ClipboardManager:
    """Read, replace, or clear the Android clipboard."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor

    def get(self) -> ClipboardContent | None:
        """Read the current Android clipboard item.

        Returns:
            Text or URI clipboard content, or None if empty or unsupported.

        Raises:
            Py2niumError: The request failed or returned invalid clipboard data.
        """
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
        """Replace the Android clipboard contents with plain text.

        Args:
            text: Non-empty text to copy to the clipboard.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            ValueError: The text is empty.
            Py2niumError: The clipboard request failed.
        """
        return self._set(ClipboardDataType.PLAIN_TEXT, text)

    def set_uri(self, uri: str) -> bool:
        """Replace the Android clipboard contents with a URI item.

        Args:
            uri: Non-empty URI string to copy to the clipboard.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            ValueError: The URI is empty.
            Py2niumError: The clipboard request failed.
        """
        return self._set(ClipboardDataType.URI, uri)

    def clear(self) -> None:
        """Clear the Android clipboard. Requires Android 9 (API 28) or later.

        Returns:
            None.

        Raises:
            Py2niumError: The request failed or clearing is unsupported on the device.
        """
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
