from typing import Self

from py2nium.command import routes
from py2nium.driver.executor import CommandExecutor


class GestureActionBuilder:
    """Collect raw touch steps and send them in one request."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor
        self._actions: list[dict[str, object]] = []

    def touch_down(self, x: int, y: int) -> Self:
        return self._add("touch_down", x=x, y=y)

    def move_to(self, x: int, y: int) -> Self:
        return self._add("touch_move", x=x, y=y)

    def touch_up(self, x: int, y: int) -> Self:
        return self._add("touch_up", x=x, y=y)

    def wait(self, duration_ms: int) -> Self:
        if duration_ms < 0:
            raise ValueError("duration_ms cannot be negative")
        return self._add("wait", duration=duration_ms)

    def perform(self) -> None:
        """Send the collected steps and reset the builder."""
        if not self._actions:
            return
        actions, self._actions = self._actions, []
        route = routes.GESTURE_PERFORM
        self._executor.execute_command(route.get_path(), route.method, actions)

    def _add(self, action: str, **params: int) -> Self:
        self._actions.append({"action": action, **params})
        return self
