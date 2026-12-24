from abc import ABC, abstractmethod

from py2nium.command.types import CommandInfo, Response


class CommandHandler(ABC):
    """Transport extension point for delivering driver commands."""

    @abstractmethod
    def handle(self, command: CommandInfo) -> Response:
        """Send one command, honoring its timeout when specified.

        Args:
            command: SDK request containing the method, path, data, and timeout.

        Returns:
            The raw response, including any HTTP error status.

        Raises:
            TransportError: The request could not be delivered or timed out.
        """
        ...

    def close(self) -> None:
        """Release transport resources. Override this if the handler owns any.

        Returns:
            None.
        """
