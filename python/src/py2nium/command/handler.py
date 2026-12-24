from abc import ABC, abstractmethod

from py2nium.command.types import CommandInfo, Response


class CommandHandler(ABC):
    @abstractmethod
    def handle(self, command: CommandInfo) -> Response: ...

    def close(self) -> None:
        """Release resources, override if the handler holds any"""
