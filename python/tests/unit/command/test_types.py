import pytest

from py2nium.command.types import CommandInfo, optional, require
from py2nium.common.errors import ProtocolError


def test_require_returns_value() -> None:
    assert require({"sdk": 34}, "sdk", int) == 34


@pytest.mark.parametrize("data", [{}, {"sdk": None}, {"sdk": "34"}, {"sdk": True}])
def test_require_rejects_missing_or_wrong_type(data: dict[str, object]) -> None:
    with pytest.raises(ProtocolError):
        require(data, "sdk", int)


@pytest.mark.parametrize("data", [{}, {"name": None}])
def test_optional_allows_missing_or_null(data: dict[str, object]) -> None:
    assert optional(data, "name", str) is None


def test_optional_rejects_wrong_type() -> None:
    with pytest.raises(ProtocolError):
        optional({"name": 1}, "name", str)


def test_command_data_defaults_to_none() -> None:
    assert CommandInfo("GET", "/ping").data is None
