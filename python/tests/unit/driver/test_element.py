from collections.abc import Callable

import pytest
from fakes import FakeHandler

from py2nium.common.android import Direction, NodeAction
from py2nium.common.errors import ProtocolError
from py2nium.driver.element import AndroidElement

Call = Callable[[AndroidElement], object]


@pytest.mark.parametrize(
    ("call", "route", "data"),
    [
        (lambda e: e.click(), "click", {"xOffset": 0, "yOffset": 0}),
        (
            lambda e: e.click(x_offset=1, y_offset=2, duration_ms=500),
            "click",
            {"xOffset": 1, "yOffset": 2, "duration": 500},
        ),
        (lambda e: e.double_click(), "double_click", {"xOffset": 0, "yOffset": 0}),
        (lambda e: e.set_text("hi"), "text", {"text": "hi", "isAppendMode": False}),
        (lambda e: e.drag_to((3, 4)), "drag", {"destX": 3, "destY": 4}),
        (
            lambda e: e.swipe(Direction.UP, 1.0, speed=9),
            "swipe",
            {"direction": "UP", "percent": 1.0, "speed": 9},
        ),
        (lambda e: e.fling(Direction.DOWN), "fling", {"direction": "DOWN"}),
        (lambda e: e.pinch_open(0.5), "pinch_open", {"percent": 0.5}),
        (
            lambda e: e.pinch_close(0.5, speed=9),
            "pinch_close",
            {"percent": 0.5, "speed": 9},
        ),
        (lambda e: e.focus(), "action", {"action": NodeAction.FOCUS, "args": {}}),
    ],
)
def test_interaction_requests(
    element: AndroidElement, handler: FakeHandler, call: Call, route: str, data: object
) -> None:
    call(element)

    assert handler.last == ("POST", f"/elements/e1/{route}", data)


def test_drag_to_element(element: AndroidElement, handler: FakeHandler) -> None:
    handler.data = [{"elementId": "e2"}]
    target = element.get_child()

    element.drag_to(target)

    assert handler.last[2] == {"targetElement": "e2"}


def test_get_attribute_encodes_name(
    element: AndroidElement, handler: FakeHandler
) -> None:
    handler.data = "Login"

    assert element.get_attribute("content-desc") == "Login"
    assert handler.last == ("GET", "/elements/e1/attribute/content-desc", None)


def test_get_bounds(element: AndroidElement, handler: FakeHandler) -> None:
    handler.data = "[10,20][110,220]"

    bounds = element.get_bounds()

    assert (bounds.width, bounds.height, bounds.center) == (100, 200, (60, 120))


@pytest.mark.parametrize("value", [None, "", "10,20,30,40"])
def test_get_bounds_rejects_bad_value(
    element: AndroidElement, handler: FakeHandler, value: object
) -> None:
    handler.data = value

    with pytest.raises(ProtocolError):
        element.get_bounds()


def test_children_queries(element: AndroidElement, handler: FakeHandler) -> None:
    handler.data = [{"elementId": "c"}]

    assert element.get_child(2).element_id == "c"
    assert handler.last == (
        "GET",
        "/elements/e1/children",
        {"query": "get", "index": 2},
    )

    assert len(element.get_children()) == 1
    assert handler.last[2] == {"query": "get_all"}

    handler.data = 3
    assert element.get_child_count() == 3
    assert handler.last[2] == {"query": "count"}


def test_get_parent(element: AndroidElement, handler: FakeHandler) -> None:
    assert element.get_parent() is None

    handler.data = "p1"
    parent = element.get_parent()

    assert parent is not None
    assert parent.element_id == "p1"


def test_refresh_and_delete(element: AndroidElement, handler: FakeHandler) -> None:
    handler.data = True
    assert element.refresh()
    assert handler.last == ("GET", "/elements/e1/refresh", None)

    element.delete()
    assert handler.last == ("GET", "/elements/e1/delete", None)


def test_get_child_count_rejects_bool(
    element: AndroidElement, handler: FakeHandler
) -> None:
    handler.data = True

    with pytest.raises(ProtocolError):
        element.get_child_count()


@pytest.mark.parametrize(
    "call",
    [
        lambda e: e.click(duration_ms=-1),
        lambda e: e.drag_to((1, 2), speed=-1),
        lambda e: e.swipe(Direction.UP, 0.5),
        lambda e: e.swipe(Direction.UP, float("nan")),
        lambda e: e.swipe(Direction.UP, 1.0, speed=-1),
        lambda e: e.fling(Direction.DOWN, speed=-1),
        lambda e: e.pinch_open(-0.1),
        lambda e: e.pinch_close(float("inf")),
        lambda e: e.pinch_open(0.5, speed=-1),
    ],
)
def test_invalid_interaction_arguments_send_nothing(
    element: AndroidElement, handler: FakeHandler, call: Call
) -> None:
    with pytest.raises(ValueError):
        call(element)

    assert handler.commands == []


def test_long_click_and_fling_set_transport_timeouts(
    element: AndroidElement, handler: FakeHandler
) -> None:
    element.click(duration_ms=2000)
    assert handler.commands[-1].timeout_s == pytest.approx(7.0)

    element.fling(Direction.DOWN)
    assert handler.commands[-1].timeout_s == 10.0
