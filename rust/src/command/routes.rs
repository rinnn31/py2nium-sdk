use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::{Error, Method, RawResponse};

use super::decode_required;

pub(crate) const PING: Route = Route::new(Method::Get, "/ping");
pub(crate) const APP_INFO: Route = Route::new(Method::Post, "/app/info");
pub(crate) const APP_PACKAGES: Route = Route::new(Method::Get, "/app/packages");
pub(crate) const APP_INSTALL: Route = Route::new(Method::Post, "/app/install");
pub(crate) const CAPTURE_TAKE: Route = Route::new(Method::Post, "/capture/take");
pub(crate) const CAPTURE_MATCH: Route = Route::new(Method::Post, "/capture/match");
pub(crate) const CAPTURE_MATCH_LIST: Route = Route::new(Method::Post, "/capture/match_list");
pub(crate) const CLIPBOARD_GET: Route = Route::new(Method::Get, "/device/clipboard/get");
pub(crate) const CLIPBOARD_SET: Route = Route::new(Method::Post, "/device/clipboard/set");
pub(crate) const CLIPBOARD_CLEAR: Route = Route::new(Method::Post, "/device/clipboard/clear");
pub(crate) const DEVICE_INFO: Route = Route::new(Method::Get, "/device/info");
pub(crate) const SHELL: Route = Route::new(Method::Post, "/device/shell");
pub(crate) const SOURCE: Route = Route::new(Method::Get, "/device/source");
pub(crate) const KEY: Route = Route::new(Method::Post, "/device/key");
pub(crate) const KEYS: Route = Route::new(Method::Post, "/device/keys");
pub(crate) const ROTATION: Route = Route::new(Method::Post, "/device/rotation");
pub(crate) const GLOBAL_ACTION: Route = Route::new(Method::Get, "/device/global_action");
pub(crate) const TOAST: Route = Route::new(Method::Post, "/device/toast");
pub(crate) const NETWORK: Route = Route::new(Method::Post, "/device/network");
pub(crate) const EVENT_QUERY: Route = Route::new(Method::Post, "/device/event/query");
pub(crate) const EVENT_WAIT: Route = Route::new(Method::Post, "/device/event/wait");
pub(crate) const FIND_ONE: Route = Route::new(Method::Post, "/elements/find_element");
pub(crate) const FIND_ALL: Route = Route::new(Method::Post, "/elements/find_elements");
pub(crate) const FIND_ONE_SCOPED: Route =
    Route::new(Method::Post, "/elements/:element/find_element");
pub(crate) const FIND_ALL_SCOPED: Route =
    Route::new(Method::Post, "/elements/:element/find_elements");
pub(crate) const CHILDREN: Route = Route::new(Method::Get, "/elements/:element/children");
pub(crate) const PARENT: Route = Route::new(Method::Get, "/elements/:element/parent");
pub(crate) const REFRESH: Route = Route::new(Method::Get, "/elements/:element/refresh");
pub(crate) const DELETE: Route = Route::new(Method::Get, "/elements/:element/delete");
pub(crate) const ATTRIBUTE: Route =
    Route::new(Method::Get, "/elements/:element/attribute/:attribute");
pub(crate) const ELEMENT_CLICK_GET: Route = Route::new(Method::Get, "/elements/:element/click");
pub(crate) const ELEMENT_CLICK: Route = Route::new(Method::Post, "/elements/:element/click");
pub(crate) const ELEMENT_DOUBLE_CLICK_GET: Route =
    Route::new(Method::Get, "/elements/:element/double_click");
pub(crate) const ELEMENT_DOUBLE_CLICK: Route =
    Route::new(Method::Post, "/elements/:element/double_click");
pub(crate) const ELEMENT_DRAG: Route = Route::new(Method::Post, "/elements/:element/drag");
pub(crate) const ELEMENT_SWIPE: Route = Route::new(Method::Post, "/elements/:element/swipe");
pub(crate) const ELEMENT_FLING: Route = Route::new(Method::Post, "/elements/:element/fling");
pub(crate) const ELEMENT_PINCH_OPEN: Route =
    Route::new(Method::Post, "/elements/:element/pinch_open");
pub(crate) const ELEMENT_PINCH_CLOSE: Route =
    Route::new(Method::Post, "/elements/:element/pinch_close");
pub(crate) const ELEMENT_TEXT: Route = Route::new(Method::Post, "/elements/:element/text");
pub(crate) const ELEMENT_ACTION: Route = Route::new(Method::Post, "/elements/:element/action");
pub(crate) const GESTURE_CLICK: Route = Route::new(Method::Post, "/gestures/click");
pub(crate) const GESTURE_DOUBLE_CLICK: Route = Route::new(Method::Post, "/gestures/double_click");
pub(crate) const GESTURE_SWIPE: Route = Route::new(Method::Post, "/gestures/swipe");
pub(crate) const GESTURE_PERFORM: Route = Route::new(Method::Post, "/gestures/perform");

pub(crate) enum Timeout {
    Default,
    AtLeast(Duration),
    Override(Duration),
}

pub(crate) struct Request<T> {
    pub(super) route: Route,
    pub(super) path: Vec<String>,
    pub(super) query: Vec<(&'static str, String)>,
    pub(super) body: Option<Value>,
    pub(super) timeout: Timeout,
    pub(super) decode: fn(&RawResponse) -> Result<T, Error>,
}

impl<T> Request<T> {
    pub(crate) fn new(
        route: Route,
        body: Option<Value>,
        decode: fn(&RawResponse) -> Result<T, Error>,
    ) -> Self {
        Self {
            route,
            path: Vec::new(),
            query: Vec::new(),
            body,
            timeout: Timeout::Default,
            decode,
        }
    }

    pub(crate) fn push_path(&mut self, value: &str) {
        self.path.push(value.to_owned());
    }

    pub(crate) fn push_query(&mut self, key: &'static str, value: impl Into<String>) {
        self.query.push((key, value.into()));
    }

    pub(crate) fn set_timeout(&mut self, timeout: Timeout) {
        self.timeout = timeout;
    }
}

pub(crate) fn required<T: DeserializeOwned>(route: Route, body: Option<Value>) -> Request<T> {
    Request::new(route, body, decode_required)
}

pub(crate) fn with_optional<const N: usize>(
    mut body: Value,
    fields: [(&str, Option<Value>); N],
) -> Value {
    for (key, value) in fields {
        if let Some(value) = value {
            body[key] = value;
        }
    }
    body
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Route {
    pub(super) method: Method,
    pub(super) template: &'static str,
}

impl Route {
    pub(crate) const fn new(method: Method, template: &'static str) -> Self {
        Self { method, template }
    }

    pub(super) fn path(&self, parameters: &[&str]) -> Result<String, Error> {
        let mut parameters = parameters.iter();
        let mut path = String::new();
        for segment in self.template.split('/').skip(1) {
            path.push('/');
            if segment.starts_with(':') {
                let value = parameters.next().ok_or_else(parameter_count_error)?;
                match *value {
                    "." => path.push_str("%2E"),
                    ".." => path.push_str("%2E%2E"),
                    _ => encode(value, &mut path),
                }
            } else {
                path.push_str(segment);
            }
        }
        if parameters.next().is_some() {
            return Err(parameter_count_error());
        }
        Ok(path)
    }
}

fn parameter_count_error() -> Error {
    Error::InvalidRequest("incorrect route parameter count".into())
}

pub(super) fn encode_query(query: &[(&str, &str)]) -> Vec<(String, String)> {
    query
        .iter()
        .map(|(key, value)| {
            let mut encoded_key = String::new();
            let mut encoded_value = String::new();
            encode(key, &mut encoded_key);
            encode(value, &mut encoded_value);
            (encoded_key, encoded_value)
        })
        .collect()
}

fn encode(value: &str, output: &mut String) {
    const HEX: &[u8] = b"0123456789ABCDEF";
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(char::from(byte));
        } else {
            output.push('%');
            output.push(char::from(HEX[usize::from(byte >> 4)]));
            output.push(char::from(HEX[usize::from(byte & 0x0f)]));
        }
    }
}
