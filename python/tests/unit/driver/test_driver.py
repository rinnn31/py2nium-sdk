from collections.abc import Callable

import pytest
from fakes import DEVICE_INFO, FakeHandler

from py2nium.common.errors import ProtocolError
from py2nium.driver import driver as driver_module
from py2nium.driver.driver import DEFAULT_BASE_URL, Py2niumDriver

Call = Callable[[Py2niumDriver], object]


def test_checks_device_on_start(handler: FakeHandler) -> None:
    handler.data = DEVICE_INFO

    Py2niumDriver(handler=handler)

    assert handler.last == ("GET", "/device/info", None)


def test_rejects_url_with_handler(handler: FakeHandler) -> None:
    with pytest.raises(ValueError):
        Py2niumDriver("http://x", handler=handler)


def test_keeps_callers_handler_open(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    with driver:
        pass

    assert not handler.closed


@pytest.mark.parametrize("data", [DEVICE_INFO, None])
def test_closes_own_handler(monkeypatch: pytest.MonkeyPatch, data: object) -> None:
    created = FakeHandler()
    created.data = data
    urls: list[str] = []

    def build(url: str) -> FakeHandler:
        urls.append(url)
        return created

    monkeypatch.setattr(driver_module, "HttpHandler", build)

    if data is None:  # start-up check fails
        with pytest.raises(ProtocolError):
            Py2niumDriver()
    else:
        Py2niumDriver().close()

    assert urls == [DEFAULT_BASE_URL]
    assert created.closed


@pytest.mark.parametrize(
    ("call", "path", "data"),
    [
        (lambda d: d.send_key(4), "/device/key", {"keyCode": 4, "metaState": 0}),
        (
            lambda d: d.send_keys((3, 4)),
            "/device/keys",
            {"keyCodes": [3, 4], "metaState": 0},
        ),
        (
            lambda d: d.set_rotation(90),
            "/device/rotation",
            {"rotation": 90, "displayId": 0},
        ),
        (lambda d: d.show_toast("hi"), "/device/toast", {"text": "hi", "duration": 1}),
        (lambda d: d.click(1, 2), "/gestures/click", {"x": 1, "y": 2}),
        (
            lambda d: d.long_click(1, 2, duration_ms=500, display_id=0),
            "/gestures/click",
            {"x": 1, "y": 2, "duration": 500, "displayId": 0},
        ),
        (lambda d: d.double_click(1, 2), "/gestures/double_click", {"x": 1, "y": 2}),
        (
            lambda d: d.swipe(1, 2, 3, 4, speed=9),
            "/gestures/swipe",
            {"startX": 1, "startY": 2, "endX": 3, "endY": 4, "speed": 9},
        ),
        (
            lambda d: d.drag(1, 2, 3, 4),
            "/gestures/swipe",
            {"startX": 1, "startY": 2, "endX": 3, "endY": 4, "isDragMode": True},
        ),
    ],
)
def test_post_requests(
    driver: Py2niumDriver, handler: FakeHandler, call: Call, path: str, data: object
) -> None:
    call(driver)

    assert handler.last == ("POST", path, data)


def test_shell_returns_output(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = "Pixel 8\n"

    assert driver.execute_shell("getprop") == "Pixel 8\n"
    assert handler.last == ("POST", "/device/shell", {"cmd": "getprop"})


def test_dump_view_hierarchy(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = "<hierarchy/>"

    assert driver.dump_view_hierarchy(include_invisible=True) == "<hierarchy/>"
    assert handler.last == ("GET", "/device/source", {"dumpInvisibleNode": "true"})


@pytest.mark.parametrize(
    "call",
    [
        lambda d: d.execute_shell(""),
        lambda d: d.show_toast(""),
        lambda d: d.set_rotation(45),
        lambda d: d.long_click(1, 2, duration_ms=-1),
        lambda d: d.swipe(1, 2, 3, 4, speed=-1),
        lambda d: d.drag(1, 2, 3, 4, speed=-1),
    ],
)
def test_invalid_arguments_send_nothing(
    driver: Py2niumDriver, handler: FakeHandler, call: Call
) -> None:
    with pytest.raises(ValueError):
        call(driver)

    assert handler.commands == []


def test_gesture_builder_and_api_version_exposed_on_driver(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    assert driver.api_version == "0.1.0-beta.1"
    driver.gesture().touch_down(1, 2).wait(200).touch_up(1, 2).perform()

    assert handler.commands[-1].path == "/gestures/perform"
    assert handler.commands[-1].timeout_s == pytest.approx(5.2)


def test_long_click_sets_transport_timeout(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    driver.long_click(1, 2, duration_ms=1500)

    assert handler.commands[-1].timeout_s == pytest.approx(6.5)


def test_rejects_timeout_with_custom_handler(handler: FakeHandler) -> None:
    with pytest.raises(ValueError):
        Py2niumDriver(handler=handler, timeout_s=10.0)
