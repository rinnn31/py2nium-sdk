use std::{fmt, io};

use serde_json::{Map, Value};
use thiserror::Error;

/// A failure to deliver a command or receive its complete response.
///
/// Use the underlying I/O error kind to distinguish failures such as timeout
/// or connection refusal. Custom transports can attach their own error source.
#[derive(Debug, Error)]
#[error(transparent)]
pub struct TransportError(#[from] pub io::Error);

/// Unmodified details from a server error response.
#[derive(Debug, Clone, PartialEq)]
pub struct ServerError {
    /// Numeric HTTP status.
    pub status: u16,
    /// Exact `errorType` reported by the server, including any qualification.
    pub error_type: String,
    /// Exact `errorMessage` reported by the server, or empty if omitted.
    pub message: String,
    /// Optional `metadata` object, retaining arbitrary JSON values.
    pub metadata: Option<Map<String, Value>>,
}

impl fmt::Display for ServerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "server error {} ({})", self.status, self.error_type)
    }
}

/// Errors reported by the SDK.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// Input rejected locally before sending a command.
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    /// Command delivery or response receipt failed.
    #[error(transparent)]
    Transport(#[from] TransportError),
    /// A complete response did not follow the expected wire format.
    #[error("invalid response (HTTP {status}): {reason}")]
    InvalidResponse {
        /// Numeric HTTP status.
        status: u16,
        /// Format diagnostic that does not include response contents.
        reason: &'static str,
    },
    /// Input rejected by the server.
    #[error("invalid input: {0}")]
    InvalidInput(ServerError),
    /// The server rejected an unknown path (`UnknowPathException` on the wire).
    #[error("unknown path: {0}")]
    UnknownPath(ServerError),
    /// A single-element search found no match, or the server could not find
    /// an element (for example, because its ID was evicted from the cache).
    /// Server details are absent for an empty successful search response.
    #[error("element not found")]
    ElementNotFound(Option<ServerError>),
    /// The server does not support the requested feature.
    #[error("feature not supported: {0}")]
    FeatureNotSupported(ServerError),
    /// The server returned an otherwise unclassified HTTP 500 error envelope.
    #[error("{0}")]
    ServerError(ServerError),
    /// An unrecognized server error outside HTTP 500.
    #[error("{0}")]
    UnknownServer(ServerError),
}

impl Error {
    /// Returns the original response details for any server error variant.
    pub fn server_error(&self) -> Option<&ServerError> {
        match self {
            Self::ElementNotFound(details) => details.as_ref(),
            Self::InvalidInput(details)
            | Self::UnknownPath(details)
            | Self::FeatureNotSupported(details)
            | Self::ServerError(details)
            | Self::UnknownServer(details) => Some(details),
            Self::InvalidRequest(_) | Self::Transport(_) | Self::InvalidResponse { .. } => None,
        }
    }
}
