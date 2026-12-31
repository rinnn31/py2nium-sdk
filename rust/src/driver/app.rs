use std::time::Duration;

use serde::Deserialize;

use crate::{Error, command::Executor};

/// Application operations on the Android device, obtained from [`crate::Driver::app`].
pub struct App<'driver, 'handler>(pub(super) &'driver Executor<'handler>);

/// Metadata for an installed Android application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    /// Android package name.
    pub package_name: String,
    /// Application name.
    pub application_name: String,
    /// Linux UID assigned to the Android application.
    pub uid: i32,
    /// Activity names, if reported.
    pub activities: Option<Vec<String>>,
    /// Service names, if reported.
    pub services: Option<Vec<String>>,
    /// Diagnostic application metadata, if requested and reported.
    pub dump_info: Option<String>,
}

/// Optional installation flags; unset flags use server defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct InstallOptions {
    /// Reinstall an already installed package.
    pub reinstall: Option<bool>,
    /// Allow a version downgrade.
    pub allow_downgrade: Option<bool>,
    /// Android user ID (nonnegative).
    pub user_id: Option<i32>,
    /// Grant runtime permissions during installation.
    pub grant_permissions: Option<bool>,
    /// Local request timeout override. By default the SDK allows at least two minutes.
    pub timeout: Option<Duration>,
}

impl App<'_, '_> {
    /// Retrieves package metadata; optionally requests a diagnostic dump.
    pub fn info(
        &self,
        package_name: &str,
        should_dump_info: Option<bool>,
    ) -> Result<AppInfo, Error> {
        self.0
            .execute(endpoint::app_info(package_name, should_dump_info))
    }

    /// Lists installed Android package names.
    pub fn packages(&self) -> Result<Vec<String>, Error> {
        self.0.execute(endpoint::app_packages())
    }

    /// Installs an APK or XAPK from a path on the Android device, not the SDK host.
    pub fn install(&self, apk_path: &str, options: InstallOptions) -> Result<(), Error> {
        let valid_ext = apk_path.rsplit_once('.').is_some_and(|(_, ext)| {
            ext.eq_ignore_ascii_case("apk") || ext.eq_ignore_ascii_case("xapk")
        });
        if !valid_ext {
            return Err(Error::InvalidRequest(
                "apk_path must end in .apk or .xapk".into(),
            ));
        }
        if options.user_id.is_some_and(|id| id < 0) {
            return Err(Error::InvalidRequest("user_id must be nonnegative".into()));
        }
        self.0.execute(endpoint::app_install(apk_path, options))
    }
}

mod endpoint {
    use super::{AppInfo, InstallOptions};
    use crate::command::{
        decode_void,
        routes::{APP_INFO, APP_INSTALL, APP_PACKAGES, Request, Timeout, required, with_optional},
    };
    use serde_json::{Value, json};
    use std::time::Duration;

    pub(super) fn app_info(package_name: &str, dump: Option<bool>) -> Request<AppInfo> {
        let body = with_optional(
            json!({"packageName": package_name}),
            [("shouldDumpInfo", dump.map(Value::from))],
        );
        required(APP_INFO, Some(body))
    }

    pub(super) fn app_packages() -> Request<Vec<String>> {
        required(APP_PACKAGES, None)
    }

    pub(super) fn app_install(apk_path: &str, options: InstallOptions) -> Request<()> {
        let body = with_optional(
            json!({"apkPath": apk_path}),
            [
                ("reinstall", options.reinstall.map(Value::from)),
                ("allowDowngrade", options.allow_downgrade.map(Value::from)),
                ("userId", options.user_id.map(Value::from)),
                (
                    "grantPermissions",
                    options.grant_permissions.map(Value::from),
                ),
            ],
        );
        let mut request = Request::new(APP_INSTALL, Some(body), decode_void);
        request.set_timeout(options.timeout.map_or(
            Timeout::AtLeast(Duration::from_secs(120)),
            Timeout::Override,
        ));
        request
    }
}
