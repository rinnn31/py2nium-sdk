from collections.abc import Sequence
from typing import Self

from py2nium.command import routes
from py2nium.command.handler import CommandHandler
from py2nium.command.http_handler import HttpHandler
from py2nium.common.android import DeviceInfo
from py2nium.common.errors import ProtocolError
from py2nium.driver.app import AppManager
from py2nium.driver.clipboard import ClipboardManager
from py2nium.driver.events import AccessibilityEvent
from py2nium.driver.executor import CommandExecutor
from py2nium.driver.gesture import GestureActionBuilder
from py2nium.driver.network import NetworkManager
from py2nium.driver.screen import ScreenVision
from py2nium.driver.search import SearchContext

DEFAULT_BASE_URL = "http://127.0.0.1:8080/py2nium"


class Py2niumDriver(SearchContext):
    """Connect to Py2nium and control an Android device synchronously.

    Attributes:
        app: Installed app queries and APK installation.
        clipboard: Clipboard access.
        network: Network settings and Wi-Fi connection.
        screen: Screenshots and image matching.
    """

    def __init__(
        self,
        base_url: str | None = None,
        *,
        handler: CommandHandler | None = None,
        timeout_s: float | None = None,
    ) -> None:
        """Initialize the driver and check the connection with a device-info request.

        Args:
            base_url: Server URL including the API prefix. Defaults to
                http://127.0.0.1:8080/py2nium when no handler is supplied.
            handler: Custom command handler. The caller remains responsible for it.
            timeout_s: Default transport timeout in seconds for the built-in HTTP
                handler, or None for no default timeout.

        Returns:
            None.

        Raises:
            ValueError: Conflicting arguments were supplied or timeout_s is invalid.
            Py2niumError: The initial device-info request or response check failed.
        """
        if base_url is not None and handler is not None:
            raise ValueError("pass either base_url or handler, not both")
        if timeout_s is not None and handler is not None:
            raise ValueError("pass either timeout_s or handler, not both")

        self._owns_handler = handler is None
        if handler is None:
            url = base_url or DEFAULT_BASE_URL
            handler = (
                HttpHandler(url)
                if timeout_s is None
                else HttpHandler(url, timeout=timeout_s)
            )
        self._executor = CommandExecutor(handler)

        self.app = AppManager(self._executor)
        self.clipboard = ClipboardManager(self._executor)
        self.network = NetworkManager(self._executor)
        self.screen = ScreenVision(self._executor)

        try:
            self.get_device_info()  # fail early: connection and API version
        except Exception:
            self.close()
            raise

    @property
    def api_version(self) -> str | None:
        """Latest ``X-Api-Version`` header reported by the server, if any."""
        return self._executor.api_version

    def gesture(self) -> GestureActionBuilder:
        """Create a new builder for queuing and executing raw touch steps.

        Returns:
            An empty gesture action builder bound to this driver.
        """
        return GestureActionBuilder(self._executor)

    def close(self) -> None:
        """Close the transport created by this driver, leaving custom handlers open.

        Returns:
            None.
        """
        if self._owns_handler:
            self._executor.close()

    def __enter__(self) -> Self:
        return self

    def __exit__(self, *args: object) -> None:
        self.close()

    def _search_target(self, first: bool) -> tuple[routes.Route, tuple[str, ...]]:
        return (routes.FIND_ELEMENT if first else routes.FIND_ELEMENTS), ()

    def _execute(
        self,
        route: routes.Route,
        data: object = None,
        *,
        timeout_s: float | None = None,
    ) -> object:
        return self._executor.execute_command(
            route.get_path(), route.method, data, timeout_s=timeout_s
        )

    def ping(self) -> bool:
        """Check server health with a five-second transport timeout.

        Returns:
            True when the server responds with HTTP 200 and the exact body ``pong``.

        Raises:
            TransportError: The request could not be delivered or timed out.
            ProtocolError: The HTTP status or body did not match the health response.
        """
        return self._execute(routes.PING, timeout_s=5.0) is True

    def get_device_info(self) -> DeviceInfo:
        """Read Android device and display information from the server.

        Returns:
            Device metadata, including the Android SDK level and screen size.

        Raises:
            Py2niumError: The request failed or returned invalid device information.
        """
        return DeviceInfo.from_json(self._execute(routes.DEVICE_INFO))

    def dump_view_hierarchy(self, *, include_invisible: bool = False) -> str:
        """Dump the current Android view hierarchy as XML.

        Args:
            include_invisible: Include nodes that are not visible.

        Returns:
            The XML hierarchy as a string.

        Raises:
            Py2niumError: The request failed or the response was not a string.
        """
        query = {"dumpInvisibleNode": "true" if include_invisible else "false"}
        return _as_str(self._execute(routes.DUMP_VIEW_HIERARCHY, query))

    def execute_shell(self, command: str) -> str:
        """Run a shell command on the Android device, not on the SDK host.

        Args:
            command: Non-empty shell command to execute on the device.

        Returns:
            The shell output reported by the server, not a numeric exit code.

        Raises:
            ValueError: The command is empty.
            Py2niumError: The request failed or the output was not a string.
        """
        if not command:
            raise ValueError("command cannot be empty")
        return _as_str(self._execute(routes.SHELL, {"cmd": command}))

    def send_key(self, key_code: int, *, meta_state: int = 0) -> bool:
        """Send an Android key press.

        Args:
            key_code: Android key code as an integer.
            meta_state: Android modifier bitmask; zero means no modifiers.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            Py2niumError: The key request failed.
        """
        data = {"keyCode": key_code, "metaState": meta_state}
        return self._execute(routes.SEND_KEY, data) is True

    def send_keys(self, key_codes: Sequence[int], *, meta_state: int = 0) -> bool:
        """Send multiple Android key presses in one request.

        Args:
            key_codes: Sequence of integer Android key codes.
            meta_state: Android modifier bitmask; zero means no modifiers.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            Py2niumError: The key request failed.
        """
        data = {"keyCodes": list(key_codes), "metaState": meta_state}
        return self._execute(routes.SEND_KEYS, data) is True

    def set_rotation(self, rotation: int, *, display_id: int = 0) -> None:
        """Set the rotation of an Android display, or freeze or unfreeze rotation.

        Args:
            rotation: Rotation in degrees (0, 90, 180, 270, or 360), or -1 to
                freeze rotation or -2 to unfreeze it.
            display_id: Android display ID.

        Returns:
            None.

        Raises:
            ValueError: The rotation is not one of the supported values.
            Py2niumError: The rotation request failed.
        """
        if rotation not in (0, 90, 180, 270, 360, -1, -2):
            raise ValueError(f"invalid rotation: {rotation}")
        self._execute(routes.ROTATION, {"rotation": rotation, "displayId": display_id})

    def show_toast(self, text: str, *, long: bool = True) -> None:
        """Show a toast notification on Android.

        Args:
            text: Non-empty message to display.
            long: Use Android's long toast duration rather than its short duration.

        Returns:
            None.

        Raises:
            ValueError: The message is empty.
            Py2niumError: The toast request failed.
        """
        if not text:
            raise ValueError("text cannot be empty")
        self._execute(routes.SHOW_TOAST, {"text": text, "duration": 1 if long else 0})

    def perform_global_action(self, action: int) -> bool:
        """Perform a global Android accessibility action.

        Args:
            action: Integer Android global action ID.

        Returns:
            Whether Android performed the action.

        Raises:
            Py2niumError: The request failed or did not return a boolean.
        """
        return _as_bool(self._execute(routes.GLOBAL_ACTION, {"action": action}))

    def query_events(
        self, *, count: int | None = None, delta_time_ms: int | None = None
    ) -> list[AccessibilityEvent]:
        """Read buffered Android accessibility events.

        Args:
            count: Maximum number of recent events to return. If both filters are
                supplied, the server uses this one.
            delta_time_ms: Look-back window in milliseconds.

        Returns:
            Matching events, newest first. The list can be empty.

        Raises:
            ValueError: Neither filter was supplied, or a filter is negative.
            Py2niumError: The request failed or returned invalid event data.
        """
        data: dict[str, int] = {}
        if count is not None:
            if count < 0:
                raise ValueError("count must be non-negative")
            data["count"] = count
        if delta_time_ms is not None:
            if delta_time_ms < 0:
                raise ValueError("delta_time_ms must be non-negative")
            data["deltaTime"] = delta_time_ms
        if not data:
            raise ValueError("either count or delta_time_ms is required")
        events = self._execute(routes.EVENT_QUERY, data)
        if not isinstance(events, list):
            raise ProtocolError("expected a list of accessibility events")
        return [AccessibilityEvent.from_json(event) for event in events]

    def wait_for_event(self, event_id: int, *, timeout_ms: int) -> bool:
        """Wait for an Android accessibility event of the requested type.

        Args:
            event_id: Integer Android accessibility event type.
            timeout_ms: Maximum server wait in milliseconds, from 0 to 600,000.

        Returns:
            True if the event arrived before the wait expired; otherwise False.

        Raises:
            ValueError: The timeout is outside the allowed range.
            Py2niumError: The request failed or did not return a boolean.
        """
        if not 0 <= timeout_ms <= 600_000:
            raise ValueError("timeout_ms must be between 0 and 600000")
        data = {"eventId": event_id, "timeout": timeout_ms}
        return _as_bool(
            self._execute(routes.EVENT_WAIT, data, timeout_s=timeout_ms / 1000 + 5)
        )

    def click(self, x: int, y: int, *, display_id: int | None = None) -> None:
        """Tap a point on an Android display.

        Args:
            x: Horizontal coordinate in pixels.
            y: Vertical coordinate in pixels.
            display_id: Android display ID, or None for the server default.

        Returns:
            None.

        Raises:
            Py2niumError: The tap request failed.
        """
        self._gesture(routes.GESTURE_CLICK, {"x": x, "y": y}, displayId=display_id)

    def long_click(
        self, x: int, y: int, *, duration_ms: int, display_id: int | None = None
    ) -> None:
        """Press and hold a point on an Android display.

        Args:
            x: Horizontal coordinate in pixels.
            y: Vertical coordinate in pixels.
            duration_ms: Non-negative hold duration in milliseconds.
            display_id: Android display ID, or None for the server default.

        Returns:
            None.

        Raises:
            ValueError: duration_ms is negative.
            Py2niumError: The long-press request failed or was rejected.
        """
        if duration_ms < 0:
            raise ValueError("duration_ms must be non-negative")
        data = {"x": x, "y": y, "duration": duration_ms}
        self._gesture(
            routes.GESTURE_CLICK,
            data,
            timeout_s=duration_ms / 1000 + 5.0,
            displayId=display_id,
        )

    def double_click(self, x: int, y: int, *, display_id: int | None = None) -> None:
        """Tap the same point twice on an Android display.

        Args:
            x: Horizontal coordinate in pixels.
            y: Vertical coordinate in pixels.
            display_id: Android display ID, or None for the server default.

        Returns:
            None.

        Raises:
            Py2niumError: The double-tap request failed.
        """
        self._gesture(
            routes.GESTURE_DOUBLE_CLICK, {"x": x, "y": y}, displayId=display_id
        )

    def swipe(
        self,
        start_x: int,
        start_y: int,
        end_x: int,
        end_y: int,
        *,
        speed: int | None = None,
        display_id: int | None = None,
    ) -> None:
        """Swipe between two points on an Android display.

        Args:
            start_x: Starting horizontal coordinate in pixels.
            start_y: Starting vertical coordinate in pixels.
            end_x: Ending horizontal coordinate in pixels.
            end_y: Ending vertical coordinate in pixels.
            speed: Movement speed in pixels per second, or None for the server default.
            display_id: Android display ID, or None for the server default.

        Returns:
            None.

        Raises:
            ValueError: speed is negative.
            Py2niumError: The swipe request failed.
        """
        if speed is not None and speed < 0:
            raise ValueError("speed must be non-negative")
        data = {"startX": start_x, "startY": start_y, "endX": end_x, "endY": end_y}
        self._gesture(routes.GESTURE_SWIPE, data, speed=speed, displayId=display_id)

    def drag(
        self,
        start_x: int,
        start_y: int,
        end_x: int,
        end_y: int,
        *,
        speed: int | None = None,
        display_id: int | None = None,
    ) -> None:
        """Drag from one point to another on an Android display.

        Args:
            start_x: Starting horizontal coordinate in pixels.
            start_y: Starting vertical coordinate in pixels.
            end_x: Ending horizontal coordinate in pixels.
            end_y: Ending vertical coordinate in pixels.
            speed: Movement speed in pixels per second, or None for the server default.
            display_id: Android display ID, or None for the server default.

        Returns:
            None.

        Raises:
            ValueError: speed is negative.
            Py2niumError: The drag request failed.
        """
        if speed is not None and speed < 0:
            raise ValueError("speed must be non-negative")
        data = {
            "startX": start_x,
            "startY": start_y,
            "endX": end_x,
            "endY": end_y,
            "isDragMode": True,
        }
        self._gesture(routes.GESTURE_SWIPE, data, speed=speed, displayId=display_id)

    def _gesture(
        self,
        route: routes.Route,
        data: dict[str, int],
        *,
        timeout_s: float | None = None,
        **optional: int | None,
    ) -> None:
        extra = {key: value for key, value in optional.items() if value is not None}
        self._execute(route, data | extra, timeout_s=timeout_s)


def _as_str(data: object) -> str:
    if not isinstance(data, str):
        raise ProtocolError("expected a string")
    return data


def _as_bool(data: object) -> bool:
    if not isinstance(data, bool):
        raise ProtocolError("expected a boolean")
    return data
