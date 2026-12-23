from dataclasses import dataclass
from typing import Literal
from urllib.parse import quote

@dataclass(frozen=True, slots=True)
class Route:
    method: Literal['GET', 'POST']
    template: str

    def get_path(self, *params: str) -> str:
        parts = self.template.split("/")
        expected = sum(part.startswith(":") for part in parts)
        if len(params) != expected:
            raise ValueError(f"{self.template} needs {expected} parameters, got {len(params)}")

        values = iter(params)
        path = "/".join(
            quote(next(values), safe="") if part.startswith(":") else part for part in parts
        )
        return path

def _get(template: str) -> Route:
    return Route('GET', template)


def _post(template: str) -> Route:
    return Route('POST', template)


PING = _get("/ping")

APP_INFO = _post("/app/info")
LIST_APPS = _get("/app/packages")
INSTALL = _post("/app/install")

MATCH_IMAGE = _post("/capture/match")
MATCH_LIST_IMAGES = _post("/capture/match_list")
SCREENSHOT = _post("/capture/take")

DEVICE_INFO = _get("/device/info")
SHELL = _post("/device/shell")
DUMP_VIEW_HIERARCHY = _get("/device/source")
PERFORM_GLOBAL_ACTION = _get("/device/global_action")
SEND_KEY = _post("/device/key")
SEND_KEYS = _post("/device/keys")
ROTATION = _post("/device/rotation")
NETWORK = _post("/device/network")
SHOW_TOAST = _post("/device/toast")

QUERY_EVENT = _post("/device/event/query")
WAIT_EVENT = _post("/device/event/wait")

CLIPBOARD_GET = _get("/device/clipboard/get")
CLIPBOARD_SET = _post("/device/clipboard/set")
CLIPBOARD_CLEAR = _post("/device/clipboard/clear")

FIND_ELEMENT = _post("/elements/find_element")
FIND_CHILD_ELEMENT = _post("/elements/:element/find_element")
FIND_ELEMENTS = _post("/elements/find_elements")
FIND_CHILD_ELEMENTS = _post("/elements/:element/find_elements")

ELEMENT_PARENT = _get("/elements/:element/parent")
ELEMENT_CHILDREN = _get("/elements/:element/children")
ELEMENT_ATTRIBUTE = _get("/elements/:element/attribute/:attribute")
ELEMENT_REFRESH = _get("/elements/:element/refresh")
ELEMENT_DELETE = _get("/elements/:element/delete")
ELEMENT_CLICK = _post("/elements/:element/click")
ELEMENT_DOUBLE_CLICK = _post("/elements/:element/double_click")
ELEMENT_SWIPE = _post("/elements/:element/swipe")
ELEMENT_DRAG = _post("/elements/:element/drag")
ELEMENT_FLING = _post("/elements/:element/fling")
ELEMENT_PINCH_OPEN = _post("/elements/:element/pinch_open")
ELEMENT_PINCH_CLOSE = _post("/elements/:element/pinch_close")
ELEMENT_SET_TEXT = _post("/elements/:element/text")
ELEMENT_ACTION = _post("/elements/:element/action")

GESTURE_CLICK = _post("/gestures/click")
GESTURE_DOUBLE_CLICK = _post("/gestures/double_click")
GESTURE_SWIPE = _post("/gestures/swipe")
GESTURE_PERFORM = _post("/gestures/perform")