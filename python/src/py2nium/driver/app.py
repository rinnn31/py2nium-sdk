from dataclasses import dataclass
from math import isfinite
from typing import Self

from py2nium.command import routes
from py2nium.command.types import optional, require
from py2nium.common.errors import ProtocolError
from py2nium.driver.executor import CommandExecutor


@dataclass(frozen=True, slots=True)
class AppInfo:
    """Installed Android app metadata."""

    package_name: str
    application_name: str
    uid: int
    activities: tuple[str, ...] | None = None
    services: tuple[str, ...] | None = None
    dump_info: str | None = None

    @classmethod
    def from_json(cls, data: object) -> Self:
        """Parse installed app metadata from a decoded JSON response.

        Args:
            data: Decoded application info object, without the response envelope.

        Returns:
            App metadata; optional activity, service, and dump fields may be None.

        Raises:
            ProtocolError: A required field is missing or a field has the wrong type.
        """
        if not isinstance(data, dict):
            raise ProtocolError("expected an application info object")
        activities = optional(data, "activities", list)
        services = optional(data, "services", list)
        return cls(
            package_name=require(data, "packageName", str),
            application_name=require(data, "applicationName", str),
            uid=require(data, "uid", int),
            activities=tuple(_strings(activities, "activities"))
            if activities is not None
            else None,
            services=tuple(_strings(services, "services"))
            if services is not None
            else None,
            dump_info=optional(data, "dumpInfo", str),
        )


class AppManager:
    """Inspect and install Android applications."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor

    def info(
        self, package_name: str, *, should_dump_info: bool | None = None
    ) -> AppInfo:
        """Get metadata for an installed package.

        Args:
            package_name: Android package name.
            should_dump_info: Request a diagnostic dump; None uses the server default.

        Returns:
            Installed app metadata.

        Raises:
            InvalidInputError: The server rejected the package name or could not find it.
            Py2niumError: The request otherwise failed or returned invalid app data.
        """
        data: dict[str, object] = {"packageName": package_name}
        if should_dump_info is not None:
            data["shouldDumpInfo"] = should_dump_info
        route = routes.APP_INFO
        return AppInfo.from_json(
            self._executor.execute_command(route.get_path(), route.method, data)
        )

    def packages(self) -> list[str]:
        """List packages installed on the Android device.

        Returns:
            A list of Android package names.

        Raises:
            Py2niumError: The request failed or did not return a list of strings.
        """
        route = routes.APP_PACKAGES
        return _strings(
            self._executor.execute_command(route.get_path(), route.method), "packages"
        )

    def install(
        self,
        apk_path: str,
        *,
        reinstall: bool | None = None,
        allow_downgrade: bool | None = None,
        user_id: int | None = None,
        grant_permissions: bool | None = None,
        timeout_s: float = 300.0,
    ) -> None:
        """Install an APK or XAPK from a path on the Android device.

        Installation flags and the user ID use server defaults when omitted.

        Args:
            apk_path: Path on the Android device ending in .apk or .xapk.
            reinstall: Allow replacing an installed app while keeping its data.
            allow_downgrade: Allow installing a lower version.
            user_id: Non-negative Android user ID to install for.
            grant_permissions: Request automatic granting of runtime permissions.
            timeout_s: Finite, positive transport timeout in seconds.

        Returns:
            None.

        Raises:
            ValueError: The file extension, user ID, or timeout is invalid.
            Py2niumError: The installation request failed.
        """
        if not apk_path.lower().endswith((".apk", ".xapk")):
            raise ValueError("apk_path must end in .apk or .xapk")
        if user_id is not None and user_id < 0:
            raise ValueError("user_id must be non-negative")
        if not isfinite(timeout_s) or timeout_s <= 0:
            raise ValueError("timeout_s must be finite and positive")
        options = {
            "reinstall": reinstall,
            "allowDowngrade": allow_downgrade,
            "userId": user_id,
            "grantPermissions": grant_permissions,
        }
        data: dict[str, object] = {"apkPath": apk_path}
        data.update({key: value for key, value in options.items() if value is not None})
        route = routes.APP_INSTALL
        self._executor.execute_command(
            route.get_path(), route.method, data, timeout_s=timeout_s
        )


def _strings(data: object, name: str) -> list[str]:
    if not isinstance(data, list):
        raise ProtocolError(f"expected a list of strings for {name}")
    strings: list[str] = []
    for item in data:
        if not isinstance(item, str):
            raise ProtocolError(f"expected a list of strings for {name}")
        strings.append(item)
    return strings
