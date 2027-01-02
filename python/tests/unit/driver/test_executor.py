import json

import pytest

from py2nium.command.handler import CommandHandler
from py2nium.command.types import CommandInfo, Response
from py2nium.common.errors import (
    InvalidInputError,
    MismatchApiVersionError,
    PathNotFoundError,
    ProtocolError,
    Py2niumError,
    ServerError,
)
from py2nium.common.version import SDK_API_VERSION
from py2nium.driver.executor import CommandExecutor


class FakeHandler(CommandHandler):
    def __init__(
        self,
        body: object,
        status: int = 200,
        version: str | None = SDK_API_VERSION,
    ) -> None:
        headers = {} if version is None else {"x-api-version": version}
        raw = body if isinstance(body, bytes) else json.dumps(body).encode()
        self.response = Response(status, headers, raw)
        self.commands: list[CommandInfo] = []
        self.closed = False

    def handle(self, command: CommandInfo) -> Response:
        self.commands.append(command)
        return self.response

    def close(self) -> None:
        self.closed = True


def run(handler: FakeHandler) -> object:
    return CommandExecutor(handler).execute_command("/x", "GET")


def test_sends_command() -> None:
    handler = FakeHandler({"success": True})

    CommandExecutor(handler).execute_command("/device/key", "POST", {"keyCode": 4})

    assert handler.commands == [CommandInfo("POST", "/device/key", {"keyCode": 4})]


@pytest.mark.parametrize("data", ["text", 3, False, [], {"sdk": 34}])
def test_returns_data(data: object) -> None:
    assert run(FakeHandler({"success": True, "data": data})) == data


def test_missing_data_is_none() -> None:
    assert run(FakeHandler({"success": True})) is None


@pytest.mark.parametrize(
    ("status", "error_class"),
    [
        (400, InvalidInputError),
        (404, PathNotFoundError),
    ],
)
def test_maps_client_request_errors(
    status: int, error_class: type[Py2niumError]
) -> None:
    error = {"errorType": "AnyException", "errorMessage": "boom"}

    with pytest.raises(error_class, match="boom"):
        run(FakeHandler({"success": False, "error": error}, status))


def test_maps_server_error_with_details() -> None:
    error = {
        "errorType": "SomeServerException",
        "errorMessage": "boom",
        "metadata": {"a": 1},
    }

    with pytest.raises(ServerError, match="boom") as caught:
        run(FakeHandler({"success": False, "error": error}, 500))

    assert caught.value.error_name == "SomeServerException"
    assert caught.value.metadata == {"a": 1}


@pytest.mark.parametrize(
    ("error_type", "status", "expected"),
    [
        ("io.py2nium.ElementNotFoundException", 500, ServerError),
        ("FeatureNotSupportedException", 500, ServerError),
        ("io.py2nium.InvalidInputException", 500, InvalidInputError),
        ("UnknowPathException", 500, PathNotFoundError),
    ],
)
def test_maps_errors_by_simple_class_name(
    error_type: str,
    status: int,
    expected: type[Py2niumError],
) -> None:
    error = {"errorType": error_type, "errorMessage": "detail"}

    with pytest.raises(expected, match="detail") as caught:
        run(FakeHandler({"success": False, "error": error}, status))

    if isinstance(caught.value, ServerError):
        assert caught.value.error_name == error_type


def test_allows_omitted_or_null_error_message() -> None:
    for error in [
        {"errorType": "NullPointerException"},
        {"errorType": "NullPointerException", "errorMessage": None},
    ]:
        with pytest.raises(ServerError) as caught:
            run(FakeHandler({"success": False, "error": error}, 500))

        assert caught.value.error_name == "NullPointerException"
        assert str(caught.value) == ""


def test_rejects_success_envelope_with_error_http_status() -> None:
    with pytest.raises(ProtocolError):
        run(FakeHandler({"success": True, "data": "ok"}, status=500))


def test_reads_api_version_header_case_insensitively() -> None:
    handler = FakeHandler({"success": True})
    handler.response = Response(
        200, {"X-Api-Version": "0.1.5+build.1"}, b'{"success": true}'
    )
    executor = CommandExecutor(handler)

    assert executor.execute_command("/x", "GET") is None
    assert executor.api_version == "0.1.5+build.1"


def test_rejects_post_body_over_16_mib() -> None:
    handler = FakeHandler({"success": True})
    oversized = {"payload": "a" * (16 * 1024 * 1024)}

    with pytest.raises(ValueError, match="16 MiB"):
        CommandExecutor(handler).execute_command("/x", "POST", oversized)

    assert handler.commands == []


def test_duck_typed_handler_without_inheritance() -> None:
    class CustomHandler:
        def __init__(self) -> None:
            self.closed = False

        def handle(self, command: CommandInfo) -> Response:
            return Response(200, {"X-Api-Version": "0.1.0"}, b'{"success": true}')

        def close(self) -> None:
            self.closed = True

    custom = CustomHandler()
    executor = CommandExecutor(custom)
    assert executor.execute_command("/x", "GET") is None
    executor.close()
    assert custom.closed


@pytest.mark.parametrize(
    "body",
    [
        b"<html>",
        b"",
        [],
        {},
        {"success": "true"},
        {"success": False},
        {"success": False, "error": {}},
    ],
)
def test_rejects_malformed_response(body: object) -> None:
    with pytest.raises(ProtocolError):
        run(FakeHandler(body))


@pytest.mark.parametrize("bad_version", ["0.2.0", "0.1", "0.1.1-alpha.1", "1.0.0"])
def test_rejects_unsupported_version(bad_version: str) -> None:
    executor = CommandExecutor(FakeHandler({"success": True}, version=bad_version))

    with pytest.raises(MismatchApiVersionError) as caught:
        executor.execute_command("/x", "GET")

    assert caught.value.server_api_version == bad_version
    assert caught.value.min_supported_version == SDK_API_VERSION
    assert caught.value.max_supported_version == "0.2.0"
    assert executor.api_version == bad_version


def test_rejects_missing_version_header() -> None:
    with pytest.raises(MismatchApiVersionError) as caught:
        run(FakeHandler({"success": True}, version=None))

    assert caught.value.server_api_version is None


def test_close_closes_handler() -> None:
    handler = FakeHandler({"success": True})

    CommandExecutor(handler).close()

    assert handler.closed


def test_ping_accepts_plain_text() -> None:
    handler = FakeHandler(b"pong", version=None)

    assert CommandExecutor(handler).execute_command("/ping", "GET") is True
    assert handler.commands == [CommandInfo("GET", "/ping")]


@pytest.mark.parametrize(("status", "body"), [(500, b"pong"), (200, b'"pong"')])
def test_ping_rejects_invalid_responses(status: int, body: bytes) -> None:
    handler = FakeHandler(body, status=status)

    with pytest.raises(ProtocolError, match="expected HTTP 200 with pong"):
        CommandExecutor(handler).execute_command("/ping", "GET")
