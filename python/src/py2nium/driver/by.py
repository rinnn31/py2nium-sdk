from dataclasses import dataclass
from enum import StrEnum
from typing import Literal


class Strategy(StrEnum):
    EQUALS = "equals"
    CONTAINS = "contains"
    STARTS_WITH = "starts-with"
    ENDS_WITH = "ends-with"
    PATTERN = "pattern"


@dataclass(frozen=True, slots=True)
class SelectorRule:
    """Match an element attribute against a string using the given strategy."""

    attribute: str
    value: str
    strategy: Strategy = Strategy.EQUALS

    def to_json(self) -> dict[str, object]:
        """Convert the rule to its wire representation.

        Returns:
            A JSON-ready dictionary, not a serialized string.
        """
        return {
            "attribute": self.attribute,
            "value": self.value,
            "strategy": self.strategy,
        }


@dataclass(frozen=True, slots=True)
class By:
    """Element locator. Build it with the class methods."""

    locator: Literal["xpath", "selector"]
    value: str | tuple[SelectorRule, ...]
    match_any: bool = False
    timeout_s: int | None = None
    find_invisible: bool = False

    def __post_init__(self) -> None:
        if not self.value:
            raise ValueError("locator value cannot be empty")
        if self.timeout_s is not None and not 0 <= self.timeout_s <= 60000:
            raise ValueError("timeout_s must be between 0 and 60000")

    @classmethod
    def xpath(
        cls, xpath: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Build a locator from an XPath expression.

        Args:
            xpath: Non-empty XPath expression to evaluate on the server.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A locator for use in element searches.

        Raises:
            ValueError: The expression is empty or the timeout is out of range.
        """
        return cls("xpath", xpath, timeout_s=timeout_s, find_invisible=find_invisible)

    @classmethod
    def selector(
        cls,
        *rules: SelectorRule,
        match_any: bool = False,
        timeout_s: int | None = None,
        find_invisible: bool = False,
    ) -> "By":
        """Build a locator from one or more attribute rules.

        Args:
            *rules: Attribute rules to apply.
            match_any: Match any rule instead of requiring all rules.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A locator for use in element searches.

        Raises:
            ValueError: No rules were supplied or the timeout is out of range.
        """
        return cls("selector", rules, match_any, timeout_s, find_invisible)

    @classmethod
    def _attribute(
        cls, name: str, value: str, timeout_s: int | None, find_invisible: bool
    ) -> "By":
        if not value:
            raise ValueError(f"{name} cannot be empty")
        rule = SelectorRule(name, value)
        return cls.selector(rule, timeout_s=timeout_s, find_invisible=find_invisible)

    @classmethod
    def class_name(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Match an Android widget class name exactly.

        Args:
            value: Non-empty widget class name.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A class-name locator.

        Raises:
            ValueError: The value is empty or the timeout is out of range.
        """
        return cls._attribute("class", value, timeout_s, find_invisible)

    @classmethod
    def resource_id(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Match an Android resource ID exactly.

        Args:
            value: Non-empty resource ID string.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A resource-ID locator.

        Raises:
            ValueError: The value is empty or the timeout is out of range.
        """
        return cls._attribute("resource-id", value, timeout_s, find_invisible)

    @classmethod
    def text(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Match an element's text exactly.

        Args:
            value: Non-empty text to match.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A text locator.

        Raises:
            ValueError: The value is empty or the timeout is out of range.
        """
        return cls._attribute("text", value, timeout_s, find_invisible)

    @classmethod
    def content_desc(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Match an element's accessibility content description exactly.

        Args:
            value: Non-empty content description.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A content-description locator.

        Raises:
            ValueError: The value is empty or the timeout is out of range.
        """
        return cls._attribute("content-desc", value, timeout_s, find_invisible)

    @classmethod
    def package_name(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        """Match an element's Android package name exactly.

        Args:
            value: Non-empty package name.
            timeout_s: Server search timeout in seconds (0 to 60,000), or None to omit it.
            find_invisible: Include invisible elements in the search.

        Returns:
            A package-name locator.

        Raises:
            ValueError: The value is empty or the timeout is out of range.
        """
        return cls._attribute("package", value, timeout_s, find_invisible)

    def to_json(self) -> dict[str, object]:
        """Convert the locator to its wire representation.

        Returns:
            A JSON-ready dictionary, omitting an unspecified timeout.
        """
        data: dict[str, object] = {
            "locator": self.locator,
            "value": self.value
            if isinstance(self.value, str)
            else [rule.to_json() for rule in self.value],
            "findInvisibleElement": self.find_invisible,
        }
        if self.match_any:
            data["selectorMatchType"] = "match_any"
        if self.timeout_s is not None:
            data["timeout"] = self.timeout_s
        return data
