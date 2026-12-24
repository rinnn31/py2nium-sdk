use std::{cell::RefCell, time::Duration};

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Map, Value};

use crate::{Command, CommandHandler, Error, RawResponse, ServerError};

pub(crate) mod routes;
#[cfg(test)]
mod tests;

use routes::{PING, Request, Route, Timeout, encode_query};

const MAX_BODY: usize = 16 * 1024 * 1024;

enum Handler<'a> {
    Owned(Box<dyn CommandHandler>),
    Borrowed(&'a dyn CommandHandler),
}

pub(crate) struct Executor<'a> {
    handler: Handler<'a>,
    timeout: Duration,
    api_version: RefCell<Option<String>>,
}

impl<'a> Executor<'a> {
    pub(crate) fn owned(handler: impl CommandHandler + 'static, timeout: Duration) -> Self {
        Self::new(Handler::Owned(Box::new(handler)), timeout)
    }

    pub(crate) fn borrowed(handler: &'a dyn CommandHandler, timeout: Duration) -> Self {
        Self::new(Handler::Borrowed(handler), timeout)
    }

    fn new(handler: Handler<'a>, timeout: Duration) -> Self {
        Self {
            handler,
            timeout,
            api_version: RefCell::default(),
        }
    }

    pub(crate) fn api_version(&self) -> Option<String> {
        self.api_version.borrow().clone()
    }

    pub(crate) fn ping(&self) -> Result<bool, Error> {
        let response = self.send(PING, &[], &[], None::<&()>, self.timeout)?;
        if is_success(response.status) {
            return Ok(response.body == b"pong");
        }
        decode_envelope::<()>(&response).map(|_| false)
    }

    #[cfg(test)]
    fn json<T: DeserializeOwned>(
        &self,
        route: Route,
        path: &[&str],
        query: &[(&str, &str)],
        body: Option<&impl Serialize>,
    ) -> Result<Option<T>, Error> {
        decode_envelope(&self.send(route, path, query, body, self.timeout)?)
    }

    pub(crate) fn execute<T>(&self, request: Request<T>) -> Result<T, Error> {
        let timeout = match request.timeout {
            Timeout::Default => self.timeout,
            Timeout::AtLeast(duration) => self.timeout.max(duration),
            Timeout::Override(duration) => duration,
        };
        let query = request
            .query
            .as_ref()
            .map(|(key, value)| (*key, value.as_str()));
        let response = self.send(
            request.route,
            &[],
            query.as_slice(),
            request.body.as_ref(),
            timeout,
        )?;
        (request.decode)(&response)
    }

    fn send(
        &self,
        route: Route,
        path: &[&str],
        query: &[(&str, &str)],
        body: Option<&impl Serialize>,
        timeout: Duration,
    ) -> Result<RawResponse, Error> {
        let command = Command {
            method: route.method,
            path: route.path(path)?,
            query: encode_query(query),
            body: body.map(serialize_body).transpose()?,
            timeout,
        };
        let handler: &dyn CommandHandler = match &self.handler {
            Handler::Owned(handler) => handler.as_ref(),
            Handler::Borrowed(handler) => *handler,
        };
        let response = handler.execute(&command)?;
        if let Some(version) = response.headers.iter().find_map(|(name, value)| {
            if !name.eq_ignore_ascii_case("X-Api-Version") {
                return None;
            }
            let value = std::str::from_utf8(value).ok()?.trim();
            (!value.is_empty()).then(|| value.to_owned())
        }) {
            self.api_version.replace(Some(version));
        }
        Ok(response)
    }
}

// Request construction omits optional fields explicitly. Dropping nulls here
// could change arrays or required fields.
fn serialize_body(body: &impl Serialize) -> Result<Vec<u8>, Error> {
    let bytes = serde_json::to_vec(body)
        .map_err(|_| Error::InvalidRequest("could not serialize JSON body".into()))?;
    if bytes.len() > MAX_BODY {
        return Err(Error::InvalidRequest("JSON body exceeds 16 MiB".into()));
    }
    Ok(bytes)
}

#[derive(Deserialize)]
struct Envelope {
    success: bool,
    data: Option<Value>,
    error: Option<WireError>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WireError {
    error_type: String,
    error_message: String,
    metadata: Option<Map<String, Value>>,
}

fn is_success(status: u16) -> bool {
    (200..300).contains(&status)
}

fn decode_envelope<T: DeserializeOwned>(response: &RawResponse) -> Result<Option<T>, Error> {
    let invalid = |reason| Error::InvalidResponse {
        status: response.status,
        reason,
    };
    let envelope: Envelope =
        serde_json::from_slice(&response.body).map_err(|_| invalid("expected a JSON envelope"))?;
    if !envelope.success {
        let error = envelope
            .error
            .ok_or_else(|| invalid("missing error details"))?;
        return Err(classify_error(response.status, error));
    }
    if !is_success(response.status) {
        return Err(invalid("success envelope with unsuccessful status"));
    }
    envelope
        .data
        .map(serde_json::from_value)
        .transpose()
        .map_err(|_| invalid("unexpected JSON data type"))
}

fn decode_required<T: DeserializeOwned>(response: &RawResponse) -> Result<T, Error> {
    decode_envelope(response)?.ok_or(Error::InvalidResponse {
        status: response.status,
        reason: "success envelope is missing required data",
    })
}

fn decode_void(response: &RawResponse) -> Result<(), Error> {
    decode_envelope::<Value>(response).map(|_| ())
}

fn classify_error(status: u16, error: WireError) -> Error {
    let details = ServerError {
        status,
        error_type: error.error_type,
        message: error.error_message,
        metadata: error.metadata,
    };
    match details.error_type.rsplit('.').next().unwrap_or_default() {
        "InvalidInputException" => Error::InvalidInput(details),
        "ElementNotFoundException" => Error::ElementNotFound(details),
        "FeatureNotSupportedException" => Error::FeatureNotSupported(details),
        "UnknowPathException" => Error::UnknownPath(details),
        "ScreenshotException" => Error::Screenshot(details),
        _ => Error::UnknownServer(details),
    }
}
