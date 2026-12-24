//! Synchronous client for the Py2nium HTTP API.
//!
//! [`Driver::new`] connects to the loopback server by default. Use
//! [`Driver::with_handler`] to send commands through a caller-owned handler.

mod command;
mod driver;
mod error;
mod transport;

pub use driver::{
    App, AppInfo, Clipboard, ClipboardData, ClipboardDataType, Device, DeviceInfo, Driver, Event,
    InstallOptions, NetworkType, Rotation, ToastDuration, WifiOptions,
};
pub use error::{Error, ServerError, TransportError};
pub use transport::{Command, CommandHandler, HttpHandler, Method, RawResponse};
