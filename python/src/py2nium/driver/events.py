from dataclasses import dataclass
from typing import Self

from py2nium.command.types import require
from py2nium.common.errors import ProtocolError


@dataclass(frozen=True, slots=True)
class AccessibilityEvent:
    """A buffered event with device uptime and query epoch times in milliseconds."""

    event_id: int
    timestamp: int
    query_time: int

    @classmethod
    def from_json(cls, data: object) -> Self:
        """Parse a buffered event, ignoring unrecognized fields."""
        if not isinstance(data, dict):
            raise ProtocolError("expected an accessibility event object")
        return cls(
            event_id=require(data, "eventId", int),
            timestamp=require(data, "timestamp", int),
            query_time=require(data, "queryTime", int),
        )
