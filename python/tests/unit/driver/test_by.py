from collections.abc import Callable

import pytest

from py2nium.driver.by import By, SelectorRule, Strategy


def test_xpath_omits_unset_options() -> None:
    assert By.xpath("//a").to_json() == {
        "locator": "xpath",
        "value": "//a",
        "findInvisibleElement": False,
    }


def test_selector_with_all_options() -> None:
    by = By.selector(
        SelectorRule("text", "Log", Strategy.STARTS_WITH),
        match_any=True,
        timeout_s=5,
        find_invisible=True,
    )

    assert by.to_json() == {
        "locator": "selector",
        "value": [{"attribute": "text", "value": "Log", "strategy": "starts-with"}],
        "selectorMatchType": "match_any",
        "timeout": 5,
        "findInvisibleElement": True,
    }


@pytest.mark.parametrize(
    ("factory", "attribute"),
    [
        (By.class_name, "class"),
        (By.resource_id, "resource-id"),
        (By.text, "text"),
        (By.content_desc, "content-desc"),
        (By.package_name, "package"),
    ],
)
def test_attribute_shortcuts(factory: Callable[[str], By], attribute: str) -> None:
    assert factory("v").value == (SelectorRule(attribute, "v"),)


@pytest.mark.parametrize(
    "build", [lambda: By.xpath(""), lambda: By.text(""), By.selector]
)
def test_rejects_empty_value(build: Callable[[], By]) -> None:
    with pytest.raises(ValueError):
        build()


@pytest.mark.parametrize("timeout_s", [-1, 60001])
def test_rejects_timeout_out_of_range(timeout_s: int) -> None:
    with pytest.raises(ValueError):
        By.xpath("//a", timeout_s=timeout_s)
