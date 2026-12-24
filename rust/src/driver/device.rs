use serde::Deserialize;

use crate::{Error, command::Executor};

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
        self.0.execute(endpoint::device_info())
    }

    /// Sends an optional shell command verbatim to the Android device and
    /// returns its output. Pass only trusted command strings.
    pub fn shell(&self, cmd: Option<&str>) -> Result<String, Error> {
        self.0.execute(endpoint::shell(cmd))
    }

    /// Dumps the UI hierarchy as XML, optionally including invisible nodes.
    pub fn source(&self, dump_invisible_node: Option<bool>) -> Result<String, Error> {
        self.0.execute(endpoint::source(dump_invisible_node))
    }

    /// Injects an Android key code, optionally with a meta-state bitmask.
    pub fn key(&self, key_code: i32, meta_state: Option<i32>) -> Result<bool, Error> {
        self.0.execute(endpoint::key(key_code, meta_state))
    }

    /// Injects a sequence of Android key codes with an optional meta-state bitmask.
    pub fn keys(&self, key_codes: &[i32], meta_state: Option<i32>) -> Result<bool, Error> {
        self.0.execute(endpoint::keys(key_codes, meta_state))
    }

    /// Sets or locks rotation. Nonzero display IDs require Android 11 (API 30) or later.
    pub fn set_rotation(&self, rotation: Rotation, display_id: Option<i32>) -> Result<(), Error> {
        self.0.execute(endpoint::rotation(rotation, display_id))
    }

    /// Performs an Android global accessibility action; `None` uses the server default.
    pub fn global_action(&self, action: Option<i32>) -> Result<bool, Error> {
        self.0.execute(endpoint::global_action(action))
    }

    /// Displays an Android toast message.
    pub fn toast(&self, text: &str, duration: ToastDuration) -> Result<(), Error> {
        self.0.execute(endpoint::toast(text, duration))
    }
}

mod endpoint {
    use super::{DeviceInfo, Rotation, ToastDuration};
    use crate::command::{
        decode_void,
        routes::{
            DEVICE_INFO, GLOBAL_ACTION, KEY, KEYS, ROTATION, Request, SHELL, SOURCE, TOAST,
            required, with_optional,
        },
    };
    use serde_json::{Value, json};

    pub(super) fn device_info() -> Request<DeviceInfo> {
        required(DEVICE_INFO, None)
    }

    pub(super) fn shell(cmd: Option<&str>) -> Request<String> {
        required(
            SHELL,
            Some(with_optional(json!({}), [("cmd", cmd.map(Value::from))])),
        )
    }

    pub(super) fn source(dump_invisible_node: Option<bool>) -> Request<String> {
        let mut request = required(SOURCE, None);
        if let Some(dump) = dump_invisible_node {
            request.push_query("dumpInvisibleNode", dump.to_string());
        }
        request
    }

    pub(super) fn key(key_code: i32, meta_state: Option<i32>) -> Request<bool> {
        let body = with_optional(
            json!({"keyCode": key_code}),
            [("metaState", meta_state.map(Value::from))],
        );
        required(KEY, Some(body))
    }

    pub(super) fn keys(key_codes: &[i32], meta_state: Option<i32>) -> Request<bool> {
        let body = with_optional(
            json!({"keyCodes": key_codes}),
            [("metaState", meta_state.map(Value::from))],
        );
        required(KEYS, Some(body))
    }

    pub(super) fn rotation(rotation: Rotation, display_id: Option<i32>) -> Request<()> {
        let body = with_optional(
            json!({"rotation": rotation as i32}),
            [("displayId", display_id.map(Value::from))],
        );
        Request::new(ROTATION, Some(body), decode_void)
    }

    pub(super) fn global_action(action: Option<i32>) -> Request<bool> {
        let mut request = required(GLOBAL_ACTION, None);
        if let Some(action) = action {
            request.push_query("action", action.to_string());
        }
        request
    }

    pub(super) fn toast(text: &str, duration: ToastDuration) -> Request<()> {
        Request::new(
            TOAST,
            Some(json!({"text": text, "duration": duration as i32})),
            decode_void,
        )
    }
}
