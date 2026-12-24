use serde::Deserialize;

use crate::{
    Error,
    command::{Executor, routes},
};

/// Android device and event operations, obtained from [`crate::Driver::device`].
pub struct Device<'driver, 'handler>(pub(super) &'driver Executor<'handler>);

/// Android device properties and screen dimensions.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceInfo {
    /// Android API level.
    pub sdk: i32,
    /// Android OS version.
    pub os: String,
    /// Screen dimensions in the server's `widthxheight` format.
    pub screen_size: String,
    /// Device manufacturer.
    pub manufacturer: String,
    /// Device model.
    pub model: String,
    /// Android product name.
    pub product: String,
    /// Device brand.
    pub brand: String,
}

/// Display rotation or rotation lock operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum Rotation {
    /// Zero degrees.
    Deg0 = 0,
    /// 90 degrees.
    Deg90 = 90,
    /// 180 degrees.
    Deg180 = 180,
    /// 270 degrees.
    Deg270 = 270,
    /// 360 degrees.
    Deg360 = 360,
    /// Freeze the current rotation.
    Freeze = -1,
    /// Unfreeze rotation.
    Unfreeze = -2,
}

/// Android toast display duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum ToastDuration {
    /// Short toast.
    Short = 0,
    /// Long toast.
    Long = 1,
}

impl Device<'_, '_> {
    /// Retrieves device properties and the screen size.
    pub fn info(&self) -> Result<DeviceInfo, Error> {
        self.0.execute(routes::device_info())
    }

    /// Sends an optional shell command verbatim to the Android device and
    /// returns its output. Pass only trusted command strings.
    pub fn shell(&self, cmd: Option<&str>) -> Result<String, Error> {
        self.0.execute(routes::shell(cmd))
    }

    /// Dumps the UI hierarchy as XML, optionally including invisible nodes.
    pub fn source(&self, dump_invisible_node: Option<bool>) -> Result<String, Error> {
        self.0.execute(routes::source(dump_invisible_node))
    }

    /// Injects an Android key code, optionally with a meta-state bitmask.
    pub fn key(&self, key_code: i32, meta_state: Option<i32>) -> Result<bool, Error> {
        self.0.execute(routes::key(key_code, meta_state))
    }

    /// Injects a sequence of Android key codes with an optional meta-state bitmask.
    pub fn keys(&self, key_codes: &[i32], meta_state: Option<i32>) -> Result<bool, Error> {
        self.0.execute(routes::keys(key_codes, meta_state))
    }

    /// Sets or locks rotation. Nonzero display IDs require Android 11 (API 30) or later.
    pub fn set_rotation(&self, rotation: Rotation, display_id: Option<i32>) -> Result<(), Error> {
        self.0.execute(routes::rotation(rotation, display_id))
    }

    /// Performs an Android global accessibility action; `None` uses the server default.
    pub fn global_action(&self, action: Option<i32>) -> Result<bool, Error> {
        self.0.execute(routes::global_action(action))
    }

    /// Displays an Android toast message.
    pub fn toast(&self, text: &str, duration: ToastDuration) -> Result<(), Error> {
        self.0.execute(routes::toast(text, duration))
    }
}
