//! Synchronous contracts for the Py2nium SDK.
//!
//! This foundation exposes commands, raw responses, custom handlers, and typed
//! errors. It does not yet provide a driver, endpoints, or an HTTP handler.

mod error;
mod transport;

pub use error::{Error, ServerError, TransportError};
pub use transport::{Command, CommandHandler, Method, RawResponse};
