//! Contract tests for the typed driver API using a fake command handler.

use std::{cell::RefCell, collections::VecDeque, time::Duration};

use py2nium_sdk::{
    AppInfo, ClipboardDataType, Command, CommandHandler, DeviceInfo, Driver, Error, Event,
    InstallOptions, Method, NetworkType, RawResponse, Rotation, ToastDuration, TransportError,
    WifiOptions,
};
use serde_json::{Value, json};

const TIMEOUT: Duration = Duration::from_secs(2);

struct Exchange {
    method: Method,
    path: &'static str,
    query: Vec<(&'static str, &'static str)>,
    body: Option<Value>,
    timeout: Duration,
    response: RawResponse,
}

fn get(path: &'static str, response: Value) -> Exchange {
    Exchange {
        method: Method::Get,
        path,
        query: vec![],
        body: None,
        timeout: TIMEOUT,
        response: RawResponse {
            status: 200,
            headers: vec![],
            body: serde_json::to_vec(&response).unwrap(),
        },
    }
}

fn post(path: &'static str, body: Value, response: Value) -> Exchange {
    Exchange {
        method: Method::Post,
        body: Some(body),
        ..get(path, response)
    }
}

struct Fake(RefCell<VecDeque<Exchange>>);

impl Fake {
    fn new(script: impl Into<VecDeque<Exchange>>) -> Self {
        Self(RefCell::new(script.into()))
    }

    fn driver(&self) -> Driver<'_> {
        Driver::with_handler(self, TIMEOUT)
    }

    fn finish(&self) {
        assert!(self.0.borrow().is_empty(), "expected more requests");
    }
}

impl CommandHandler for Fake {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        let expected = self.0.borrow_mut().pop_front().expect("unexpected request");
        assert_eq!(command.method, expected.method);
        assert_eq!(command.path, expected.path);
        assert!(
            command
                .query
                .iter()
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .eq(expected.query)
        );
        let body = command
            .body
            .as_deref()
            .map(|body| serde_json::from_slice::<Value>(body).unwrap());
        assert_eq!(body, expected.body);
        assert_eq!(command.timeout, expected.timeout);
        Ok(expected.response)
    }
}

fn data(value: Value) -> Value {
    json!({"success": true, "data": value})
}

fn no_data() -> Value {
    json!({"success": true})
}

#[test]
fn application_contracts_and_install_timeout() {
    let fake = Fake::new([
        post(
            "/app/info",
            json!({"packageName": "com.example.app", "shouldDumpInfo": false}),
            data(json!({
                "packageName": "com.example.app", "applicationName": "Example", "uid": 10234,
                "activities": ["com.example.app.MainActivity"], "services": ["com.example.app.SyncService"],
                "futureField": true
            })),
        ),
        post(
            "/app/info",
            json!({"packageName": "com.example.app"}),
            data(
                json!({"packageName": "com.example.app", "applicationName": "Example", "uid": 10234}),
            ),
        ),
        post(
            "/app/info",
            json!({"packageName": "com.example.app", "shouldDumpInfo": true}),
            data(json!({
                "packageName": "com.example.app", "applicationName": "Example", "uid": 10234, "dumpInfo": "diagnostics"
            })),
        ),
        get(
            "/app/packages",
            data(json!(["com.android.settings", "com.example.app"])),
        ),
        Exchange {
            timeout: Duration::from_secs(180),
            ..post(
                "/app/install",
                json!({
                    "apkPath": "/sdcard/app.apk", "reinstall": true, "allowDowngrade": false, "userId": 0, "grantPermissions": true
                }),
                no_data(),
            )
        },
        Exchange {
            timeout: Duration::from_secs(120),
            ..post(
                "/app/install",
                json!({"apkPath": "/sdcard/app.xapk"}),
                no_data(),
            )
        },
    ]);
    let driver = fake.driver();
    let app = driver.app();
    assert_eq!(
        app.info("com.example.app", Some(false)).unwrap(),
        AppInfo {
            package_name: "com.example.app".into(),
            application_name: "Example".into(),
            uid: 10234,
            activities: Some(vec!["com.example.app.MainActivity".into()]),
            services: Some(vec!["com.example.app.SyncService".into()]),
            dump_info: None,
        }
    );
    let info = app.info("com.example.app", None).unwrap();
    assert!(info.activities.is_none());
    assert!(info.services.is_none());
    assert!(info.dump_info.is_none());
    assert_eq!(
        app.info("com.example.app", Some(true))
            .unwrap()
            .dump_info
            .as_deref(),
        Some("diagnostics")
    );
    assert_eq!(
        app.packages().unwrap(),
        ["com.android.settings", "com.example.app"]
    );
    app.install(
        "/sdcard/app.apk",
        InstallOptions {
            reinstall: Some(true),
            allow_downgrade: Some(false),
            user_id: Some(0),
            grant_permissions: Some(true),
            timeout: Some(Duration::from_secs(180)),
        },
    )
    .unwrap();
    app.install("/sdcard/app.xapk", InstallOptions::default())
        .unwrap();
    fake.finish();
}

#[test]
fn device_info_shell_and_source_contracts() {
    let xml = "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation=\"0\"/>";
    let fake = Fake::new([
        get(
            "/device/info",
            data(json!({"sdk": 34, "os": "14", "screenSize": "1080x2400",
            "manufacturer": "Google", "model": "Pixel 8", "product": "shiba", "brand": "google"})),
        ),
        post(
            "/device/shell",
            json!({"cmd": "getprop ro.product.model"}),
            data(json!("Pixel 8\n")),
        ),
        post("/device/shell", json!({}), data(json!(""))),
        get("/device/source", data(json!(xml))),
        Exchange {
            query: vec![("dumpInvisibleNode", "true")],
            ..get("/device/source", data(json!(xml)))
        },
    ]);
    let driver = fake.driver();
    let device = driver.device();
    assert_eq!(
        device.info().unwrap(),
        DeviceInfo {
            sdk: 34,
            os: "14".into(),
            screen_size: "1080x2400".into(),
            manufacturer: "Google".into(),
            model: "Pixel 8".into(),
            product: "shiba".into(),
            brand: "google".into(),
        }
    );
    assert_eq!(
        device.shell(Some("getprop ro.product.model")).unwrap(),
        "Pixel 8\n"
    );
    assert_eq!(device.shell(None).unwrap(), "");
    assert_eq!(device.source(None).unwrap(), xml);
    assert_eq!(device.source(Some(true)).unwrap(), xml);
    fake.finish();
}

#[test]
fn device_actions_contracts() {
    let fake = Fake::new([
        post(
            "/device/key",
            json!({"keyCode": 4, "metaState": 0}),
            data(json!(true)),
        ),
        post(
            "/device/keys",
            json!({"keyCodes": [3, 4], "metaState": 0}),
            data(json!(true)),
        ),
        post("/device/key", json!({"keyCode": 4}), data(json!(false))),
        post(
            "/device/rotation",
            json!({"rotation": 90, "displayId": 0}),
            no_data(),
        ),
        post("/device/rotation", json!({"rotation": -2}), no_data()),
        get("/device/global_action", data(json!(true))),
        Exchange {
            query: vec![("action", "1")],
            ..get("/device/global_action", data(json!(true)))
        },
        post(
            "/device/toast",
            json!({"text": "Done", "duration": 0}),
            no_data(),
        ),
    ]);
    let driver = fake.driver();
    let device = driver.device();
    assert!(device.key(4, Some(0)).unwrap());
    assert!(device.keys(&[3, 4], Some(0)).unwrap());
    assert!(!device.key(4, None).unwrap());
    device.set_rotation(Rotation::Deg90, Some(0)).unwrap();
    device.set_rotation(Rotation::Unfreeze, None).unwrap();
    assert!(device.global_action(None).unwrap());
    assert!(device.global_action(Some(1)).unwrap());
    device.toast("Done", ToastDuration::Short).unwrap();
    fake.finish();
}

#[test]
fn network_contracts() {
    let fake = Fake::new([
        post(
            "/device/network",
            json!({"networkType": "wifi", "action": "query"}),
            data(json!(true)),
        ),
        post(
            "/device/network",
            json!({"networkType": "wifi", "action": "set", "enabled": true,
            "wifiSsid": "ExampleWiFi", "wifiPassword": "secret"}),
            data(json!(true)),
        ),
        post(
            "/device/network",
            json!({"networkType": "mobile_data", "action": "set", "enabled": false}),
            data(json!(true)),
        ),
        post(
            "/device/network",
            json!({"networkType": "airplane", "action": "query"}),
            data(json!(false)),
        ),
    ]);
    let driver = fake.driver();
    let device = driver.device();
    assert!(device.query_network(NetworkType::Wifi).unwrap());
    assert!(
        device
            .set_network(
                NetworkType::Wifi,
                true,
                Some(WifiOptions {
                    ssid: Some("ExampleWiFi"),
                    password: Some("secret"),
                })
            )
            .unwrap()
    );
    assert!(
        device
            .set_network(NetworkType::MobileData, false, None)
            .unwrap()
    );
    assert!(!device.query_network(NetworkType::Airplane).unwrap());
    fake.finish();
}

#[test]
fn event_contracts_and_wait_budget() {
    let fake = Fake::new([
        post(
            "/device/event/query",
            json!({"count": 10}),
            data(json!([{"eventId": 32, "timestamp": 1234567, "queryTime": 1734880000000_i64}])),
        ),
        post(
            "/device/event/query",
            json!({"deltaTime": 300001}),
            data(json!([])),
        ),
        post(
            "/device/event/query",
            json!({"count": 0, "deltaTime": 100}),
            data(json!([])),
        ),
        Exchange {
            timeout: Duration::from_secs(10),
            ..post(
                "/device/event/wait",
                json!({"eventId": 32, "timeout": 5000}),
                data(json!(true)),
            )
        },
        Exchange {
            timeout: Duration::from_secs(605),
            ..post(
                "/device/event/wait",
                json!({"eventId": 32, "timeout": 600000}),
                data(json!(false)),
            )
        },
        Exchange {
            timeout: Duration::from_secs(30),
            ..post(
                "/device/event/wait",
                json!({"eventId": 32, "timeout": 0}),
                data(json!(false)),
            )
        },
    ]);
    let driver = fake.driver();
    let device = driver.device();
    assert_eq!(
        device.query_events(Some(10), None).unwrap(),
        [Event {
            event_id: 32,
            timestamp: 1234567,
            query_time: 1734880000000
        }]
    );
    assert!(device.query_events(None, Some(300001)).unwrap().is_empty());
    assert!(device.query_events(Some(0), Some(100)).unwrap().is_empty());
    assert!(device.wait_event(32, 5000).unwrap());
    assert!(!device.wait_event(32, 600000).unwrap());
    let driver = Driver::with_handler(&fake, Duration::from_secs(30));
    assert!(!driver.device().wait_event(32, 0).unwrap());
    fake.finish();
}

#[test]
fn clipboard_contracts_and_unsupported_clear() {
    let mut unsupported = get(
        "/device/clipboard/clear",
        json!({"success": false,
        "error": {"errorType": "FeatureNotSupportedException", "errorMessage": "Unsupported", "metadata": {"sdk": 27}}}),
    );
    unsupported.method = Method::Post;
    unsupported.response.status = 500;
    let fake = Fake::new([
        get(
            "/device/clipboard/get",
            data(json!({"dataType": "PLAIN_TEXT", "data": "hello"})),
        ),
        get("/device/clipboard/get", no_data()),
        post(
            "/device/clipboard/set",
            json!({"dataType": "URI", "data": "content://com.example.provider/item/1"}),
            data(json!(true)),
        ),
        post(
            "/device/clipboard/set",
            json!({"dataType": "PLAIN_TEXT", "data": "héllo"}),
            data(json!(false)),
        ),
        Exchange {
            method: Method::Post,
            ..get("/device/clipboard/clear", no_data())
        },
        unsupported,
    ]);
    let driver = fake.driver();
    let clipboard = driver.clipboard();
    let item = clipboard.get().unwrap().unwrap();
    assert_eq!(item.data_type, ClipboardDataType::PlainText);
    assert_eq!(item.data, "hello");
    assert!(clipboard.get().unwrap().is_none());
    assert!(
        clipboard
            .set(
                ClipboardDataType::Uri,
                "content://com.example.provider/item/1"
            )
            .unwrap()
    );
    assert!(
        !clipboard
            .set(ClipboardDataType::PlainText, "héllo")
            .unwrap()
    );
    clipboard.clear().unwrap();
    let Error::FeatureNotSupported(details) = clipboard.clear().unwrap_err() else {
        panic!("expected unsupported feature error");
    };
    assert_eq!(details.status, 500);
    assert_eq!(details.error_type, "FeatureNotSupportedException");
    assert_eq!(details.message, "Unsupported");
    assert_eq!(details.metadata.unwrap()["sdk"], 27);
    fake.finish();
}

#[test]
fn invalid_inputs_do_not_reach_the_handler() {
    let fake = Fake::new([]);
    let driver = fake.driver();
    let app = driver.app();
    let device = driver.device();
    assert!(matches!(
        app.install("/sdcard/app.zip", InstallOptions::default()),
        Err(Error::InvalidRequest(_))
    ));
    assert!(matches!(
        app.install(
            "/sdcard/app.apk",
            InstallOptions {
                user_id: Some(-1),
                ..InstallOptions::default()
            }
        ),
        Err(Error::InvalidRequest(_))
    ));
    for (count, delta_time_ms) in [(None, None), (Some(-1), None), (None, Some(-1))] {
        assert!(matches!(
            device.query_events(count, delta_time_ms),
            Err(Error::InvalidRequest(_))
        ));
    }
    for timeout_ms in [-1, 600001] {
        assert!(matches!(
            device.wait_event(32, timeout_ms),
            Err(Error::InvalidRequest(_))
        ));
    }
    fake.finish();
}

#[test]
fn missing_required_data_is_not_an_empty_result() {
    let fake = Fake::new([get("/app/packages", no_data())]);
    assert!(matches!(
        fake.driver().app().packages(),
        Err(Error::InvalidResponse { status: 200, .. })
    ));
    fake.finish();
}
