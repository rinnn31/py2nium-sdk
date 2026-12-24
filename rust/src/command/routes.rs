use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::{
    AppInfo, ClipboardData, ClipboardDataType, DeviceInfo, Error, Event, InstallOptions, Method,
    NetworkType, RawResponse, Rotation, ToastDuration, WifiOptions,
};

use super::{decode_envelope, decode_required, decode_void};

pub(super) const PING: Route = Route::new(Method::Get, "/ping");
pub(super) const APP_INFO: Route = Route::new(Method::Post, "/app/info");
pub(super) const APP_PACKAGES: Route = Route::new(Method::Get, "/app/packages");
pub(super) const APP_INSTALL: Route = Route::new(Method::Post, "/app/install");
pub(super) const DEVICE_INFO: Route = Route::new(Method::Get, "/device/info");
pub(super) const SHELL: Route = Route::new(Method::Post, "/device/shell");
pub(super) const SOURCE: Route = Route::new(Method::Get, "/device/source");
pub(super) const KEY: Route = Route::new(Method::Post, "/device/key");
pub(super) const KEYS: Route = Route::new(Method::Post, "/device/keys");
pub(super) const ROTATION: Route = Route::new(Method::Post, "/device/rotation");
pub(super) const NETWORK: Route = Route::new(Method::Post, "/device/network");
pub(super) const GLOBAL_ACTION: Route = Route::new(Method::Get, "/device/global_action");
pub(super) const TOAST: Route = Route::new(Method::Post, "/device/toast");
pub(super) const EVENT_QUERY: Route = Route::new(Method::Post, "/device/event/query");
pub(super) const EVENT_WAIT: Route = Route::new(Method::Post, "/device/event/wait");
pub(super) const CLIPBOARD_GET: Route = Route::new(Method::Get, "/device/clipboard/get");
pub(super) const CLIPBOARD_SET: Route = Route::new(Method::Post, "/device/clipboard/set");
pub(super) const CLIPBOARD_CLEAR: Route = Route::new(Method::Post, "/device/clipboard/clear");

pub(super) enum Timeout {
    Default,
    AtLeast(Duration),
    Override(Duration),
}

pub(crate) struct Request<T> {
    pub(super) route: Route,
    pub(super) query: Option<(&'static str, String)>,
    pub(super) body: Option<Value>,
    pub(super) timeout: Timeout,
    pub(super) decode: fn(&RawResponse) -> Result<T, Error>,
}

impl<T> Request<T> {
    fn new(
        route: Route,
        body: Option<Value>,
        decode: fn(&RawResponse) -> Result<T, Error>,
    ) -> Self {
        Self {
            route,
            query: None,
            body,
            timeout: Timeout::Default,
            decode,
        }
    }
}

fn required<T: DeserializeOwned>(route: Route, body: Option<Value>) -> Request<T> {
    Request::new(route, body, decode_required)
}

pub(crate) fn app_info(package_name: &str, dump: Option<bool>) -> Request<AppInfo> {
    let body = with_optional(
        json!({"packageName": package_name}),
        [("shouldDumpInfo", dump.map(Value::from))],
    );
    required(APP_INFO, Some(body))
}

pub(crate) fn app_packages() -> Request<Vec<String>> {
    required(APP_PACKAGES, None)
}

pub(crate) fn app_install(apk_path: &str, options: InstallOptions) -> Request<()> {
    let body = with_optional(
        json!({"apkPath": apk_path}),
        [
            ("reinstall", options.reinstall.map(Value::from)),
            ("allowDowngrade", options.allow_downgrade.map(Value::from)),
            ("userId", options.user_id.map(Value::from)),
            (
                "grantPermissions",
                options.grant_permissions.map(Value::from),
            ),
        ],
    );
    let mut request = Request::new(APP_INSTALL, Some(body), decode_void);
    request.timeout = options.timeout.map_or(
        Timeout::AtLeast(Duration::from_secs(120)),
        Timeout::Override,
    );
    request
}

pub(crate) fn clipboard_get() -> Request<Option<ClipboardData>> {
    Request::new(CLIPBOARD_GET, None, decode_envelope)
}

pub(crate) fn clipboard_set(data_type: ClipboardDataType, data: &str) -> Request<bool> {
    required(
        CLIPBOARD_SET,
        Some(json!({"dataType": data_type, "data": data})),
    )
}

pub(crate) fn clipboard_clear() -> Request<()> {
    Request::new(CLIPBOARD_CLEAR, None, decode_void)
}

pub(crate) fn device_info() -> Request<DeviceInfo> {
    required(DEVICE_INFO, None)
}

pub(crate) fn shell(cmd: Option<&str>) -> Request<String> {
    required(
        SHELL,
        Some(with_optional(json!({}), [("cmd", cmd.map(Value::from))])),
    )
}

pub(crate) fn source(dump_invisible_node: Option<bool>) -> Request<String> {
    let mut request = required(SOURCE, None);
    request.query = dump_invisible_node.map(|dump| ("dumpInvisibleNode", dump.to_string()));
    request
}

pub(crate) fn key(key_code: i32, meta_state: Option<i32>) -> Request<bool> {
    let body = with_optional(
        json!({"keyCode": key_code}),
        [("metaState", meta_state.map(Value::from))],
    );
    required(KEY, Some(body))
}

pub(crate) fn keys(key_codes: &[i32], meta_state: Option<i32>) -> Request<bool> {
    let body = with_optional(
        json!({"keyCodes": key_codes}),
        [("metaState", meta_state.map(Value::from))],
    );
    required(KEYS, Some(body))
}

pub(crate) fn rotation(rotation: Rotation, display_id: Option<i32>) -> Request<()> {
    let body = with_optional(
        json!({"rotation": rotation as i32}),
        [("displayId", display_id.map(Value::from))],
    );
    Request::new(ROTATION, Some(body), decode_void)
}

pub(crate) fn query_network(network_type: NetworkType) -> Request<bool> {
    required(
        NETWORK,
        Some(json!({"networkType": network_type, "action": "query"})),
    )
}

pub(crate) fn set_network(
    network_type: NetworkType,
    enabled: bool,
    wifi: WifiOptions<'_>,
) -> Request<bool> {
    let body = with_optional(
        json!({"networkType": network_type, "action": "set", "enabled": enabled}),
        [
            ("wifiSsid", wifi.ssid.map(Value::from)),
            ("wifiPassword", wifi.password.map(Value::from)),
        ],
    );
    required(NETWORK, Some(body))
}

pub(crate) fn global_action(action: Option<i32>) -> Request<bool> {
    let mut request = required(GLOBAL_ACTION, None);
    request.query = action.map(|value| ("action", value.to_string()));
    request
}

pub(crate) fn toast(text: &str, duration: ToastDuration) -> Request<()> {
    Request::new(
        TOAST,
        Some(json!({"text": text, "duration": duration as i32})),
        decode_void,
    )
}

pub(crate) fn query_events(count: Option<i32>, delta_time_ms: Option<i32>) -> Request<Vec<Event>> {
    let body = with_optional(
        json!({}),
        [
            ("count", count.map(Value::from)),
            ("deltaTime", delta_time_ms.map(Value::from)),
        ],
    );
    required(EVENT_QUERY, Some(body))
}

pub(crate) fn wait_event(event_id: i32, timeout_ms: u64) -> Request<bool> {
    let mut request = required(
        EVENT_WAIT,
        Some(json!({"eventId": event_id, "timeout": timeout_ms})),
    );
    request.timeout = Timeout::AtLeast(Duration::from_millis(timeout_ms) + Duration::from_secs(5));
    request
}

fn with_optional<const N: usize>(mut body: Value, fields: [(&str, Option<Value>); N]) -> Value {
    for (key, value) in fields {
        if let Some(value) = value {
            body[key] = value;
        }
    }
    body
}

pub(super) struct Route {
    pub(super) method: Method,
    pub(super) template: &'static str,
}

impl Route {
    const fn new(method: Method, template: &'static str) -> Self {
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
