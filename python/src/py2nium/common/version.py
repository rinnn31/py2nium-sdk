SDK_API_VERSION = (1, 0)


def is_support(server_version: str | None) -> bool:
    if server_version is None:
        return False
    try:
        major, minor = (int(part) for part in server_version.split(".")[:2])
    except ValueError:
        return False

    lower = SDK_API_VERSION
    upper = (SDK_API_VERSION[0] + 1, 0)
    return lower <= (major, minor) < upper


def get_support_version_range() -> tuple[str, str]:
    """Return (lower, upper). The upper bound is not included."""
    major, minor = SDK_API_VERSION
    return f"{major}.{minor}", f"{major + 1}.0"
