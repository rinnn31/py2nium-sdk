from dataclasses import dataclass
from typing import Literal
from urllib.parse import quote


@dataclass(frozen=True, slots=True)
class Route:
    method: Literal["GET", "POST"]
    template: str

    def get_path(self, *params: str) -> str:
        expected = sum(p.startswith(":") for p in self.template.split("/"))
        if len(params) != expected:
            raise ValueError(
                f"{self.template} needs {expected} parameters, got {len(params)}"
            )
        values = iter(params)
        parts = self.template.split("/")
        return "/".join(
            _encode_segment(next(values)) if p.startswith(":") else p for p in parts
        )


def _encode_segment(value: str) -> str:
    if value == ".":
        return "%2E"
    if value == "..":
        return "%2E%2E"
    return quote(value, safe="")


PING = Route("GET", "/ping")
APP_INFO = Route("POST", "/app/info")
APP_PACKAGES = Route("GET", "/app/packages")
APP_INSTALL = Route("POST", "/app/install")

DEVICE_INFO = Route("GET", "/device/info")
DUMP_VIEW_HIERARCHY = Route("GET", "/device/source")
SHELL = Route("POST", "/device/shell")
SEND_KEY = Route("POST", "/device/key")
SEND_KEYS = Route("POST", "/device/keys")
ROTATION = Route("POST", "/device/rotation")
SHOW_TOAST = Route("POST", "/device/toast")
GLOBAL_ACTION = Route("GET", "/device/global_action")
EVENT_QUERY = Route("POST", "/device/event/query")
EVENT_WAIT = Route("POST", "/device/event/wait")

CLIPBOARD_GET = Route("GET", "/device/clipboard/get")
CLIPBOARD_SET = Route("POST", "/device/clipboard/set")
CLIPBOARD_CLEAR = Route("POST", "/device/clipboard/clear")
NETWORK = Route("POST", "/device/network")

SCREENSHOT = Route("POST", "/capture/take")
MATCH_IMAGE = Route("POST", "/capture/match")
MATCH_LIST_IMAGES = Route("POST", "/capture/match_list")

GESTURE_PERFORM = Route("POST", "/gestures/perform")
GESTURE_CLICK = Route("POST", "/gestures/click")
GESTURE_DOUBLE_CLICK = Route("POST", "/gestures/double_click")
GESTURE_SWIPE = Route("POST", "/gestures/swipe")

FIND_ELEMENT = Route("POST", "/elements/find_element")
FIND_ELEMENTS = Route("POST", "/elements/find_elements")

_E = "/elements/:element"
FIND_CHILD_ELEMENT = Route("POST", _E + "/find_element")
FIND_CHILD_ELEMENTS = Route("POST", _E + "/find_elements")
ELEMENT_PARENT = Route("GET", _E + "/parent")
ELEMENT_CHILDREN = Route("GET", _E + "/children")
ELEMENT_ATTRIBUTE = Route("GET", _E + "/attribute/:attribute")
ELEMENT_REFRESH = Route("GET", _E + "/refresh")
ELEMENT_DELETE = Route("GET", _E + "/delete")
ELEMENT_CLICK = Route("POST", _E + "/click")
ELEMENT_DOUBLE_CLICK = Route("POST", _E + "/double_click")
ELEMENT_SWIPE = Route("POST", _E + "/swipe")
ELEMENT_DRAG = Route("POST", _E + "/drag")
ELEMENT_FLING = Route("POST", _E + "/fling")
ELEMENT_PINCH_OPEN = Route("POST", _E + "/pinch_open")
ELEMENT_PINCH_CLOSE = Route("POST", _E + "/pinch_close")
ELEMENT_SET_TEXT = Route("POST", _E + "/text")
ELEMENT_ACTION = Route("POST", _E + "/action")
