import pytest

from py2nium.command.routes import Route


def test_path_without_parameters() -> None:
    assert Route("GET", "/device/info").get_path() == "/device/info"


def test_path_fills_parameters_in_order() -> None:
    route = Route("GET", "/elements/:element/attribute/:attribute")

    assert route.get_path("abc", "text") == "/elements/abc/attribute/text"


def test_path_encodes_parameters() -> None:
    route = Route("GET", "/elements/:element/refresh")

    assert route.get_path("a/b c") == "/elements/a%2Fb%20c/refresh"
    assert route.get_path(".") == "/elements/%2E/refresh"
    assert route.get_path("..") == "/elements/%2E%2E/refresh"


@pytest.mark.parametrize("params", [(), ("a", "b")])
def test_path_rejects_wrong_parameter_count(params: tuple[str, ...]) -> None:
    with pytest.raises(ValueError):
        Route("GET", "/elements/:element/refresh").get_path(*params)
