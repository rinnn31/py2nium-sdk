from dataclasses import dataclass
from typing import Self

SDK_API_VERSION = "0.1.0-beta.1"


@dataclass(frozen=True)
class SemVer:
    """Parsed Semantic Versioning 2.0.0 version."""

    major: int
    minor: int
    patch: int
    prerelease: tuple[str, ...] = ()
    build: tuple[str, ...] = ()

    @classmethod
    def parse(cls, raw: str) -> Self:
        """Parse a strict SemVer 2.0.0 string."""
        if not raw:
            raise ValueError("empty version string")

        version_and_pre, plus, build_part = raw.partition("+")
        build: tuple[str, ...] = ()
        if plus:
            if not build_part:
                raise ValueError("empty build metadata")
            build = tuple(build_part.split("."))
            for ident in build:
                if not _is_ident(ident):
                    raise ValueError(f"invalid build metadata identifier: {ident!r}")

        core_part, dash, pre_part = version_and_pre.partition("-")
        prerelease: tuple[str, ...] = ()
        if dash:
            if not pre_part:
                raise ValueError("empty pre-release")
            prerelease = tuple(pre_part.split("."))
            for ident in prerelease:
                if not _is_ident(ident):
                    raise ValueError(f"invalid pre-release identifier: {ident!r}")
                if _is_ascii_digits(ident) and len(ident) > 1 and ident[0] == "0":
                    raise ValueError(
                        f"leading zero in numeric pre-release identifier: {ident!r}"
                    )

        parts = core_part.split(".")
        if len(parts) != 3:
            raise ValueError("version core must have major.minor.patch")

        major = _parse_numeric_id(parts[0])
        minor = _parse_numeric_id(parts[1])
        patch = _parse_numeric_id(parts[2])
        return cls(major, minor, patch, prerelease, build)

    @property
    def core(self) -> tuple[int, int, int]:
        return (self.major, self.minor, self.patch)

    def upper_bound(self) -> "SemVer":
        """Return the exclusive upper bound for a SemVer caret (^) range."""
        if self.major > 0:
            return SemVer(self.major + 1, 0, 0)
        if self.minor > 0:
            return SemVer(0, self.minor + 1, 0)
        return SemVer(0, 0, self.patch + 1)

    def without_build(self) -> str:
        base = f"{self.major}.{self.minor}.{self.patch}"
        if self.prerelease:
            return f"{base}-{'.'.join(self.prerelease)}"
        return base

    def __str__(self) -> str:
        base = self.without_build()
        if self.build:
            return f"{base}+{'.'.join(self.build)}"
        return base


def _is_ascii_digits(value: str) -> bool:
    return bool(value) and all("0" <= ch <= "9" for ch in value)


def _is_ident(value: str) -> bool:
    return bool(value) and all(
        ("0" <= ch <= "9") or ("A" <= ch <= "Z") or ("a" <= ch <= "z") or ch == "-"
        for ch in value
    )


def _parse_numeric_id(value: str) -> int:
    if not _is_ascii_digits(value):
        raise ValueError(f"invalid numeric version component: {value!r}")
    if len(value) > 1 and value[0] == "0":
        raise ValueError(f"leading zero in version component: {value!r}")
    return int(value)


def compare_precedence(left: SemVer, right: SemVer) -> int:
    """Compare SemVer 2.0.0 precedence (ignoring build metadata).

    Returns -1 if left < right, 0 if equal precedence, 1 if left > right.
    """
    if left.core != right.core:
        return -1 if left.core < right.core else 1
    if not left.prerelease and not right.prerelease:
        return 0
    if not left.prerelease:
        return 1
    if not right.prerelease:
        return -1

    for lhs, rhs in zip(left.prerelease, right.prerelease):
        lhs_num = _is_ascii_digits(lhs)
        rhs_num = _is_ascii_digits(rhs)
        if lhs_num and rhs_num:
            li, ri = int(lhs), int(rhs)
            if li != ri:
                return -1 if li < ri else 1
        elif lhs_num != rhs_num:
            return -1 if lhs_num else 1
        elif lhs != rhs:
            return -1 if lhs < rhs else 1

    if len(left.prerelease) != len(right.prerelease):
        return -1 if len(left.prerelease) < len(right.prerelease) else 1
    return 0


def is_compatible(server: SemVer, sdk: SemVer) -> bool:
    """Check whether `server` satisfies the SemVer caret (^) range of `sdk`."""
    if compare_precedence(server, sdk) < 0:
        return False
    if server.core >= sdk.upper_bound().core:
        return False
    return not (server.prerelease and (not sdk.prerelease or server.core != sdk.core))


def is_support(server_version: str | None) -> bool:
    """Return True when `server_version` is valid SemVer 2.0.0 compatible with the SDK."""
    if server_version is None:
        return False
    try:
        server = SemVer.parse(server_version)
    except ValueError:
        return False
    sdk = SemVer.parse(SDK_API_VERSION)
    return is_compatible(server, sdk)


def get_support_version_range() -> tuple[str, str]:
    """Return (lower, upper). The lower bound is inclusive; the upper bound is exclusive."""
    sdk = SemVer.parse(SDK_API_VERSION)
    return sdk.without_build(), str(sdk.upper_bound())
