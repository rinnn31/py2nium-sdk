import re
from collections.abc import Mapping
from enum import StrEnum

from py2nium.command import routes
from py2nium.common.android import Direction, NodeAction, Rect
from py2nium.common.errors import ProtocolError
from py2nium.driver.executor import CommandExecutor
from py2nium.driver.search import SearchContext

_BOUNDS = re.compile(r"\[(-?\d+),(-?\d+)\]\[(-?\d+),(-?\d+)\]")


class ElementAttribute(StrEnum):
    INDEX = "index"
    CLASS_NAME = "class"
    PACKAGE = "package"
    RESOURCE_ID = "resource-id"
    TEXT = "text"
    HINT = "hint"
    CONTENT_DESC = "content-desc"
    BOUNDS = "bounds"
    CHECKABLE = "checkable"
    CHECKED = "checked"
    CLICKABLE = "clickable"
    ENABLED = "enabled"
    FOCUSABLE = "focusable"
    FOCUSED = "focused"
    LONG_CLICKABLE = "long-clickable"
    PASSWORD = "password"
    SCROLLABLE = "scrollable"
    SELECTED = "selected"
    DISPLAYED = "displayed"


class AndroidElement(SearchContext):
    """An element in the server's element cache, addressed by its id."""

    def __init__(self, element_id: str, executor: CommandExecutor) -> None:
        self._element_id = element_id
        self._executor = executor

    @property
    def element_id(self) -> str:
        return self._element_id

    def __repr__(self) -> str:
        return f"AndroidElement({self._element_id!r})"

    def _search_target(self, first: bool) -> tuple[routes.Route, tuple[str, ...]]:
        route = routes.FIND_CHILD_ELEMENT if first else routes.FIND_CHILD_ELEMENTS
        return route, (self._element_id,)

    def _execute(
        self, route: routes.Route, *params: str, data: object = None
    ) -> object:
        path = route.get_path(self._element_id, *params)
        return self._executor.execute_command(path, route.method, data)

    def get_attribute(self, name: str) -> str | int | bool | None:
        value = self._execute(routes.ELEMENT_ATTRIBUTE, name)
        if value is None or isinstance(value, (str, int)):
            return value
        raise ProtocolError(f"unexpected value for attribute {name!r}")

    def get_text(self) -> str | None:
        value = self.get_attribute("text")
        return None if value is None else str(value)

    def get_bounds(self) -> Rect:
        value = self.get_attribute("bounds")
        match = _BOUNDS.fullmatch(value) if isinstance(value, str) else None
        if match is None:
            raise ProtocolError(f"invalid bounds: {value!r}")
        return Rect(*(int(number) for number in match.groups()))

    def get_child(self, index: int = 0) -> "AndroidElement":
        """Raise InvalidInputError if the index is out of range."""
        data = self._execute(
            routes.ELEMENT_CHILDREN, data={"query": "get", "index": index}
        )
        children = self._to_elements(data)
        if not children:
            raise ProtocolError("expected one child element")
        return children[0]

    def get_children(self) -> list["AndroidElement"]:
        return self._to_elements(
            self._execute(routes.ELEMENT_CHILDREN, data={"query": "get_all"})
        )

    def get_child_count(self) -> int:
        count = self._execute(routes.ELEMENT_CHILDREN, data={"query": "count"})
        if not isinstance(count, int):
            raise ProtocolError("expected a child count")
        return count

    def get_parent(self) -> "AndroidElement | None":
        parent_id = self._execute(routes.ELEMENT_PARENT)
        if parent_id is None:
            return None
        if not isinstance(parent_id, str):
            raise ProtocolError("expected a parent element id")
        return AndroidElement(parent_id, self._executor)

    def refresh(self) -> bool:
        return self._execute(routes.ELEMENT_REFRESH) is True

    def delete(self) -> None:
        """Remove the element from the server cache; this id stops working."""
        self._execute(routes.ELEMENT_DELETE)

    def click(
        self, *, x_offset: int = 0, y_offset: int = 0, duration_ms: int | None = None
    ) -> None:
        data = {"xOffset": x_offset, "yOffset": y_offset}
        if duration_ms is not None:
            data["duration"] = duration_ms
        self._execute(routes.ELEMENT_CLICK, data=data)

    def double_click(self, *, x_offset: int = 0, y_offset: int = 0) -> None:
        data = {"xOffset": x_offset, "yOffset": y_offset}
        self._execute(routes.ELEMENT_DOUBLE_CLICK, data=data)

    def set_text(self, text: str, *, append: bool = False) -> None:
        self._execute(
            routes.ELEMENT_SET_TEXT, data={"text": text, "isAppendMode": append}
        )

    def drag_to(
        self, target: "AndroidElement | tuple[int, int]", *, speed: int | None = None
    ) -> None:
        data: dict[str, object]
        if isinstance(target, AndroidElement):
            data = {"targetElement": target.element_id}
        else:
            data = {"destX": target[0], "destY": target[1]}
        self._execute(routes.ELEMENT_DRAG, data=_with_speed(data, speed))

    def swipe(
        self, direction: Direction, percent: float, *, speed: int | None = None
    ) -> None:
        data = {"direction": direction, "percent": percent}
        self._execute(routes.ELEMENT_SWIPE, data=_with_speed(data, speed))

    def fling(self, direction: Direction, *, speed: int | None = None) -> bool:
        """Return True if there is more content to scroll."""
        data = _with_speed({"direction": direction}, speed)
        return self._execute(routes.ELEMENT_FLING, data=data) is True

    def pinch_open(self, percent: float, *, speed: int | None = None) -> None:
        data = _with_speed({"percent": percent}, speed)
        self._execute(routes.ELEMENT_PINCH_OPEN, data=data)

    def pinch_close(self, percent: float, *, speed: int | None = None) -> None:
        data = _with_speed({"percent": percent}, speed)
        self._execute(routes.ELEMENT_PINCH_CLOSE, data=data)

    def perform_action(
        self,
        action: NodeAction | int,
        args: Mapping[str, str | int | bool] | None = None,
    ) -> bool:
        data = {"action": action, "args": dict(args or {})}
        return self._execute(routes.ELEMENT_ACTION, data=data) is True

    def focus(self) -> bool:
        return self.perform_action(NodeAction.FOCUS)


def _with_speed(data: Mapping[str, object], speed: int | None) -> dict[str, object]:
    return dict(data) if speed is None else {**data, "speed": speed}
