import pytest
from fakes import FakeHandler

from py2nium import AppInfo, Py2niumDriver
from py2nium.command.types import CommandInfo
from py2nium.common.errors import ProtocolError


def test_app_info(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = {
        "packageName": "com.example.app",
        "applicationName": "Example",
        "uid": 10234,
        "activities": ["com.example.app.MainActivity"],
        "services": ["com.example.app.SyncService"],
        "unknownField": "ignored",
    }

    assert driver.app.info("com.example.app", should_dump_info=False) == AppInfo(
        "com.example.app",
        "Example",
        10234,
        ("com.example.app.MainActivity",),
        ("com.example.app.SyncService",),
    )
    assert handler.last == (
        "POST",
        "/app/info",
        {"packageName": "com.example.app", "shouldDumpInfo": False},
    )


def test_app_info_with_omitted_options(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    handler.data = {
        "packageName": "com.example.app",
        "applicationName": "Example",
        "uid": 10234,
    }

    assert driver.app.info("com.example.app") == AppInfo(
        "com.example.app", "Example", 10234
    )
    assert handler.last == ("POST", "/app/info", {"packageName": "com.example.app"})


def test_packages(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = ["com.android.settings", "com.example.app"]

    assert driver.app.packages() == ["com.android.settings", "com.example.app"]
    assert handler.last == ("GET", "/app/packages", None)


def test_packages_rejects_malformed_data(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    handler.data = ["com.android.settings", 1]

    with pytest.raises(ProtocolError):
        driver.app.packages()


def test_install(driver: Py2niumDriver, handler: FakeHandler) -> None:
    driver.app.install(
        "/sdcard/app.apk",
        reinstall=True,
        allow_downgrade=False,
        user_id=0,
        grant_permissions=True,
    )
    assert handler.commands == [
        CommandInfo(
            "POST",
            "/app/install",
            {
                "apkPath": "/sdcard/app.apk",
                "reinstall": True,
                "allowDowngrade": False,
                "userId": 0,
                "grantPermissions": True,
            },
            timeout_s=300.0,
        )
    ]


def test_install_omits_unset_options(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    driver.app.install("/sdcard/app.xapk", timeout_s=60)
    driver.app.install("/sdcard/App.APK", timeout_s=60)

    assert handler.commands == [
        CommandInfo(
            "POST", "/app/install", {"apkPath": "/sdcard/app.xapk"}, timeout_s=60
        ),
        CommandInfo(
            "POST", "/app/install", {"apkPath": "/sdcard/App.APK"}, timeout_s=60
        ),
    ]


@pytest.mark.parametrize(("path", "user_id"), [("app.zip", None), ("app.apk", -1)])
def test_install_rejects_invalid_input(
    driver: Py2niumDriver, handler: FakeHandler, path: str, user_id: int | None
) -> None:
    with pytest.raises(ValueError):
        driver.app.install(path, user_id=user_id)

    assert handler.commands == []
