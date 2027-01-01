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
    /// The response has a missing, invalid, or unsupported `X-Api-Version` header.
    #[error(
        "unsupported server API version (expected >={min_supported}, <{max_supported}; got {})",
        reported.as_deref().unwrap_or("none")
    )]
    MismatchApiVersion {
        /// Version reported by the server in `X-Api-Version`, or `None` if absent.
        reported: Option<String>,
        /// Inclusive lower SemVer 2.0.0 bound supported by this SDK.
        min_supported: String,
        /// Exclusive upper SemVer 2.0.0 bound supported by this SDK.
        max_supported: String,
    },
    /// Input rejected by the server.
    #[error("invalid input: {0}")]
    InvalidInput(ServerError),
    /// The server rejected an unknown path (`UnknowPathException` on the wire).
    #[error("unknown path: {0}")]
    UnknownPath(ServerError),
    /// A single-element search succeeded with an empty match list.
    #[error("element not found")]
    ElementNotFound,
    /// The server returned an HTTP 500 error envelope.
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
            Self::InvalidInput(details)
            | Self::UnknownPath(details)
            | Self::ServerError(details)
            | Self::UnknownServer(details) => Some(details),
            Self::InvalidRequest(_)
            | Self::Transport(_)
            | Self::InvalidResponse { .. }
            | Self::MismatchApiVersion { .. }
            | Self::ElementNotFound => None,
        }
    }
}
