class Py2niumError(Exception):
    """Base class for all SDK exceptions"""


class MismatchApiVersionError(Py2niumError):
    def __init__(
        self,
        server_api_version: str | None,
        min_supported_version: str,
        max_supported_version: str,
    ) -> None:
        super().__init__(
            f"This SDK supports server API versions {min_supported_version} "
            f"to below {max_supported_version}, but the server reports {server_api_version}"
        )
        self.server_api_version = server_api_version
        self.min_supported_version = min_supported_version
        self.max_supported_version = max_supported_version


class ProtocolError(Py2niumError):
    pass


class TransportError(Py2niumError):
    pass


class InvalidInputError(Py2niumError):
    pass


class PathNotFoundError(Py2niumError):
    pass


class ServerError(Py2niumError):
    def __init__(
        self,
        error_name: str,
        error_message: str,
        metadata: dict[str, object] | None = None,
    ) -> None:
        super().__init__(error_message)
        self.error_name = error_name
        self.metadata = metadata
