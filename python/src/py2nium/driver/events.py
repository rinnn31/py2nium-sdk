from dataclasses import dataclass
from typing import Self

from py2nium.command.types import require
from py2nium.common.errors import ProtocolError


@dataclass(frozen=True, slots=True)
class AccessibilityEvent:
    """An Android accessibility event from the server's buffer.

    Attributes:
        event_id: Android accessibility event type, as an integer.
        timestamp: Event time as device uptime in milliseconds.
        query_time: Query time in milliseconds since the Unix epoch.
    """

    event_id: int
    timestamp: int
    query_time: int

    @classmethod
    def from_json(cls, data: object) -> Self:
        """Parse a buffered accessibility event, ignoring unrecognized fields.

        Args:
            data: Decoded event object with its type and timestamps.

        Returns:
            The parsed accessibility event.

        Raises:
            ProtocolError: The object or a required field is missing or invalid.
        """
        if not isinstance(data, dict):
            raise ProtocolError("expected an accessibility event object")
        return cls(
            event_id=require(data, "eventId", int),
            timestamp=require(data, "timestamp", int),
            query_time=require(data, "queryTime", int),
        )
