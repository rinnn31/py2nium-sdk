use std::{fmt, io, io::Read, net::Ipv6Addr};

use ureq::{Agent, http::Request, http::uri::Authority};

use super::{Command, CommandHandler, Method, RawResponse};
use crate::{Error, TransportError};

/// The default synchronous HTTP transport. Reuses connections and does not
/// follow redirects, use environment proxies, or retry requests.
///
/// Py2nium has no authentication or TLS. Use loopback or a trusted connection.
pub struct HttpHandler {
    agent: Agent,
    base_url: String,
}

impl fmt::Debug for HttpHandler {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpHandler")
            .field("base_url", &self.base_url)
            .finish_non_exhaustive()
    }
}

impl Default for HttpHandler {
    fn default() -> Self {
        Self::from_authority("127.0.0.1:8080")
    }
}

impl HttpHandler {
    /// Creates a handler for a hostname or IP address and a nonzero port.
    /// IPv6 literals may be given with or without brackets.
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidRequest`] if the host or port is invalid.
    pub fn new(host: &str, port: u16) -> Result<Self, Error> {
        if port == 0 {
            return Err(Error::InvalidRequest("port must be nonzero".into()));
        }
        let invalid_host = || Error::InvalidRequest("expected a hostname or IP address".into());
        let authority = if host.contains(':') || host.contains(['[', ']']) {
            let ip = host
                .strip_prefix('[')
                .and_then(|host| host.strip_suffix(']'))
                .unwrap_or(host);
            let ip: Ipv6Addr = ip.parse().map_err(|_| invalid_host())?;
            format!("[{ip}]:{port}")
        } else {
            if host.is_empty() || host.contains('@') {
                return Err(invalid_host());
            }
            format!("{host}:{port}")
        };
        authority.parse::<Authority>().map_err(|_| invalid_host())?;
        Ok(Self::from_authority(&authority))
    }

    fn from_authority(authority: &str) -> Self {
        let config = Agent::config_builder()
            .http_status_as_error(false)
            .max_redirects(0)
            .proxy(None)
            .build();
        Self {
            agent: config.into(),
            base_url: format!("http://{authority}/py2nium"),
        }
    }
}

impl CommandHandler for HttpHandler {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        let mut url = self.base_url.clone();
        url.push_str(&command.path);
        for (index, (key, value)) in command.query.iter().enumerate() {
            url.push(if index == 0 { '?' } else { '&' });
            url.push_str(key);
            url.push('=');
            url.push_str(value);
        }

        let method = match command.method {
            Method::Get => "GET",
            Method::Post => "POST",
        };
        let mut builder = Request::builder().method(method).uri(url);
        if command.body.is_some() {
            builder = builder.header("Content-Type", "application/json");
        }
        let request = builder
            .body(command.body.as_deref().unwrap_or_default())
            .map_err(io::Error::other)?;
        let request = self
            .agent
            .configure_request(request)
            .timeout_global(Some(command.timeout))
            .build();
        let mut response = self.agent.run(request).map_err(transport_io)?;
        let status = response.status().as_u16();
        let headers = response
            .headers()
            .iter()
            .map(|(name, value)| (name.as_str().to_owned(), value.as_bytes().to_vec()))
            .collect();
        let mut body = Vec::new();
        response
            .body_mut()
            .as_reader()
            .read_to_end(&mut body)
            .map_err(|error| {
                let source = error
                    .get_ref()
                    .and_then(|source| source.downcast_ref::<ureq::Error>());
                if matches!(source, Some(ureq::Error::Timeout(_))) {
                    io::Error::new(io::ErrorKind::TimedOut, error)
                } else {
                    error
                }
            })?;
        Ok(RawResponse {
            status,
            headers,
            body,
        })
    }
}

fn transport_io(error: ureq::Error) -> io::Error {
    match error {
        ureq::Error::Io(error) => error,
        ureq::Error::Timeout(_) => io::Error::new(io::ErrorKind::TimedOut, error),
        error => io::Error::other(error),
    }
}
