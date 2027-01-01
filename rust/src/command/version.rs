use std::cmp::Ordering;

use crate::Error;

pub(crate) const SDK_API_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct SemVer<'a> {
    pub(crate) major: u64,
    pub(crate) minor: u64,
    pub(crate) patch: u64,
    pub(crate) prerelease: Option<&'a str>,
    pub(crate) build: Option<&'a str>,
}

impl<'a> SemVer<'a> {
    pub(crate) fn parse(raw: &'a str) -> Option<Self> {
        if raw.is_empty() {
            return None;
        }

        let (version_and_pre, build) = match raw.split_once('+') {
            Some((rest, build)) => {
                if build.is_empty() || !build.split('.').all(is_ident) {
                    return None;
                }
                (rest, Some(build))
            }
            None => (raw, None),
        };

        let (core_part, prerelease) = match version_and_pre.split_once('-') {
            Some((core, pre)) => {
                if pre.is_empty()
                    || !pre.split('.').all(|id| {
                        is_ident(id)
                            && !(is_ascii_digits(id) && id.len() > 1 && id.starts_with('0'))
                    })
                {
                    return None;
                }
                (core, Some(pre))
            }
            None => (version_and_pre, None),
        };

        let mut parts = core_part.split('.');
        let major = parse_numeric_id(parts.next()?)?;
        let minor = parse_numeric_id(parts.next()?)?;
        let patch = parse_numeric_id(parts.next()?)?;
        if parts.next().is_some() {
            return None;
        }

        Some(Self {
            major,
            minor,
            patch,
            prerelease,
            build,
        })
    }

    pub(crate) fn core(self) -> (u64, u64, u64) {
        (self.major, self.minor, self.patch)
    }

    pub(crate) fn cmp_precedence(self, other: Self) -> Ordering {
        self.core()
            .cmp(&other.core())
            .then_with(|| match (self.prerelease, other.prerelease) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(lhs), Some(rhs)) => compare_prerelease(lhs, rhs),
            })
    }

    pub(crate) fn upper_bound_core(self) -> Option<(u64, u64, u64)> {
        if self.major > 0 {
            Some((self.major.checked_add(1)?, 0, 0))
        } else if self.minor > 0 {
            Some((0, self.minor.checked_add(1)?, 0))
        } else {
            Some((0, 0, self.patch.checked_add(1)?))
        }
    }

    pub(crate) fn without_build(self) -> String {
        match self.prerelease {
            Some(pre) => format!("{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }

    pub(crate) fn is_compatible_with(self, sdk: Self) -> bool {
        if self.cmp_precedence(sdk).is_lt() {
            return false;
        }
        let Some(upper) = sdk.upper_bound_core() else {
            return false;
        };
        if self.core() >= upper {
            return false;
        }
        if self.prerelease.is_some() && (sdk.prerelease.is_none() || self.core() != sdk.core()) {
            return false;
        }
        true
    }
}

pub(crate) fn ensure_supported(server_version: Option<&str>) -> Result<(), Error> {
    ensure_supported_for(server_version, SDK_API_VERSION)
}

pub(crate) fn ensure_supported_for(
    server_version: Option<&str>,
    sdk_version: &str,
) -> Result<(), Error> {
    let sdk = SemVer::parse(sdk_version).expect("SDK_API_VERSION must be valid SemVer 2.0.0");
    if server_version
        .and_then(SemVer::parse)
        .is_some_and(|server| server.is_compatible_with(sdk))
    {
        return Ok(());
    }
    let (upper_major, upper_minor, upper_patch) = sdk
        .upper_bound_core()
        .expect("SDK_API_VERSION upper bound overflowed");
    Err(Error::MismatchApiVersion {
        reported: server_version.map(str::to_owned),
        min_supported: sdk.without_build(),
        max_supported: format!("{upper_major}.{upper_minor}.{upper_patch}"),
    })
}

fn is_ascii_digits(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_ident(value: &str) -> bool {
    !value.is_empty()
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

fn parse_numeric_id(value: &str) -> Option<u64> {
    if !is_ascii_digits(value) || (value.len() > 1 && value.starts_with('0')) {
        return None;
    }
    value.parse().ok()
}

fn compare_prerelease(lhs: &str, rhs: &str) -> Ordering {
    let mut left = lhs.split('.');
    let mut right = rhs.split('.');
    loop {
        match (left.next(), right.next()) {
            (Some(a), Some(b)) => {
                let ord = match (is_ascii_digits(a), is_ascii_digits(b)) {
                    (true, true) => a.len().cmp(&b.len()).then_with(|| a.cmp(b)),
                    (true, false) => Ordering::Less,
                    (false, true) => Ordering::Greater,
                    (false, false) => a.cmp(b),
                };
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(_), None) => return Ordering::Greater,
            (None, Some(_)) => return Ordering::Less,
            (None, None) => return Ordering::Equal,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SDK_API_VERSION, SemVer, ensure_supported_for};
    use crate::Error;

    #[test]
    fn sdk_api_version_is_valid_semver_and_matches_0_1_0() {
        assert_eq!(SDK_API_VERSION, "0.1.0");
        assert_eq!(
            SemVer::parse(SDK_API_VERSION),
            Some(SemVer {
                major: 0,
                minor: 1,
                patch: 0,
                prerelease: None,
                build: None,
            })
        );
    }

    #[test]
    fn parses_valid_semver_2_0_0_strings() {
        assert_eq!(
            SemVer::parse("1.2.3-alpha.1+build.01"),
            Some(SemVer {
                major: 1,
                minor: 2,
                patch: 3,
                prerelease: Some("alpha.1"),
                build: Some("build.01"),
            })
        );
        assert_eq!(
            SemVer::parse("0.1.0+build-1"),
            Some(SemVer {
                major: 0,
                minor: 1,
                patch: 0,
                prerelease: None,
                build: Some("build-1"),
            })
        );
        assert!(SemVer::parse("1.0.0-x-y-z.--").is_some());
        assert!(SemVer::parse("1.0.0-0.01a").is_some());
    }

    #[test]
    fn rejects_invalid_semver_2_0_0_strings() {
        for invalid in [
            "",
            "1",
            "1.0",
            "1.0.0.0",
            "v1.0.0",
            "01.0.0",
            "0.01.0",
            "0.1.00",
            "0.1.0-",
            "0.1.0+",
            "0.1.0-01",
            "0.1.0-alpha..1",
            "0.1.0+build..1",
            "0.1.0+a+b",
            "0.1.0-alpha_1",
            " 0.1.0",
            "0.1.0 ",
        ] {
            assert!(
                SemVer::parse(invalid).is_none(),
                "should reject {invalid:?}"
            );
        }
    }

    #[test]
    fn caret_range_for_zero_minor_versions() {
        for ok in ["0.1.0", "0.1.1", "0.1.99", "0.1.0+20270101", "0.1.2+git.01"] {
            assert!(
                ensure_supported_for(Some(ok), "0.1.0").is_ok(),
                "expected {ok} to be supported"
            );
        }
        for bad in [
            None,
            Some(""),
            Some("0.1"),
            Some("0.0.9"),
            Some("0.1.0-rc.1"),
            Some("0.1.1-alpha.1"),
            Some("0.2.0-alpha.1"),
            Some("0.2.0"),
            Some("1.0.0"),
        ] {
            let err = ensure_supported_for(bad, "0.1.0").unwrap_err();
            assert!(
                matches!(
                    err,
                    Error::MismatchApiVersion {
                        ref reported,
                        ref min_supported,
                        ref max_supported,
                    } if reported.as_deref() == bad
                        && min_supported == "0.1.0"
                        && max_supported == "0.2.0"
                ),
                "unexpected error for {bad:?}: {err:?}"
            );
        }
    }

    #[test]
    fn caret_range_for_zero_zero_patch_versions() {
        assert!(ensure_supported_for(Some("0.0.1"), "0.0.1").is_ok());
        assert!(ensure_supported_for(Some("0.0.1+meta"), "0.0.1").is_ok());
        for bad in ["0.0.0", "0.0.1-alpha.1", "0.0.2", "0.1.0"] {
            assert!(ensure_supported_for(Some(bad), "0.0.1").is_err());
        }
    }

    #[test]
    fn caret_range_for_major_versions() {
        for ok in ["1.2.0", "1.2.1", "1.3.0", "1.10.5+build"] {
            assert!(ensure_supported_for(Some(ok), "1.2.0").is_ok());
        }
        for bad in [
            "1.1.9",
            "0.9.0",
            "1.2.0-rc.1",
            "1.3.0-alpha.1",
            "2.0.0-alpha.1",
            "2.0.0",
        ] {
            assert!(ensure_supported_for(Some(bad), "1.2.0").is_err());
        }
    }

    #[test]
    fn caret_range_for_prerelease_sdk() {
        for ok in [
            "0.1.0-alpha.2",
            "0.1.0-alpha.10",
            "0.1.0-alpha.2.0",
            "0.1.0-beta",
            "0.1.0",
            "0.1.3+build",
        ] {
            assert!(
                ensure_supported_for(Some(ok), "0.1.0-alpha.2").is_ok(),
                "expected {ok} to be supported for 0.1.0-alpha.2"
            );
        }
        for bad in [
            "0.1.0-alpha.1",
            "0.1.0-alpha",
            "0.1.0-1",
            "0.1.1-alpha.1",
            "0.2.0",
        ] {
            assert!(
                ensure_supported_for(Some(bad), "0.1.0-alpha.2").is_err(),
                "expected {bad} to be rejected for 0.1.0-alpha.2"
            );
        }
    }
}
