import re
from collections.abc import Mapping
from enum import StrEnum
from math import isfinite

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
        """Server-assigned element ID; reading it does not verify the cache entry."""
        return self._element_id

    def __repr__(self) -> str:
        return f"AndroidElement({self._element_id!r})"

    def _search_target(self, first: bool) -> tuple[routes.Route, tuple[str, ...]]:
        route = routes.FIND_CHILD_ELEMENT if first else routes.FIND_CHILD_ELEMENTS
        return route, (self._element_id,)

    def _execute(
        self,
        route: routes.Route,
        *params: str,
        data: object = None,
        timeout_s: float | None = None,
    ) -> object:
        path = route.get_path(self._element_id, *params)
        return self._executor.execute_command(
            path, route.method, data, timeout_s=timeout_s
        )

    def get_attribute(self, name: str) -> str | int | bool | None:
        """Read a named attribute from the currently cached Android element.

        Args:
            name: Server attribute name, such as ``text`` or ``resource-id``.

        Returns:
            A string, integer, boolean, or None if no value was returned.

        Raises:
            Py2niumError: The element is unavailable, the request failed, or the
                response contains an unexpected attribute type.
        """
        value = self._execute(routes.ELEMENT_ATTRIBUTE, name)
        if value is None or isinstance(value, (str, int)):
            return value
        raise ProtocolError(f"unexpected value for attribute {name!r}")

    def get_text(self) -> str | None:
        """Read the element's text attribute.

        Returns:
            Text as a string, or None if no text value was returned.

        Raises:
            Py2niumError: The attribute request failed or returned an invalid value.
        """
        value = self.get_attribute("text")
        return None if value is None else str(value)

    def get_bounds(self) -> Rect:
        """Read the element's screen bounds.

        Returns:
            A rectangle with left, top, right, and bottom edges in screen pixels.

        Raises:
            Py2niumError: The request failed or the bounds are missing or malformed.
        """
        value = self.get_attribute("bounds")
        match = _BOUNDS.fullmatch(value) if isinstance(value, str) else None
        if match is None:
            raise ProtocolError(f"invalid bounds: {value!r}")
        return Rect(*(int(number) for number in match.groups()))

    def get_child(self, index: int = 0) -> "AndroidElement":
        """Get one immediate child by index.

        Args:
            index: Zero-based child position.

        Returns:
            A handle to the requested child.

        Raises:
            InvalidInputError: The index is out of range.
            Py2niumError: The request otherwise failed or returned invalid child data.
        """
        data = self._execute(
            routes.ELEMENT_CHILDREN, data={"query": "get", "index": index}
        )
        children = self._to_elements(data)
        if len(children) != 1:
            raise ProtocolError("expected one child element")
        return children[0]

    def get_children(self) -> list["AndroidElement"]:
        """Get the immediate children of this element.

        Returns:
            Child handles in server order, or an empty list if there are no children.

        Raises:
            Py2niumError: The request failed or returned invalid child data.
        """
        return self._to_elements(
            self._execute(routes.ELEMENT_CHILDREN, data={"query": "get_all"})
        )

    def get_child_count(self) -> int:
        """Count the immediate children of this element.

        Returns:
            The number of children.

        Raises:
            Py2niumError: The request failed or returned an invalid count.
        """
        count = self._execute(routes.ELEMENT_CHILDREN, data={"query": "count"})
        if not isinstance(count, int) or isinstance(count, bool):
            raise ProtocolError("expected a child count")
        return count

    def get_parent(self) -> "AndroidElement | None":
        """Get the immediate parent of this element.

        Returns:
            A handle to the parent, or None if the server returned no parent.

        Raises:
            Py2niumError: The request failed or returned an invalid parent ID.
        """
        parent_id = self._execute(routes.ELEMENT_PARENT)
        if parent_id is None:
            return None
        if not isinstance(parent_id, str):
            raise ProtocolError("expected a parent element id")
        return AndroidElement(parent_id, self._executor)

    def refresh(self) -> bool:
        """Ask Android to refresh the element's accessibility node.

        Returns:
            True if the server reports that the node was refreshed; otherwise False.

        Raises:
            Py2niumError: The refresh request failed, for example if the ID was evicted.
        """
        return self._execute(routes.ELEMENT_REFRESH) is True

    def delete(self) -> None:
        """Evict this element ID from the server cache without changing the UI.

        Returns:
            None. The evicted ID can no longer be used to address the element.

        Raises:
            Py2niumError: The cache deletion request failed.
        """
        self._execute(routes.ELEMENT_DELETE)

    def click(
        self, *, x_offset: int = 0, y_offset: int = 0, duration_ms: int | None = None
    ) -> None:
        """Tap or long-press this element. The server clamps the point to its bounds.

        Args:
            x_offset: Horizontal offset from the element center in pixels.
            y_offset: Vertical offset from the element center in pixels.
            duration_ms: Non-negative hold duration in milliseconds, or None for a tap.

        Returns:
            None.

        Raises:
            ValueError: duration_ms is negative.
            Py2niumError: The tap or long-press request failed.
        """
        data = {"xOffset": x_offset, "yOffset": y_offset}
        timeout_s: float | None = None
        if duration_ms is not None:
            if duration_ms < 0:
                raise ValueError("duration_ms must be non-negative")
            data["duration"] = duration_ms
            timeout_s = duration_ms / 1000 + 5.0
        self._execute(routes.ELEMENT_CLICK, data=data, timeout_s=timeout_s)

    def double_click(self, *, x_offset: int = 0, y_offset: int = 0) -> None:
        """Double-tap this element. The server clamps the point to its bounds.

        Args:
            x_offset: Horizontal offset from the element center in pixels.
            y_offset: Vertical offset from the element center in pixels.

        Returns:
            None.

        Raises:
            Py2niumError: The double-tap request failed.
        """
        data = {"xOffset": x_offset, "yOffset": y_offset}
        self._execute(routes.ELEMENT_DOUBLE_CLICK, data=data)

    def set_text(self, text: str, *, append: bool = False) -> None:
        """Set the text of this element.

        Args:
            text: Text to enter.
            append: Append to existing text instead of replacing it.

        Returns:
            None.

        Raises:
            Py2niumError: The text input request failed.
        """
        self._execute(
            routes.ELEMENT_SET_TEXT, data={"text": text, "isAppendMode": append}
        )

    def drag_to(
        self, target: "AndroidElement | tuple[int, int]", *, speed: int | None = None
    ) -> None:
        """Drag this element to another element or to a screen point.

        Args:
            target: Destination element or an (x, y) pair in screen pixels.
            speed: Movement speed in pixels per second, or None to omit it.

        Returns:
            None.

        Raises:
            ValueError: speed is negative.
            Py2niumError: The drag request failed.
        """
        data: dict[str, object]
        if isinstance(target, AndroidElement):
            data = {"targetElement": target.element_id}
        else:
            data = {"destX": target[0], "destY": target[1]}
        self._execute(routes.ELEMENT_DRAG, data=_with_speed(data, speed))

    def swipe(
        self, direction: Direction, percent: float, *, speed: int | None = None
    ) -> None:
        """Swipe within the element's bounds.

        Args:
            direction: Direction of the swipe.
            percent: Swipe distance ratio (at least 1.0).
            speed: Movement speed in pixels per second, or None to omit it.

        Returns:
            None.

        Raises:
            ValueError: percent is less than 1.0 or not finite, or speed is negative.
            Py2niumError: The swipe request failed or the server rejected an argument.
        """
        if not isfinite(percent) or percent < 1.0:
            raise ValueError("percent must be finite and at least 1.0")
        data = {"direction": direction, "percent": percent}
        self._execute(routes.ELEMENT_SWIPE, data=_with_speed(data, speed))

    def fling(self, direction: Direction, *, speed: int | None = None) -> bool:
        """Fling this element in the given direction.

        Args:
            direction: Direction of the fling.
            speed: Movement speed in pixels per second, or None to omit it.

        Returns:
            True if the server reports more content to scroll; otherwise False.

        Raises:
            ValueError: speed is negative.
            Py2niumError: The fling request failed.
        """
        data = _with_speed({"direction": direction}, speed)
        return self._execute(routes.ELEMENT_FLING, data=data, timeout_s=10.0) is True

    def pinch_open(self, percent: float, *, speed: int | None = None) -> None:
        """Perform an outward two-finger pinch on this element.

        Args:
            percent: Non-negative pinch distance ratio.
            speed: Movement speed in pixels per second, or None to omit it.

        Returns:
            None.

        Raises:
            ValueError: percent is negative or not finite, or speed is negative.
            Py2niumError: The pinch request failed or the server rejected an argument.
        """
        if not isfinite(percent) or percent < 0:
            raise ValueError("percent must be finite and non-negative")
        data = _with_speed({"percent": percent}, speed)
        self._execute(routes.ELEMENT_PINCH_OPEN, data=data)

    def pinch_close(self, percent: float, *, speed: int | None = None) -> None:
        """Perform an inward two-finger pinch on this element.

        Args:
            percent: Non-negative pinch distance ratio.
            speed: Movement speed in pixels per second, or None to omit it.

        Returns:
            None.

        Raises:
            ValueError: percent is negative or not finite, or speed is negative.
            Py2niumError: The pinch request failed or the server rejected an argument.
        """
        if not isfinite(percent) or percent < 0:
            raise ValueError("percent must be finite and non-negative")
        data = _with_speed({"percent": percent}, speed)
        self._execute(routes.ELEMENT_PINCH_CLOSE, data=data)

    def perform_action(
        self,
        action: NodeAction | int,
        args: Mapping[str, str | int | bool] | None = None,
    ) -> bool:
        """Perform an Android accessibility action on this element.

        Args:
            action: Android action constant or its raw integer ID.
            args: Action-specific Android argument names and values, if needed.

        Returns:
            True if the server reports that Android performed the action; otherwise False.

        Raises:
            Py2niumError: The accessibility action request failed.
        """
        data = {"action": action, "args": dict(args or {})}
        return self._execute(routes.ELEMENT_ACTION, data=data) is True

    def focus(self) -> bool:
        """Request input focus for this element.

        Returns:
            True if the server reports that the focus action succeeded; otherwise False.

        Raises:
            Py2niumError: The focus action request failed.
        """
        return self.perform_action(NodeAction.FOCUS)


def _with_speed(data: Mapping[str, object], speed: int | None) -> dict[str, object]:
    if speed is not None and speed < 0:
        raise ValueError("speed must be non-negative")
    return dict(data) if speed is None else {**data, "speed": speed}
