use std::time::Duration;

use crate::{CommandHandler, Error, HttpHandler, command::Executor};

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

    /// Checks server health. Returns `true` only for a successful HTTP response
    /// whose body is exactly `pong`, and `false` for any other successful body.
    ///
    /// # Errors
    ///
    /// Returns an SDK error for an unsuccessful status or transport failure.
    pub fn ping(&self) -> Result<bool, Error> {
        self.executor.ping()
    }
}
