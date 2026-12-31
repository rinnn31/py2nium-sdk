from typing import Self

from py2nium.command import routes
from py2nium.driver.executor import CommandExecutor


class GestureActionBuilder:
    """Collect raw touch steps and send them in one request."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor
        self._actions: list[dict[str, object]] = []

    def touch_down(self, x: int, y: int) -> Self:
        """Queue a touch-down step without sending it yet.

        Args:
            x: Horizontal coordinate in screen pixels.
            y: Vertical coordinate in screen pixels.

        Returns:
            This builder for chaining.
        """
        return self._add("touch_down", x=x, y=y)

    def move_to(self, x: int, y: int) -> Self:
        """Queue a touch-move step without sending it yet.

        Args:
            x: Destination horizontal coordinate in screen pixels.
            y: Destination vertical coordinate in screen pixels.

        Returns:
            This builder for chaining.
        """
        return self._add("touch_move", x=x, y=y)

    def touch_up(self, x: int, y: int) -> Self:
        """Queue a touch-release step without sending it yet.

        Args:
            x: Release horizontal coordinate in screen pixels.
            y: Release vertical coordinate in screen pixels.

        Returns:
            This builder for chaining.
        """
        return self._add("touch_up", x=x, y=y)

    def wait(self, duration_ms: int) -> Self:
        """Queue a delay between gesture steps without waiting locally.

        Args:
            duration_ms: Non-negative delay in milliseconds.

        Returns:
            This builder for chaining.

        Raises:
            ValueError: The delay is negative.
        """
        if duration_ms < 0:
            raise ValueError("duration_ms cannot be negative")
        return self._add("wait", duration=duration_ms)

    def perform(self) -> None:
        """Send queued gesture steps, doing nothing if the queue is empty.

        The queue is cleared before sending, even if the request fails.

        Returns:
            None.

        Raises:
            Py2niumError: The gesture request failed.
        """
        if not self._actions:
            return
        actions, self._actions = self._actions, []
        total_wait_ms = sum(
            step["duration"]
            for step in actions
            if step["action"] == "wait" and isinstance(step["duration"], int)
        )
        timeout_s = total_wait_ms / 1000 + 5.0 if total_wait_ms > 0 else None
        route = routes.GESTURE_PERFORM
        self._executor.execute_command(
            route.get_path(), route.method, actions, timeout_s=timeout_s
        )

    def _add(self, action: str, **params: int) -> Self:
        self._actions.append({"action": action, **params})
        return self
