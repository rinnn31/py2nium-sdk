import pytest

from py2nium.common import version


@pytest.fixture(autouse=True)
def sdk_version(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", (1, 2))


@pytest.mark.parametrize("server", ["1.2", "1.3", "1.10", "1.2.7"])
def test_supported(server: str) -> None:
    assert version.is_support(server)


@pytest.mark.parametrize("server", ["1.1", "0.9", "2.0", "", "1", "abc", "1.x"])
def test_unsupported(server: str) -> None:
    assert not version.is_support(server)


def test_range_excludes_next_major() -> None:
    assert version.get_support_version_range() == ("1.2", "2.0")
