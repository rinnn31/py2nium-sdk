from dataclasses import dataclass
from enum import StrEnum
from typing import Self

from py2nium.command.types import optional, require
from py2nium.common.errors import ProtocolError


class ImageFormat(StrEnum):
    PNG = "PNG"
    JPEG = "JPEG"
    WEBP = "WEBP"
    WEBP_LOSSY = "WEBP_LOSSY"
    WEBP_LOSSLESS = "WEBP_LOSSLESS"


@dataclass(frozen=True, slots=True)
class ImagePreprocessing:
    """OpenCV steps, applied in order. Every method returns a new instance."""

    codes: tuple[str, ...] = ()

    def _add(self, code: str) -> "ImagePreprocessing":
        return ImagePreprocessing((*self.codes, code))

    def gray(self) -> "ImagePreprocessing":
        return self._add("gray")

    def blur(self, kernel_size: int = 5, sigma_x: float = 0.0) -> "ImagePreprocessing":
        return self._add(f"blur:{kernel_size},{sigma_x}")

    def scale(self, fx: float, fy: float) -> "ImagePreprocessing":
        return self._add(f"scale:{fx},{fy}")

    def rotate(self, angle: float) -> "ImagePreprocessing":
        return self._add(f"rotate:{angle}")

    def flip(self, flip_code: int = 0) -> "ImagePreprocessing":
        return self._add(f"flip:{flip_code}")

    def crop(self, x: int, y: int, width: int, height: int) -> "ImagePreprocessing":
        return self._add(f"crop:{x},{y},{width},{height}")


@dataclass(frozen=True, slots=True)
class MatchImageResult:
    x: int
    y: int
    width: int
    height: int
    image_path: str | None = None

    @classmethod
    def from_json(cls, data: object) -> Self:
        if not isinstance(data, dict):
            raise ProtocolError("match result must be a JSON object")
        return cls(
            x=require(data, "x", int),
            y=require(data, "y", int),
            width=require(data, "width", int),
            height=require(data, "height", int),
            image_path=optional(data, "imagePath", str),
        )
