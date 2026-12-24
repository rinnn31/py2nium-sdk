import pytest
from fakes import FakeHandler

from py2nium import AccessibilityEvent, Py2niumDriver
from py2nium.command.types import CommandInfo
from py2nium.common.errors import ProtocolError


@pytest.mark.parametrize(
    ("count", "delta_time_ms", "body"),
    [
        (10, None, {"count": 10}),
        (None, 5000, {"deltaTime": 5000}),
        (0, 0, {"count": 0, "deltaTime": 0}),
    ],
)
def test_query_events(
    driver: Py2niumDriver,
    handler: FakeHandler,
    count: int | None,
    delta_time_ms: int | None,
    body: dict[str, int],
) -> None:
    handler.data = [
        {"eventId": 32, "timestamp": 1234567, "queryTime": 1734880000000, "extra": 0}
    ]

    assert driver.query_events(count=count, delta_time_ms=delta_time_ms) == [
        AccessibilityEvent(32, 1234567, 1734880000000)
    ]
    assert handler.last == ("POST", "/device/event/query", body)


@pytest.mark.parametrize(("count", "delta"), [(None, None), (-1, None), (None, -1)])
def test_query_events_rejects_invalid_input(
    driver: Py2niumDriver, handler: FakeHandler, count: int | None, delta: int | None
) -> None:
    with pytest.raises(ValueError):
        driver.query_events(count=count, delta_time_ms=delta)

    assert handler.commands == []


@pytest.mark.parametrize(
    ("timeout_ms", "result"), [(5000, True), (600000, False), (0, False)]
)
def test_wait_for_event(
    driver: Py2niumDriver, handler: FakeHandler, timeout_ms: int, result: bool
) -> None:
    handler.data = result

    assert driver.wait_for_event(32, timeout_ms=timeout_ms) is result
    assert handler.commands == [
        CommandInfo(
            "POST",
            "/device/event/wait",
            {"eventId": 32, "timeout": timeout_ms},
            timeout_s=timeout_ms / 1000 + 5,
        )
    ]


@pytest.mark.parametrize("timeout_ms", [-1, 600001])
def test_wait_for_event_rejects_invalid_timeout(
    driver: Py2niumDriver, timeout_ms: int
) -> None:
    with pytest.raises(ValueError):
        driver.wait_for_event(32, timeout_ms=timeout_ms)


def test_wait_for_event_requires_boolean(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    handler.data = 1

    with pytest.raises(ProtocolError):
        driver.wait_for_event(32, timeout_ms=5000)


def test_global_action(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = True

    assert driver.perform_global_action(1) is True
    assert handler.last == ("GET", "/device/global_action", {"action": 1})
