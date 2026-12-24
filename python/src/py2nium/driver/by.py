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
    attribute: str
    value: str
    strategy: Strategy = Strategy.EQUALS

    def to_json(self) -> dict[str, object]:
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
        return cls("xpath", xpath, timeout_s=timeout_s, find_invisible=find_invisible)

    @classmethod
    def selector(
        cls,
        *rules: SelectorRule,
        match_any: bool = False,
        timeout_s: int | None = None,
        find_invisible: bool = False,
    ) -> "By":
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
        return cls._attribute("class", value, timeout_s, find_invisible)

    @classmethod
    def resource_id(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        return cls._attribute("resource-id", value, timeout_s, find_invisible)

    @classmethod
    def text(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        return cls._attribute("text", value, timeout_s, find_invisible)

    @classmethod
    def content_desc(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        return cls._attribute("content-desc", value, timeout_s, find_invisible)

    @classmethod
    def package_name(
        cls, value: str, *, timeout_s: int | None = None, find_invisible: bool = False
    ) -> "By":
        return cls._attribute("package", value, timeout_s, find_invisible)

    def to_json(self) -> dict[str, object]:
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
