import base64
import binascii
from collections.abc import Sequence

from py2nium.command import routes
from py2nium.common.android import Rect
from py2nium.common.errors import ProtocolError
from py2nium.common.image import ImageFormat, ImagePreprocessing, MatchImageResult
from py2nium.driver.executor import CommandExecutor


class ScreenVision:
    """Screenshots and template matching. All paths are on the Android device."""

    def __init__(self, executor: CommandExecutor) -> None:
        self._executor = executor

    def take_screenshot(
        self,
        *,
        image_format: ImageFormat | None = None,
        quality: int | None = None,
        scale: float | None = None,
        crop: Rect | None = None,
        display_id: int | None = None,
    ) -> bytes:
        options = _capture_options(image_format, quality, scale, crop, display_id)
        data = self._send(routes.SCREENSHOT, options)
        if not isinstance(data, str):
            raise ProtocolError("expected a Base64 image")
        try:
            return base64.b64decode(data, validate=True)
        except binascii.Error as exc:
            raise ProtocolError("invalid Base64 image") from exc

    def save_screenshot(
        self,
        path: str,
        *,
        image_format: ImageFormat | None = None,
        quality: int | None = None,
        scale: float | None = None,
        crop: Rect | None = None,
        display_id: int | None = None,
    ) -> None:
        if not path:
            raise ValueError("path cannot be empty")
        options = _capture_options(image_format, quality, scale, crop, display_id)
        self._send(routes.SCREENSHOT, {**options, "savePath": path})

    def find_image(
        self,
        template: str | bytes,
        *,
        threshold: float = 0.8,
        first_only: bool = True,
        screen_processing: ImagePreprocessing | None = None,
        template_processing: ImagePreprocessing | None = None,
        display_id: int = 0,
    ) -> list[MatchImageResult]:
        """template is a path on the device (str) or image bytes from this machine."""
        if not template:
            raise ValueError("template cannot be empty")
        data = _match_options(
            threshold, screen_processing, template_processing, display_id
        )
        data["findFirstMatchOnly"] = first_only
        if isinstance(template, bytes):
            data["encodedImage"] = base64.b64encode(template).decode("ascii")
        else:
            data["imagePath"] = template

        matches = self._send(routes.MATCH_IMAGE, data)
        if not isinstance(matches, list):
            raise ProtocolError("expected a list of matches")
        return [MatchImageResult.from_json(item) for item in matches]

    def find_first_image(
        self,
        templates: str | Sequence[str],
        *,
        threshold: float = 0.8,
        screen_processing: ImagePreprocessing | None = None,
        template_processing: ImagePreprocessing | None = None,
        display_id: int = 0,
    ) -> MatchImageResult | None:
        """templates is a folder (str) or a list of image paths, all on the device."""
        if not templates:
            raise ValueError("templates cannot be empty")
        data = _match_options(
            threshold, screen_processing, template_processing, display_id
        )
        if isinstance(templates, str):
            data["imageFolder"] = templates
        else:
            data["imagePaths"] = list(templates)

        match = self._send(routes.MATCH_LIST_IMAGES, data)
        return None if match is None else MatchImageResult.from_json(match)

    def _send(self, route: routes.Route, data: dict[str, object]) -> object:
        return self._executor.execute_command(route.get_path(), route.method, data)


def _capture_options(
    image_format: ImageFormat | None,
    quality: int | None,
    scale: float | None,
    crop: Rect | None,
    display_id: int | None,
) -> dict[str, object]:
    if quality is not None and not 0 <= quality <= 100:
        raise ValueError("quality must be between 0 and 100")
    if scale is not None and scale <= 0:
        raise ValueError("scale must be greater than 0")
    options = {
        "format": image_format,
        "quality": quality,
        "scale": scale,
        "cropArea": None if crop is None else list(crop),  # left, top, right, bottom
        "displayId": display_id,
    }
    return {key: value for key, value in options.items() if value is not None}


def _match_options(
    threshold: float,
    screen_processing: ImagePreprocessing | None,
    template_processing: ImagePreprocessing | None,
    display_id: int,
) -> dict[str, object]:
    if not 0.0 <= threshold <= 1.0:
        raise ValueError("threshold must be between 0 and 1")
    data: dict[str, object] = {"threshold": threshold, "captureDisplayId": display_id}
    if screen_processing is not None:
        data["screenCvProcessingCodes"] = list(screen_processing.codes)
    if template_processing is not None:
        data["templateCvProcessingCodes"] = list(template_processing.codes)
    return data
