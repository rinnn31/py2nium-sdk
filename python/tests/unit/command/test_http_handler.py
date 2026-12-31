from unittest.mock import MagicMock

import pytest
import requests

from py2nium.command.http_handler import DEFAULT_HANDLE_TIMEOUT, HttpHandler
from py2nium.command.types import CommandInfo
from py2nium.common.errors import TransportError

BASE_URL = "http://127.0.0.1:8080/py2nium"


@pytest.fixture
def session(monkeypatch: pytest.MonkeyPatch) -> MagicMock:
    fake = MagicMock(spec=requests.Session)
    fake.request.return_value = MagicMock(
        status_code=200, headers={"X-Api-Version": "1.0.0"}, content=b"{}"
    )
    monkeypatch.setattr(requests, "Session", lambda: fake)
    return fake


def test_get_sends_data_as_query(session: MagicMock) -> None:
    command = CommandInfo("GET", "/device/global_action", {"action": 1})

    HttpHandler(BASE_URL).handle(command)

    session.request.assert_called_once_with(
        method="GET",
        url=BASE_URL + "/device/global_action",
        params={"action": 1},
        json=None,
        timeout=DEFAULT_HANDLE_TIMEOUT,
    )


def test_post_sends_data_as_json(session: MagicMock) -> None:
    command = CommandInfo("POST", "/device/key", {"keyCode": 4})

    HttpHandler(BASE_URL).handle(command, timeout=60)

    session.request.assert_called_once_with(
        method="POST",
        url=BASE_URL + "/device/key",
        params=None,
        json={"keyCode": 4},
        timeout=60,
    )


def test_returns_raw_response_even_on_error_status(session: MagicMock) -> None:
    session.request.return_value.status_code = 500

    response = HttpHandler(BASE_URL).handle(CommandInfo("GET", "/x"))

    assert response.status == 500
    assert response.headers == {"x-api-version": "1.0.0"}
    assert response.body == b"{}"


def test_uses_command_timeout(session: MagicMock) -> None:
    command = CommandInfo(
        "POST", "/device/event/wait", {"eventId": 32, "timeout": 5000}, 10.0
    )

    HttpHandler(BASE_URL).handle(command)

    assert session.request.call_args.kwargs["timeout"] == 10.0


@pytest.mark.parametrize("error", [requests.Timeout, requests.ConnectionError])
def test_wraps_requests_errors(session: MagicMock, error: type[Exception]) -> None:
    session.request.side_effect = error

    with pytest.raises(TransportError) as caught:
        HttpHandler(BASE_URL).handle(CommandInfo("GET", "/x"))

    assert isinstance(caught.value.__cause__, error)


def test_close_closes_session(session: MagicMock) -> None:
    HttpHandler(BASE_URL).close()

    session.close.assert_called_once_with()


def test_strips_trailing_slash_and_uses_default_timeout(session: MagicMock) -> None:
    HttpHandler(BASE_URL + "/", timeout=15.0).handle(CommandInfo("GET", "/ping"))

    session.request.assert_called_once_with(
        method="GET",
        url=BASE_URL + "/ping",
        params=None,
        json=None,
        timeout=15.0,
    )


@pytest.mark.parametrize("bad_timeout", [0, -1, float("nan"), float("inf")])
def test_rejects_invalid_default_timeout(bad_timeout: float) -> None:
    with pytest.raises(ValueError):
        HttpHandler(BASE_URL, timeout=bad_timeout)
