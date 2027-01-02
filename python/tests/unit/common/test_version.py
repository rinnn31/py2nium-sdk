import tomllib
from pathlib import Path

import pytest

from py2nium.common import version
from py2nium.common.version import SemVer


def test_default_sdk_version_matches_pyproject() -> None:
    pyproject_path = Path(__file__).resolve().parents[3] / "pyproject.toml"
    pyproject = tomllib.loads(pyproject_path.read_text(encoding="utf-8"))
    package_version = pyproject["project"]["version"]

    assert version.SDK_API_VERSION == "0.1.0-beta.1"
    assert package_version == "0.1.0b1"
    assert version.get_support_version_range() == ("0.1.0-beta.1", "0.2.0")


def test_parses_valid_semver_2_0_0() -> None:
    assert SemVer.parse("1.2.3-alpha.1+build.01") == SemVer(
        1, 2, 3, ("alpha", "1"), ("build", "01")
    )
    assert SemVer.parse("0.1.0+build-1") == SemVer(0, 1, 0, (), ("build-1",))
    assert SemVer.parse("1.0.0-x-y-z.--") == SemVer(1, 0, 0, ("x-y-z", "--"), ())
    assert SemVer.parse("1.0.0-0.01a") == SemVer(1, 0, 0, ("0", "01a"), ())


@pytest.mark.parametrize(
    "raw",
    [
        "",
        "1",
        "1.0",
        "1.0.0.0",
        "v1.0.0",
        "01.0.0",
        "0.01.0",
        "0.1.00",
        "0.1.0-",
        "0.1.0+",
        "0.1.0-01",
        "0.1.0-alpha..1",
        "0.1.0+build..1",
        "0.1.0+a+b",
        "0.1.0-alpha_1",
        " 0.1.0",
        "0.1.0 ",
    ],
)
def test_rejects_invalid_semver_2_0_0(raw: str) -> None:
    with pytest.raises(ValueError):
        SemVer.parse(raw)


@pytest.mark.parametrize(
    "server",
    ["0.1.0", "0.1.1", "0.1.99", "0.1.0+20270101", "0.1.2+git.01"],
)
def test_zero_minor_supported(monkeypatch: pytest.MonkeyPatch, server: str) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", "0.1.0")
    assert version.is_support(server)


@pytest.mark.parametrize(
    "server",
    [
        None,
        "",
        "0.1",
        "0.0.9",
        "0.1.0-rc.1",
        "0.1.1-alpha.1",
        "0.2.0-alpha.1",
        "0.2.0",
        "1.0.0",
    ],
)
def test_zero_minor_unsupported(
    monkeypatch: pytest.MonkeyPatch, server: str | None
) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", "0.1.0")
    assert not version.is_support(server)


def test_zero_zero_patch_caret_range(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", "0.0.1")

    assert version.get_support_version_range() == ("0.0.1", "0.0.2")
    assert version.is_support("0.0.1")
    assert version.is_support("0.0.1+meta")
    for server in ["0.0.0", "0.0.1-alpha.1", "0.0.2", "0.1.0"]:
        assert not version.is_support(server)


def test_major_caret_range(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", "1.2.0")

    assert version.get_support_version_range() == ("1.2.0", "2.0.0")
    for server in ["1.2.0", "1.2.1", "1.3.0", "1.10.5+build"]:
        assert version.is_support(server)
    for server in [
        "1.2",
        "1.1.9",
        "0.9.0",
        "1.2.0-rc.1",
        "1.3.0-alpha.1",
        "2.0.0-alpha.1",
        "2.0.0",
    ]:
        assert not version.is_support(server)


def test_prerelease_sdk_caret_range(monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(version, "SDK_API_VERSION", "0.1.0-alpha.2+build.1")

    assert version.get_support_version_range() == ("0.1.0-alpha.2", "0.2.0")
    for server in [
        "0.1.0-alpha.2",
        "0.1.0-alpha.10",
        "0.1.0-alpha.2.0",
        "0.1.0-beta",
        "0.1.0",
        "0.1.3+build",
    ]:
        assert version.is_support(server)
    for server in [
        "0.1.0-alpha.1",
        "0.1.0-alpha",
        "0.1.0-1",
        "0.1.1-alpha.1",
        "0.2.0",
    ]:
        assert not version.is_support(server)
