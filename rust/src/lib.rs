//! Synchronous client for the Py2nium HTTP API.
//!
//! [`Driver::new`] connects to the loopback server by default. Use
//! [`Driver::with_handler`] to send commands through a caller-owned handler.

mod command;
mod driver;
mod error;
mod transport;

pub use driver::{
    App, AppInfo, AttributeValue, By, Clipboard, ClipboardData, ClipboardDataType, Device,
    DeviceInfo, Direction, DragDestination, Driver, Element, ElementAttribute, Event, GestureStep,
    Gestures, InstallOptions, NetworkType, NodeActionArg, Rotation, SelectorMatchType,
    SelectorRule, SelectorStrategy, SwipeOptions, ToastDuration, WifiOptions,
};
pub use error::{Error, ServerError, TransportError};
pub use transport::{Command, CommandHandler, HttpHandler, Method, RawResponse};
