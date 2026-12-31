use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Error, command::Executor};

/// Android clipboard operations, obtained from [`crate::Driver::clipboard`].
pub struct Clipboard<'driver, 'handler>(pub(super) &'driver Executor<'handler>);

/// Clipboard item formats supported by the server.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClipboardDataType {
    /// Plain text.
    PlainText,
    /// URI string.
    Uri,
}

/// The first supported item in the Android clipboard.
#[derive(Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClipboardData {
    /// Item format.
    pub data_type: ClipboardDataType,
    /// Item content.
    pub data: String,
}

impl fmt::Debug for ClipboardData {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClipboardData")
            .field("data_type", &self.data_type)
            .field("data", &"<redacted>")
            .finish()
    }
}

impl Clipboard<'_, '_> {
    /// Returns the first clipboard item (text preferred over URI), or `None`
    /// if the clipboard has no supported item.
    pub fn get(&self) -> Result<Option<ClipboardData>, Error> {
        self.0.execute(endpoint::clipboard_get())
    }

    /// Writes text or a URI and returns the server's success flag.
    pub fn set(&self, data_type: ClipboardDataType, data: &str) -> Result<bool, Error> {
        self.0.execute(endpoint::clipboard_set(data_type, data))
    }

    /// Clears the clipboard. Requires Android 9 (API 28) or later.
    pub fn clear(&self) -> Result<(), Error> {
        self.0.execute(endpoint::clipboard_clear())
    }
}

mod endpoint {
    use super::{ClipboardData, ClipboardDataType};
    use crate::command::{
        decode_envelope, decode_void,
        routes::{CLIPBOARD_CLEAR, CLIPBOARD_GET, CLIPBOARD_SET, Request, required},
    };
    use serde_json::json;

    pub(super) fn clipboard_get() -> Request<Option<ClipboardData>> {
        Request::new(CLIPBOARD_GET, None, decode_envelope)
    }

    pub(super) fn clipboard_set(data_type: ClipboardDataType, data: &str) -> Request<bool> {
        required(
            CLIPBOARD_SET,
            Some(json!({"dataType": data_type, "data": data})),
        )
    }

    pub(super) fn clipboard_clear() -> Request<()> {
        Request::new(CLIPBOARD_CLEAR, None, decode_void)
    }
}
