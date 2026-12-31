from collections.abc import Callable

import pytest
from fakes import FakeHandler

from py2nium.command import routes
from py2nium.driver.executor import CommandExecutor
from py2nium.driver.gesture import GestureActionBuilder

Step = Callable[[GestureActionBuilder], GestureActionBuilder]


@pytest.fixture
def executor(handler: FakeHandler) -> CommandExecutor:
    return CommandExecutor(handler)


@pytest.fixture
def builder(executor: CommandExecutor) -> GestureActionBuilder:
    return GestureActionBuilder(executor)


def sent(actions: list[dict[str, object]]) -> tuple[str, str, object]:
    route = routes.GESTURE_PERFORM
    return route.method, route.get_path(), actions


@pytest.mark.parametrize(
    ("step", "action"),
    [
        (lambda b: b.touch_down(1, 2), {"action": "touch_down", "x": 1, "y": 2}),
        (lambda b: b.move_to(3, 4), {"action": "touch_move", "x": 3, "y": 4}),
        (lambda b: b.touch_up(5, 6), {"action": "touch_up", "x": 5, "y": 6}),
        (lambda b: b.wait(100), {"action": "wait", "duration": 100}),
        (lambda b: b.wait(0), {"action": "wait", "duration": 0}),
    ],
)
def test_single_step(
    builder: GestureActionBuilder,
    handler: FakeHandler,
    step: Step,
    action: dict[str, object],
) -> None:
    assert step(builder) is builder  # allows chaining

    builder.perform()

    assert handler.last == sent([action])


def test_sends_steps_in_order_in_one_request(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.touch_down(1, 2).wait(50).move_to(3, 4).touch_up(3, 4).perform()

    assert len(handler.commands) == 1
    assert handler.last == sent(
        [
            {"action": "touch_down", "x": 1, "y": 2},
            {"action": "wait", "duration": 50},
            {"action": "touch_move", "x": 3, "y": 4},
            {"action": "touch_up", "x": 3, "y": 4},
        ]
    )


def test_sends_nothing_before_perform(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.touch_down(1, 2).touch_up(1, 2)

    assert handler.commands == []


def test_empty_perform_sends_nothing(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.perform()

    assert handler.commands == []


def test_perform_resets_builder(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.touch_down(1, 2).perform()
    builder.perform()  # nothing left to send

    assert len(handler.commands) == 1

    builder.touch_up(3, 4).perform()

    assert len(handler.commands) == 2
    assert handler.last == sent([{"action": "touch_up", "x": 3, "y": 4}])
    # the first request must not be changed by later steps
    assert handler.commands[0].data == [{"action": "touch_down", "x": 1, "y": 2}]


def test_negative_wait_adds_no_step(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.touch_down(1, 2)

    with pytest.raises(ValueError):
        builder.wait(-1)

    builder.perform()

    assert handler.last == sent([{"action": "touch_down", "x": 1, "y": 2}])


def test_failed_perform_drops_steps(
    monkeypatch: pytest.MonkeyPatch,
    executor: CommandExecutor,
    builder: GestureActionBuilder,
    handler: FakeHandler,
) -> None:
    def fail(*args: object, **kwargs: object) -> None:
        raise RuntimeError("boom")

    builder.touch_down(1, 2)

    with monkeypatch.context() as patch:
        patch.setattr(executor, "execute_command", fail)
        with pytest.raises(RuntimeError):
            builder.perform()

    builder.perform()

    assert handler.commands == []


def test_perform_sets_timeout_for_cumulative_waits(
    builder: GestureActionBuilder, handler: FakeHandler
) -> None:
    builder.touch_down(1, 2).wait(2000).wait(3000).touch_up(1, 2).perform()

    assert handler.commands[-1].timeout_s == 10.0
