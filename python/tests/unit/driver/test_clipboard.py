import pytest
from fakes import FakeHandler

from py2nium.common.errors import ProtocolError
from py2nium.driver.clipboard import (
    ClipboardContent,
    ClipboardDataType,
    ClipboardManager,
)
from py2nium.driver.executor import CommandExecutor


@pytest.fixture
def clipboard(handler: FakeHandler) -> ClipboardManager:
    return ClipboardManager(CommandExecutor(handler))


@pytest.mark.parametrize(
    ("data_type", "value"),
    [
        (ClipboardDataType.PLAIN_TEXT, "hello"),
        (ClipboardDataType.URI, "content://com.example.provider/item/1"),
    ],
)
def test_get_returns_content(
    clipboard: ClipboardManager, handler: FakeHandler, data_type: str, value: str
) -> None:
    handler.data = {"dataType": data_type, "data": value}

    assert clipboard.get() == ClipboardContent(data_type, value)
    assert handler.last == ("GET", "/device/clipboard/get", None)


def test_get_returns_none_when_empty(
    clipboard: ClipboardManager, handler: FakeHandler
) -> None:
    handler.data = None

    assert clipboard.get() is None


@pytest.mark.parametrize(
    "data",
    [
        "hello",
        [],
        {},
        {"data": "x"},
        {"dataType": "URI"},
        {"dataType": "URI", "data": 1},
    ],
)
def test_get_rejects_malformed_data(
    clipboard: ClipboardManager, handler: FakeHandler, data: object
) -> None:
    handler.data = data

    with pytest.raises(ProtocolError):
        clipboard.get()


def test_set_text(clipboard: ClipboardManager, handler: FakeHandler) -> None:
    handler.data = True

    assert clipboard.set_text("hello") is True
    assert handler.last == (
        "POST",
        "/device/clipboard/set",
        {"dataType": "PLAIN_TEXT", "data": "hello"},
    )


def test_set_uri(clipboard: ClipboardManager, handler: FakeHandler) -> None:
    handler.data = True

    assert clipboard.set_uri("content://a/1") is True
    assert handler.last == (
        "POST",
        "/device/clipboard/set",
        {"dataType": "URI", "data": "content://a/1"},
    )


def test_set_reports_failure(clipboard: ClipboardManager, handler: FakeHandler) -> None:
    handler.data = False

    assert clipboard.set_text("hello") is False


@pytest.mark.parametrize("method", ["set_text", "set_uri"])
def test_set_rejects_empty_value(
    clipboard: ClipboardManager, handler: FakeHandler, method: str
) -> None:
    with pytest.raises(ValueError):
        getattr(clipboard, method)("")

    assert handler.commands == []


def test_clear(clipboard: ClipboardManager, handler: FakeHandler) -> None:
    clipboard.clear()

    assert handler.last == ("POST", "/device/clipboard/clear", None)


def test_clipboard_content_repr_redacts_data() -> None:
    item = ClipboardContent(ClipboardDataType.PLAIN_TEXT, "top-secret-token")

    assert "top-secret-token" not in repr(item)
    assert item.data == "top-secret-token"
