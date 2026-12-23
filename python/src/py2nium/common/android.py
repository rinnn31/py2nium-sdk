from dataclasses import dataclass
from enum import IntEnum, StrEnum
from typing import NamedTuple, Self

from py2nium.command.types import require
from py2nium.common.errors import ProtocolError

@dataclass(frozen=True, slots=True)
class DeviceInfo:
    sdk: int
    os: str
    screen_size: str
    manufacturer: str
    model: str
    product: str
    brand: str

    @classmethod
    def from_json(cls, data: object) -> Self:
        if not isinstance(data, dict):
            raise ProtocolError("device info must be a JSON object")
        return cls(
            sdk=require(data, "sdk", int),
            os=require(data, "os", str),
            screen_size=require(data, "screenSize", str),
            manufacturer=require(data, "manufacturer", str),
            model=require(data, "model", str),
            product=require(data, "product", str),
            brand=require(data, "brand", str),
        )

class Direction(StrEnum):
    LEFT = "LEFT"
    RIGHT = "RIGHT"
    UP = "UP"
    DOWN = "DOWN"


class Point(NamedTuple):
    x: int
    y: int


class Rect(NamedTuple):
    left: int
    top: int
    right: int
    bottom: int

    @property
    def width(self) -> int:
        return self.right - self.left

    @property
    def height(self) -> int:
        return self.bottom - self.top

    @property
    def center(self) -> Point:
        return Point(self.left + self.width // 2, self.top + self.height // 2)


class NodeAction(IntEnum):
    """AccessibilityNodeInfo.ACTION_* constants."""

    FOCUS = 0x00000001
    CLEAR_FOCUS = 0x00000002
    SELECT = 0x00000004
    CLEAR_SELECTION = 0x00000008
    CLICK = 0x00000010
    LONG_CLICK = 0x00000020
    ACCESSIBILITY_FOCUS = 0x00000040
    CLEAR_ACCESSIBILITY_FOCUS = 0x00000080
    NEXT_AT_MOVEMENT_GRANULARITY = 0x00000100
    PREVIOUS_AT_MOVEMENT_GRANULARITY = 0x00000200
    NEXT_HTML_ELEMENT = 0x00000400
    PREVIOUS_HTML_ELEMENT = 0x00000800
    SCROLL_FORWARD = 0x00001000
    SCROLL_BACKWARD = 0x00002000
    COPY = 0x00004000
    PASTE = 0x00008000
    CUT = 0x00010000
    SET_SELECTION = 0x00020000
    EXPAND = 0x00040000
    COLLAPSE = 0x00080000
    DISMISS = 0x00100000
    SET_TEXT = 0x00200000


class ActionArgument(StrEnum):
    """AccessibilityNodeInfo.ACTION_ARGUMENT_* keys."""

    COLUMN_INT = "android.view.accessibility.action.ARGUMENT_COLUMN_INT"
    DIRECTION_INT = "android.view.accessibility.action.ARGUMENT_DIRECTION_INT"
    EXTEND_SELECTION_BOOLEAN = "ACTION_ARGUMENT_EXTEND_SELECTION_BOOLEAN"
    HTML_ELEMENT_STRING = "ACTION_ARGUMENT_HTML_ELEMENT_STRING"
    MOVEMENT_GRANULARITY_INT = "ACTION_ARGUMENT_MOVEMENT_GRANULARITY_INT"
    MOVE_WINDOW_X = "ACTION_ARGUMENT_MOVE_WINDOW_X"
    MOVE_WINDOW_Y = "ACTION_ARGUMENT_MOVE_WINDOW_Y"
    PRESS_AND_HOLD_DURATION_MILLIS_INT = (
        "android.view.accessibility.action.ARGUMENT_PRESS_AND_HOLD_DURATION_MILLIS_INT"
    )
    PROGRESS_VALUE = "android.view.accessibility.action.ARGUMENT_PROGRESS_VALUE"
    ROW_INT = "android.view.accessibility.action.ARGUMENT_ROW_INT"
    SCROLL_AMOUNT_FLOAT = "android.view.accessibility.action.ARGUMENT_SCROLL_AMOUNT_FLOAT"
    SELECTION_END_INT = "ACTION_ARGUMENT_SELECTION_END_INT"
    SELECTION_START_INT = "ACTION_ARGUMENT_SELECTION_START_INT"
    SET_TEXT_CHARSEQUENCE = "ACTION_ARGUMENT_SET_TEXT_CHARSEQUENCE"
