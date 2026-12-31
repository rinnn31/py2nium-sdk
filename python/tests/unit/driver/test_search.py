import pytest
from fakes import FakeHandler

from py2nium.common.errors import ProtocolError
from py2nium.driver.by import By
from py2nium.driver.driver import Py2niumDriver
from py2nium.driver.element import AndroidElement

BY = By.xpath("//a")


def test_driver_find_element(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = [{"elementId": "a"}]

    found = driver.find_element(BY)

    assert found is not None
    assert found.element_id == "a"
    assert handler.last == ("POST", "/elements/find_element", BY.to_json())


def test_search_sets_transport_timeout_when_locator_has_timeout(
    driver: Py2niumDriver, handler: FakeHandler
) -> None:
    handler.data = []

    driver.find_elements(By.xpath("//a", timeout_s=12))

    assert handler.commands[-1].timeout_s == 17.0


def test_driver_find_elements(driver: Py2niumDriver, handler: FakeHandler) -> None:
    handler.data = [{"elementId": "a"}, {"elementId": "b"}]

    found = driver.find_elements(BY)

    assert [item.element_id for item in found] == ["a", "b"]
    assert handler.last[1] == "/elements/find_elements"


def test_element_searches_its_descendants(
    element: AndroidElement, handler: FakeHandler
) -> None:
    handler.data = [{"elementId": "child"}]

    element.find_element(BY)
    assert handler.last[1] == "/elements/e1/find_element"

    element.find_elements(BY)
    assert handler.last[1] == "/elements/e1/find_elements"


def test_find_element_returns_none_when_empty(
    element: AndroidElement, handler: FakeHandler
) -> None:
    handler.data = []

    assert element.find_element(BY) is None


def test_find_elements_returns_empty_list(
    element: AndroidElement, handler: FakeHandler
) -> None:
    handler.data = []

    assert element.find_elements(BY) == []


@pytest.mark.parametrize("data", [None, {}, ["a"], [{}], [{"elementId": 1}]])
def test_rejects_malformed_elements(
    element: AndroidElement, handler: FakeHandler, data: object
) -> None:
    handler.data = data

    with pytest.raises(ProtocolError):
        element.find_elements(BY)
