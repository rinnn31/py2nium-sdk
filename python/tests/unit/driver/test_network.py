from collections.abc import Callable

import pytest
from fakes import FakeHandler

from py2nium.common.errors import ProtocolError
from py2nium.driver.executor import CommandExecutor
from py2nium.driver.network import NetworkManager

Call = Callable[[NetworkManager], bool]


@pytest.fixture
def network(handler: FakeHandler) -> NetworkManager:
    return NetworkManager(CommandExecutor(handler))


@pytest.mark.parametrize(
    ("call", "network_type"),
    [
        (lambda n: n.is_wifi_enabled(), "wifi"),
        (lambda n: n.is_mobile_data_enabled(), "mobile_data"),
        (lambda n: n.is_airplane_mode_enabled(), "airplane"),
    ],
)
@pytest.mark.parametrize("state", [True, False])
def test_query(
    network: NetworkManager,
    handler: FakeHandler,
    call: Call,
    network_type: str,
    state: bool,
) -> None:
    handler.data = state

    assert call(network) is state
    assert handler.last == (
        "POST",
        "/device/network",
        {"networkType": network_type, "action": "query"},
    )


@pytest.mark.parametrize("data", [None, "true", 1])
def test_query_rejects_non_boolean(
    network: NetworkManager, handler: FakeHandler, data: object
) -> None:
    handler.data = data

    with pytest.raises(ProtocolError):
        network.is_wifi_enabled()


@pytest.mark.parametrize(
    ("call", "network_type", "enabled"),
    [
        (lambda n: n.set_wifi_enabled(True), "wifi", True),
        (lambda n: n.set_mobile_data_enabled(False), "mobile_data", False),
        (lambda n: n.set_airplane_mode_enabled(True), "airplane", True),
    ],
)
def test_set(
    network: NetworkManager,
    handler: FakeHandler,
    call: Call,
    network_type: str,
    enabled: bool,
) -> None:
    handler.data = True

    assert call(network) is True
    assert handler.last == (
        "POST",
        "/device/network",
        {"networkType": network_type, "action": "set", "enabled": enabled},
    )


def test_set_reports_failure(network: NetworkManager, handler: FakeHandler) -> None:
    handler.data = False

    assert network.set_wifi_enabled(True) is False


@pytest.mark.parametrize(
    ("password", "extra"),
    [
        ("secret", {"wifiPassword": "secret"}),
        ("", {"wifiPassword": ""}),
        (None, {}),
    ],
)
def test_connect_wifi(
    network: NetworkManager,
    handler: FakeHandler,
    password: str | None,
    extra: dict[str, str],
) -> None:
    handler.data = True

    assert network.connect_wifi("home", password) is True
    assert handler.last[2] == {
        "networkType": "wifi",
        "action": "set",
        "enabled": True,
        "wifiSsid": "home",
        **extra,
    }


def test_connect_wifi_rejects_empty_ssid(
    network: NetworkManager, handler: FakeHandler
) -> None:
    with pytest.raises(ValueError):
        network.connect_wifi("")

    assert handler.commands == []
