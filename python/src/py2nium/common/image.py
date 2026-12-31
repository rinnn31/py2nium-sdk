from dataclasses import dataclass
from enum import StrEnum
from math import isfinite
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
        """Queue conversion to grayscale.

        Returns:
            A new preprocessing sequence with the conversion appended.
        """
        return self._add("gray")

    def blur(self, kernel_size: int = 5, sigma_x: float = 0.0) -> "ImagePreprocessing":
        """Queue a Gaussian blur.

        Args:
            kernel_size: Width and height of the square kernel in pixels.
            sigma_x: Horizontal Gaussian standard deviation; zero lets OpenCV infer it.

        Returns:
            A new preprocessing sequence with the blur appended.

        Raises:
            ValueError: sigma_x is not finite.
        """
        if not isfinite(sigma_x):
            raise ValueError("sigma_x must be finite")
        return self._add(f"blur:{kernel_size},{sigma_x}")

    def scale(self, fx: float, fy: float) -> "ImagePreprocessing":
        """Queue image resizing by scale factors.

        Args:
            fx: Horizontal scale factor.
            fy: Vertical scale factor.

        Returns:
            A new preprocessing sequence with resizing appended.

        Raises:
            ValueError: fx or fy is not finite.
        """
        if not isfinite(fx) or not isfinite(fy):
            raise ValueError("scale factors must be finite")
        return self._add(f"scale:{fx},{fy}")

    def rotate(self, angle: float) -> "ImagePreprocessing":
        """Queue image rotation.

        Args:
            angle: Rotation angle in degrees.

        Returns:
            A new preprocessing sequence with rotation appended.

        Raises:
            ValueError: angle is not finite.
        """
        if not isfinite(angle):
            raise ValueError("angle must be finite")
        return self._add(f"rotate:{angle}")

    def flip(self, flip_code: int = 0) -> "ImagePreprocessing":
        """Queue an image flip.

        Args:
            flip_code: OpenCV flip code: zero for vertical, positive for horizontal,
                or negative for both axes.

        Returns:
            A new preprocessing sequence with the flip appended.
        """
        return self._add(f"flip:{flip_code}")

    def crop(self, x: int, y: int, width: int, height: int) -> "ImagePreprocessing":
        """Queue cropping to a rectangle in the current image.

        Args:
            x: Horizontal position of the crop's top-left corner in pixels.
            y: Vertical position of the crop's top-left corner in pixels.
            width: Crop width in pixels.
            height: Crop height in pixels.

        Returns:
            A new preprocessing sequence with the crop appended.
        """
        return self._add(f"crop:{x},{y},{width},{height}")


@dataclass(frozen=True, slots=True)
class MatchImageResult:
    """Server-reported image match rectangle and optional Android template path."""

    x: int
    y: int
    width: int
    height: int
    image_path: str | None = None

    @classmethod
    def from_json(cls, data: object) -> Self:
        """Parse one image match from a decoded JSON object.

        Args:
            data: Match object containing pixel coordinates and dimensions and,
                optionally, the template path on the Android device.

        Returns:
            The parsed match, with the template path set to None if omitted.

        Raises:
            ProtocolError: The object or a required field is missing or invalid.
        """
        if not isinstance(data, dict):
            raise ProtocolError("match result must be a JSON object")
        return cls(
            x=require(data, "x", int),
            y=require(data, "y", int),
            width=require(data, "width", int),
            height=require(data, "height", int),
            image_path=optional(data, "imagePath", str),
        )
