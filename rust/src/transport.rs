use std::time::Duration;

use crate::TransportError;

mod http;

pub use http::HttpHandler;

/// Request methods used by the Py2nium protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Method {
    /// HTTP GET.
    Get,
    /// HTTP POST.
    Post,
}

/// An owned command ready for delivery by a [`CommandHandler`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Command {
    /// Request method.
    pub method: Method,
    /// Slash-prefixed route relative to the `/py2nium` base path, with path
    /// parameters already percent-encoded. Does not contain a query or fragment.
    pub path: String,
    /// Ordered query pairs with names and values already percent-encoded.
    /// Preserve repeated names and do not encode the pairs again.
    pub query: Vec<(String, String)>,
    /// Serialized UTF-8 JSON bytes, or `None` for a bodyless request.
    pub body: Option<Vec<u8>>,
    /// Time budget for the complete transport operation, including response body reads.
    pub timeout: Duration,
}

/// An owned response before any interpretation by the SDK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RawResponse {
    /// Numeric response status, including unsuccessful statuses.
    pub status: u16,
    /// Header names and raw values. Repeated names remain separate entries.
    pub headers: Vec<(String, Vec<u8>)>,
    /// Unparsed response body bytes, which may be empty.
    pub body: Vec<u8>,
}

/// Delivers one command synchronously without interpreting its endpoint or response.
///
/// This trait is object-safe and can be borrowed as `&dyn CommandHandler`.
/// A caller-supplied handler remains owned by the caller; borrowing it does not
/// transfer responsibility for cleanup. Implementations can wrap another handler.
pub trait CommandHandler: Send + Sync {
    /// Honors the command timeout and returns every completed response, including
    /// 4xx and 5xx responses. Does not retry the command or interpret the response.
    ///
    /// # Errors
    ///
    /// Returns [`TransportError`] only if delivery or receipt fails (for example,
    /// connection failure, timeout, or cancellation).
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError>;
}
