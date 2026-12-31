use std::time::Duration;

use crate::{CommandHandler, Error, HttpHandler, command::Executor};

mod app;
mod capture;
mod clipboard;
mod device;
mod element;
mod events;
mod gestures;
mod locator;
mod network;

pub use app::{App, AppInfo, InstallOptions};
pub use capture::{
    Capture, CaptureOptions, CvOperation, ImageFormat, ImageMatch, MatchBounds, MatchMode,
    MatchOptions, Template, TemplateList,
};
pub use clipboard::{Clipboard, ClipboardData, ClipboardDataType};
pub use device::{Device, DeviceInfo, Rotation, ToastDuration};
pub use element::{
    AttributeValue, Direction, DragDestination, Element, ElementAttribute, NodeActionArg,
};
pub use events::Event;
pub use gestures::{GestureStep, Gestures, SwipeOptions};
pub use locator::{By, SelectorMatchType, SelectorRule, SelectorStrategy};
pub use network::{NetworkType, WifiOptions};

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Synchronous Py2nium client using HTTP or a caller-supplied transport.
pub struct Driver<'a> {
    executor: Executor<'a>,
}

impl Default for Driver<'static> {
    fn default() -> Self {
        Self::new()
    }
}

impl Driver<'static> {
    /// Creates a driver for `http://127.0.0.1:8080/py2nium` with a 30-second
    /// request timeout. No connection is made until a command is sent.
    pub fn new() -> Self {
        Self {
            executor: Executor::owned(HttpHandler::default(), DEFAULT_TIMEOUT),
        }
    }

    /// Configures the default HTTP transport with a host, port, and request
    /// timeout. No connection is made until a command is sent.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRequest`] if the host or port is invalid.
    pub fn connect(host: &str, port: u16, timeout: Duration) -> Result<Self, Error> {
        Ok(Self {
            executor: Executor::owned(HttpHandler::new(host, port)?, timeout),
        })
    }
}

impl<'a> Driver<'a> {
    /// Creates a driver that borrows a custom handler. The caller retains
    /// ownership and is responsible for the handler's cleanup.
    pub fn with_handler(handler: &'a dyn CommandHandler, timeout: Duration) -> Self {
        Self {
            executor: Executor::borrowed(handler, timeout),
        }
    }

    /// Returns the latest nonempty UTF-8 server version seen in an
    /// `X-Api-Version` response header, including on error responses.
    /// Returns `None` until a version has been seen.
    pub fn api_version(&self) -> Option<String> {
        self.executor.api_version()
    }

    /// Returns the application operations group.
    pub fn app(&self) -> App<'_, 'a> {
        App(&self.executor)
    }

    /// Returns the screenshot and image matching operations group.
    pub fn capture(&self) -> Capture<'_, 'a> {
        Capture(&self.executor)
    }

    /// Returns the device operations group, including accessibility events.
    pub fn device(&self) -> Device<'_, 'a> {
        Device(&self.executor)
    }

    /// Returns the clipboard operations group.
    pub fn clipboard(&self) -> Clipboard<'_, 'a> {
        Clipboard(&self.executor)
    }

    /// Returns the coordinate gesture operations group.
    pub fn gestures(&self) -> Gestures<'_, 'a> {
        Gestures(&self.executor)
    }

    /// Checks server health. Returns `true` only for a successful HTTP response
    /// whose body is exactly `pong`, and `false` for any other successful body.
    ///
    /// # Errors
    ///
    /// Returns an SDK error for an unsuccessful status or transport failure.
    pub fn ping(&self) -> Result<bool, Error> {
        self.executor.execute(endpoint::ping())
    }
}

mod endpoint {
    use crate::command::{
        decode_envelope, is_success,
        routes::{PING, Request},
    };

    pub(super) fn ping() -> Request<bool> {
        Request::new(PING, None, |response| {
            if is_success(response.status) {
                return Ok(response.body == b"pong");
            }
            decode_envelope::<()>(response).map(|_| false)
        })
    }
}
