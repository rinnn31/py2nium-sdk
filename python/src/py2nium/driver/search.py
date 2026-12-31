from __future__ import annotations

from abc import ABC, abstractmethod
from typing import TYPE_CHECKING

from py2nium.command import routes
from py2nium.command.types import require
from py2nium.common.errors import ProtocolError
from py2nium.driver.by import By
from py2nium.driver.executor import CommandExecutor

if TYPE_CHECKING:
    from py2nium.driver.element import AndroidElement


class SearchContext(ABC):
    """Element lookup shared by the driver and elements."""

    _executor: CommandExecutor

    @abstractmethod
    def _search_target(self, first: bool) -> tuple[routes.Route, tuple[str, ...]]: ...

    def find_element(self, by: By) -> AndroidElement | None:
        """Find the first matching element in this search scope.

        When called on an element, the search is scoped to its descendants.

        Args:
            by: Locator describing the match criteria and optional search timeout.

        Returns:
            The first matching element, or None when the server returns no matches.

        Raises:
            Py2niumError: The search failed or returned invalid element data.
        """
        found = self._search(by, first=True)
        if not found:
            return None
        return found[0]

    def find_elements(self, by: By) -> list[AndroidElement]:
        """Find all matching elements in this search scope.

        When called on an element, the search is scoped to its descendants.

        Args:
            by: Locator describing the match criteria and optional search timeout.

        Returns:
            Matching element handles, or an empty list if none matched.

        Raises:
            Py2niumError: The search failed or returned invalid element data.
        """
        return self._search(by, first=False)

    def _search(self, by: By, *, first: bool) -> list[AndroidElement]:
        route, params = self._search_target(first)
        timeout_s = None if by.timeout_s is None else by.timeout_s + 5.0
        data = self._executor.execute_command(
            route.get_path(*params), route.method, by.to_json(), timeout_s=timeout_s
        )
        return self._to_elements(data)

    def _to_elements(self, data: object) -> list[AndroidElement]:
        from py2nium.driver.element import AndroidElement

        if not isinstance(data, list) or not all(
            isinstance(item, dict) for item in data
        ):
            raise ProtocolError("expected a list of elements")
        return [
            AndroidElement(require(item, "elementId", str), self._executor)
            for item in data
        ]
