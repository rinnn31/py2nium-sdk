from enum import StrEnum

from py2nium.command import routes
from py2nium.common.errors import ProtocolError
from py2nium.driver.executor import CommandExecutor


class NetworkType(StrEnum):
    WIFI = "wifi"
    MOBILE_DATA = "mobile_data"
    AIRPLANE = "airplane"


class NetworkManager:
    """Query or change network settings on the Android device."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor

    def is_wifi_enabled(self) -> bool:
        """Query the device's Wi-Fi setting.

        Returns:
            True if Wi-Fi is enabled, regardless of connection status.

        Raises:
            Py2niumError: The query failed or did not return a boolean.
        """
        return self._query(NetworkType.WIFI)

    def is_mobile_data_enabled(self) -> bool:
        """Query the device's mobile data setting.

        Returns:
            True if mobile data is enabled; otherwise False.

        Raises:
            Py2niumError: The query failed or did not return a boolean.
        """
        return self._query(NetworkType.MOBILE_DATA)

    def is_airplane_mode_enabled(self) -> bool:
        """Query the device's airplane mode setting.

        Returns:
            True if airplane mode is enabled; otherwise False.

        Raises:
            Py2niumError: The query failed or did not return a boolean.
        """
        return self._query(NetworkType.AIRPLANE)

    def set_wifi_enabled(self, enabled: bool) -> bool:
        """Enable or disable Wi-Fi on the Android device.

        Args:
            enabled: True to enable Wi-Fi, False to disable it.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            Py2niumError: The network request failed.
        """
        return self._set(NetworkType.WIFI, enabled)

    def set_mobile_data_enabled(self, enabled: bool) -> bool:
        """Change mobile data. The server needs MODIFY_PHONE_STATE or root.

        Args:
            enabled: True to enable mobile data, False to disable it.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            Py2niumError: The network request failed.
        """
        return self._set(NetworkType.MOBILE_DATA, enabled)

    def set_airplane_mode_enabled(self, enabled: bool) -> bool:
        """Change airplane mode. The server needs WRITE_SECURE_SETTINGS or root.

        Args:
            enabled: True to enable airplane mode, False to disable it.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            Py2niumError: The network request failed.
        """
        return self._set(NetworkType.AIRPLANE, enabled)

    def connect_wifi(self, ssid: str, password: str | None = None) -> bool:
        """Enable Wi-Fi and request a connection to a specific network.

        Args:
            ssid: Non-empty name of the Wi-Fi network.
            password: Network password, or None to omit the password.

        Returns:
            True if the server reports success; otherwise False.

        Raises:
            ValueError: The network name is empty.
            Py2niumError: The network request failed.
        """
        if not ssid:
            raise ValueError("ssid cannot be empty")
        extra = {"wifiSsid": ssid}
        if password is not None:
            extra["wifiPassword"] = password
        return self._set(NetworkType.WIFI, True, extra)

    def _query(self, network: NetworkType) -> bool:
        data = self._send({"networkType": network, "action": "query"})
        if not isinstance(data, bool):
            raise ProtocolError("expected a boolean")
        return data

    def _set(
        self, network: NetworkType, enabled: bool, extra: dict[str, str] | None = None
    ) -> bool:
        data = {
            "networkType": network,
            "action": "set",
            "enabled": enabled,
            **(extra or {}),
        }
        return self._send(data) is True

    def _send(self, data: dict[str, object]) -> object:
        route = routes.NETWORK
        return self._executor.execute_command(route.get_path(), route.method, data)
