class Py2niumError(Exception):
    """Base class for SDK-specific exceptions."""


class MismatchApiVersionError(Py2niumError):
    """The response has a missing, invalid, or unsupported server API version."""

    def __init__(
        self,
        server_api_version: str | None,
        min_supported_version: str,
        max_supported_version: str,
    ) -> None:
        """Record the reported API version and the SDK's compatibility bounds.

        Args:
            server_api_version: Version reported by the server, or None if missing.
            min_supported_version: Inclusive lower version bound.
            max_supported_version: Exclusive upper version bound.

        Returns:
            None.
        """
        super().__init__(
            f"This SDK supports server API versions {min_supported_version} "
            f"to below {max_supported_version}, but the server reports {server_api_version}"
        )
        self.server_api_version = server_api_version
        self.min_supported_version = min_supported_version
        self.max_supported_version = max_supported_version


class ProtocolError(Py2niumError):
    """The server response does not have the status, format, or data expected."""


class TransportError(Py2niumError):
    """A transport problem, such as a connection failure or request timeout."""


class InvalidInputError(Py2niumError):
    """The server rejected invalid input (`InvalidInputException` or HTTP 400)."""


class PathNotFoundError(Py2niumError):
    """The server reported an unknown path (`UnknowPathException` or HTTP 404)."""


class ServerError(Py2niumError):
    """An HTTP 500 error reported by the server, with its name and optional metadata."""

    def __init__(
        self,
        error_name: str,
        error_message: str,
        metadata: dict[str, object] | None = None,
    ) -> None:
        """Record the server's error details for the caller.

        Args:
            error_name: Error type reported by the server.
            error_message: Human-readable server message used as the exception text.
            metadata: Optional additional details from the server.

        Returns:
            None.
        """
        super().__init__(error_message)
        self.error_name = error_name
        self.metadata = metadata
