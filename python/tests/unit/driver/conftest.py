import pytest
from fakes import DEVICE_INFO, FakeHandler

from py2nium.driver.driver import Py2niumDriver
from py2nium.driver.element import AndroidElement
from py2nium.driver.executor import CommandExecutor


@pytest.fixture
def handler() -> FakeHandler:
    return FakeHandler()


@pytest.fixture
def element(handler: FakeHandler) -> AndroidElement:
    return AndroidElement("e1", CommandExecutor(handler))


@pytest.fixture
def driver(handler: FakeHandler) -> Py2niumDriver:
    handler.data = DEVICE_INFO
    driver = Py2niumDriver(handler=handler)
    handler.commands.clear()
    handler.data = None
    return driver
