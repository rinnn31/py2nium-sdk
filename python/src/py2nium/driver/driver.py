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
from py2nium.driver.network import NetworkManager
from py2nium.driver.screen import ScreenVision
from py2nium.driver.search import SearchContext

DEFAULT_BASE_URL = "http://127.0.0.1:8080/py2nium"


class Py2niumDriver(SearchContext):
    def __init__(
        self, base_url: str | None = None, *, handler: CommandHandler | None = None
    ) -> None:
        if base_url is not None and handler is not None:
            raise ValueError("pass either base_url or handler, not both")

        self._owns_handler = handler is None
        if handler is None:
            handler = HttpHandler(base_url or DEFAULT_BASE_URL)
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

    def close(self) -> None:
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
        """Check server health, raising an SDK error if the response is not pong."""
        return self._execute(routes.PING, timeout_s=5.0) is True

    def get_device_info(self) -> DeviceInfo:
        return DeviceInfo.from_json(self._execute(routes.DEVICE_INFO))

    def dump_view_hierarchy(self, *, include_invisible: bool = False) -> str:
        query = {"dumpInvisibleNode": "true" if include_invisible else "false"}
        return _as_str(self._execute(routes.DUMP_VIEW_HIERARCHY, query))

    def execute_shell(self, command: str) -> str:
        if not command:
            raise ValueError("command cannot be empty")
        return _as_str(self._execute(routes.SHELL, {"cmd": command}))

    def send_key(self, key_code: int, *, meta_state: int = 0) -> bool:
        data = {"keyCode": key_code, "metaState": meta_state}
        return self._execute(routes.SEND_KEY, data) is True

    def send_keys(self, key_codes: Sequence[int], *, meta_state: int = 0) -> bool:
        data = {"keyCodes": list(key_codes), "metaState": meta_state}
        return self._execute(routes.SEND_KEYS, data) is True

    def set_rotation(self, rotation: int, *, display_id: int = 0) -> None:
        """Use 0, 90, 180, 270 or 360; -1 freezes and -2 unfreezes."""
        if rotation not in (0, 90, 180, 270, 360, -1, -2):
            raise ValueError(f"invalid rotation: {rotation}")
        self._execute(routes.ROTATION, {"rotation": rotation, "displayId": display_id})

    def show_toast(self, text: str, *, long: bool = True) -> None:
        if not text:
            raise ValueError("text cannot be empty")
        self._execute(routes.SHOW_TOAST, {"text": text, "duration": 1 if long else 0})

    def perform_global_action(self, action: int) -> bool:
        """Perform an Android global accessibility action by its integer ID."""
        return _as_bool(self._execute(routes.GLOBAL_ACTION, {"action": action}))

    def query_events(
        self, *, count: int | None = None, delta_time_ms: int | None = None
    ) -> list[AccessibilityEvent]:
        """Return buffered accessibility events, newest first; count takes precedence."""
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
        """Wait up to timeout_ms milliseconds for an Android accessibility event type."""
        if not 0 <= timeout_ms <= 600_000:
            raise ValueError("timeout_ms must be between 0 and 600000")
        data = {"eventId": event_id, "timeout": timeout_ms}
        return _as_bool(
            self._execute(routes.EVENT_WAIT, data, timeout_s=timeout_ms / 1000 + 5)
        )

    def click(self, x: int, y: int, *, display_id: int | None = None) -> None:
        self._gesture(routes.GESTURE_CLICK, {"x": x, "y": y}, displayId=display_id)

    def long_click(
        self, x: int, y: int, *, duration_ms: int, display_id: int | None = None
    ) -> None:
        data = {"x": x, "y": y, "duration": duration_ms}
        self._gesture(routes.GESTURE_CLICK, data, displayId=display_id)

    def double_click(self, x: int, y: int, *, display_id: int | None = None) -> None:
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
        data = {
            "startX": start_x,
            "startY": start_y,
            "endX": end_x,
            "endY": end_y,
            "isDragMode": True,
        }
        self._gesture(routes.GESTURE_SWIPE, data, speed=speed, displayId=display_id)

    def _gesture(
        self, route: routes.Route, data: dict[str, int], **optional: int | None
    ) -> None:
        extra = {key: value for key, value in optional.items() if value is not None}
        self._execute(route, data | extra)


def _as_str(data: object) -> str:
    if not isinstance(data, str):
        raise ProtocolError("expected a string")
    return data


def _as_bool(data: object) -> bool:
    if not isinstance(data, bool):
        raise ProtocolError("expected a boolean")
    return data
