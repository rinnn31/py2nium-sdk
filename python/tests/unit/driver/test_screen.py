import base64
from collections.abc import Callable

import pytest
from fakes import FakeHandler

from py2nium.common.android import Rect
from py2nium.common.errors import ProtocolError
from py2nium.common.image import ImageFormat, ImagePreprocessing, MatchImageResult
from py2nium.driver.executor import CommandExecutor
from py2nium.driver.screen import ScreenVision

Call = Callable[[ScreenVision], object]

MATCH = {"x": 10, "y": 20, "width": 30, "height": 40}


@pytest.fixture
def vision(handler: FakeHandler) -> ScreenVision:
    return ScreenVision(CommandExecutor(handler))


def test_take_screenshot_decodes_base64(
    vision: ScreenVision, handler: FakeHandler
) -> None:
    handler.data = base64.b64encode(b"png-bytes").decode()

    assert vision.take_screenshot() == b"png-bytes"
    assert handler.last == ("POST", "/capture/take", {})


def test_take_screenshot_sends_options(
    vision: ScreenVision, handler: FakeHandler
) -> None:
    handler.data = ""

    vision.take_screenshot(
        image_format=ImageFormat.JPEG,
        quality=0,
        scale=0.5,
        crop=Rect(1, 2, 101, 202),
        display_id=0,
    )

    assert handler.last[2] == {
        "format": "JPEG",
        "quality": 0,
        "scale": 0.5,
        "cropArea": [1, 2, 101, 202],
        "displayId": 0,
    }


@pytest.mark.parametrize("data", [None, 1, "not base64!"])
def test_take_screenshot_rejects_bad_data(
    vision: ScreenVision, handler: FakeHandler, data: object
) -> None:
    handler.data = data

    with pytest.raises(ProtocolError):
        vision.take_screenshot()


def test_save_screenshot(vision: ScreenVision, handler: FakeHandler) -> None:
    vision.save_screenshot("/sdcard/a.png", quality=90)

    assert handler.last == (
        "POST",
        "/capture/take",
        {"quality": 90, "savePath": "/sdcard/a.png"},
    )


def test_find_image_by_device_path(vision: ScreenVision, handler: FakeHandler) -> None:
    handler.data = [MATCH]

    found = vision.find_image("/sdcard/btn.png")

    assert found == [MatchImageResult(10, 20, 30, 40)]
    assert handler.last == (
        "POST",
        "/capture/match",
        {
            "imagePath": "/sdcard/btn.png",
            "threshold": 0.8,
            "captureDisplayId": 0,
            "findFirstMatchOnly": True,
        },
    )


def test_find_image_by_bytes_with_processing(
    vision: ScreenVision, handler: FakeHandler
) -> None:
    handler.data = []
    steps = ImagePreprocessing().gray()

    found = vision.find_image(
        b"abc",
        threshold=0.9,
        first_only=False,
        screen_processing=steps,
        template_processing=steps.blur(3),
        display_id=1,
    )

    assert found == []
    assert handler.last[2] == {
        "encodedImage": "YWJj",
        "threshold": 0.9,
        "captureDisplayId": 1,
        "findFirstMatchOnly": False,
        "screenCvProcessingCodes": ["gray"],
        "templateCvProcessingCodes": ["gray", "blur:3,0.0"],
    }


@pytest.mark.parametrize("data", [None, {}, [1], [{"x": 1}]])
def test_find_image_rejects_bad_data(
    vision: ScreenVision, handler: FakeHandler, data: object
) -> None:
    handler.data = data

    with pytest.raises(ProtocolError):
        vision.find_image("/sdcard/btn.png")


@pytest.mark.parametrize(
    ("templates", "key", "value"),
    [
        ("/sdcard/templates", "imageFolder", "/sdcard/templates"),
        (
            ("/sdcard/a.png", "/sdcard/b.png"),
            "imagePaths",
            ["/sdcard/a.png", "/sdcard/b.png"],
        ),
    ],
)
def test_find_first_image(
    vision: ScreenVision,
    handler: FakeHandler,
    templates: str | tuple[str, ...],
    key: str,
    value: object,
) -> None:
    handler.data = {**MATCH, "imagePath": "/sdcard/a.png"}

    found = vision.find_first_image(templates)

    assert found == MatchImageResult(10, 20, 30, 40, "/sdcard/a.png")
    assert handler.last == (
        "POST",
        "/capture/match_list",
        {key: value, "threshold": 0.8, "captureDisplayId": 0},
    )


def test_find_first_image_returns_none_without_match(
    vision: ScreenVision, handler: FakeHandler
) -> None:
    handler.data = None

    assert vision.find_first_image("/sdcard/templates") is None


@pytest.mark.parametrize(
    "call",
    [
        lambda v: v.take_screenshot(quality=101),
        lambda v: v.take_screenshot(scale=0),
        lambda v: v.take_screenshot(scale=float("nan")),
        lambda v: v.take_screenshot(scale=float("inf")),
        lambda v: v.take_screenshot(display_id=-1),
        lambda v: v.save_screenshot(""),
        lambda v: v.save_screenshot("/a.png", display_id=-1),
        lambda v: v.find_image(""),
        lambda v: v.find_image(b""),
        lambda v: v.find_image("/a.png", threshold=1.1),
        lambda v: v.find_image("/a.png", threshold=float("nan")),
        lambda v: v.find_image("/a.png", display_id=-1),
        lambda v: v.find_first_image([]),
        lambda v: v.find_first_image("/a", threshold=-0.1),
        lambda v: v.find_first_image("/a", display_id=-1),
    ],
)
def test_invalid_arguments_send_nothing(
    vision: ScreenVision, handler: FakeHandler, call: Call
) -> None:
    with pytest.raises(ValueError):
        call(vision)

    assert handler.commands == []


@pytest.mark.parametrize(
    "build",
    [
        lambda: ImagePreprocessing().blur(5, float("nan")),
        lambda: ImagePreprocessing().scale(float("inf"), 1.0),
        lambda: ImagePreprocessing().scale(1.0, float("-inf")),
        lambda: ImagePreprocessing().rotate(float("nan")),
    ],
)
def test_preprocessing_rejects_non_finite_floats(
    build: Callable[[], ImagePreprocessing],
) -> None:
    with pytest.raises(ValueError):
        build()
