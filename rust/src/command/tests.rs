use std::{sync::Mutex, time::Duration};

use serde::Serialize;

use super::{
    Executor, MAX_BODY, Route,
    routes::{APP_INSTALL as INSTALL, APP_PACKAGES as PACKAGES},
    serialize_body,
    version::SDK_API_VERSION,
};
use crate::{Command, CommandHandler, Error, Method, RawResponse, TransportError};

struct Fake {
    commands: Mutex<Vec<Command>>,
    headers: Vec<(String, Vec<u8>)>,
    body: &'static [u8],
}

impl CommandHandler for Fake {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        self.commands.lock().unwrap().push(command.clone());
        Ok(RawResponse {
            status: 200,
            headers: self.headers.clone(),
            body: self.body.to_vec(),
        })
    }
}

fn fake(body: &'static [u8]) -> Fake {
    Fake {
        commands: Mutex::default(),
        headers: vec![("X-Api-Version".into(), SDK_API_VERSION.as_bytes().to_vec())],
        body,
    }
}

#[test]
fn decodes_typed_data_and_ignores_unknown_envelope_fields() {
    let handler =
        fake(br#"{"success":true,"data":["com.android.settings","com.example.app"],"future":42}"#);
    let timeout = Duration::from_secs(3);
    let executor = Executor::borrowed(&handler, timeout);
    let data: Option<Vec<String>> = executor.json(PACKAGES, &[], &[], None::<&()>).unwrap();
    assert_eq!(data.unwrap(), ["com.android.settings", "com.example.app"]);
    assert_eq!(
        *handler.commands.lock().unwrap(),
        [Command {
            method: Method::Get,
            path: "/app/packages".into(),
            query: Vec::new(),
            body: None,
            timeout,
        }]
    );
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Install<'a> {
    apk_path: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    reinstall: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_downgrade: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_id: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    grant_permissions: Option<bool>,
}

#[test]
fn serializes_protocol_fixture_and_handles_missing_data() {
    let handler = fake(br#"{"success":true}"#);
    let timeout = Duration::from_secs(60);
    let executor = Executor::borrowed(&handler, timeout);
    let mut install = Install {
        apk_path: "/sdcard/app.apk",
        reinstall: Some(true),
        allow_downgrade: Some(false),
        user_id: Some(0),
        grant_permissions: Some(true),
    };
    assert_eq!(
        executor
            .json::<()>(INSTALL, &[], &[], Some(&install))
            .unwrap(),
        None
    );
    install.apk_path = "/sdcard/café.apk";
    install.reinstall = None;
    install.user_id = None;
    executor
        .json::<()>(INSTALL, &[], &[], Some(&install))
        .unwrap();
    let commands = handler.commands.lock().unwrap();
    assert_eq!(commands[0], Command {
        method: Method::Post, path: "/app/install".into(), query: Vec::new(),
        body: Some(br#"{"apkPath":"/sdcard/app.apk","reinstall":true,"allowDowngrade":false,"userId":0,"grantPermissions":true}"#.to_vec()), timeout,
    });
    assert_eq!(
        commands[1].body.as_deref(),
        Some(
            r#"{"apkPath":"/sdcard/café.apk","allowDowngrade":false,"grantPermissions":true}"#
                .as_bytes()
        )
    );
}

#[test]
fn encodes_path_and_ordered_query_pairs_independently() {
    let handler = fake(br#"{"success":true,"data":3}"#);
    let executor = Executor::borrowed(&handler, Duration::from_secs(1));
    let route = Route {
        method: Method::Get,
        template: "/elements/:id/children",
    };
    let data: Option<u32> = executor
        .json(
            route,
            &["é /?#%"],
            &[("query", "count"), ("q+", "a b&=+%é"), ("q+", "")],
            None::<&()>,
        )
        .unwrap();
    assert_eq!(data, Some(3));
    let commands = handler.commands.lock().unwrap();
    assert_eq!(commands[0].path, "/elements/%C3%A9%20%2F%3F%23%25/children");
    assert_eq!(
        commands[0].query,
        [
            ("query".into(), "count".into()),
            ("q%2B".into(), "a%20b%26%3D%2B%25%C3%A9".into()),
            ("q%2B".into(), "".into()),
        ]
    );
}

#[test]
fn enforces_body_limit_in_bytes_before_delivery() {
    let exact = "é".repeat((MAX_BODY - 2) / 2);
    assert_eq!(serialize_body(&exact).unwrap().len(), MAX_BODY);
    let handler = fake(br#"{"success":true}"#);
    let executor = Executor::borrowed(&handler, Duration::from_secs(1));
    assert!(matches!(
        executor.json::<()>(INSTALL, &[], &[], Some(&(exact + "x"))),
        Err(Error::InvalidRequest(_))
    ));
    assert!(handler.commands.lock().unwrap().is_empty());
}

#[test]
fn rejects_non_json_and_wrong_data_types() {
    for body in [b"not JSON".as_slice(), br#"{"success":true,"data":false}"#] {
        let handler = fake(body);
        let executor = Executor::borrowed(&handler, Duration::from_secs(1));
        assert!(matches!(
            executor.json::<Vec<String>>(PACKAGES, &[], &[], None::<&()>),
            Err(Error::InvalidResponse { status: 200, .. })
        ));
    }
}

#[test]
fn enforces_semver_api_version_header_on_non_ping_routes() {
    let mut handler = fake(br#"{"success":true}"#);
    handler.headers = vec![("x-api-version".into(), b"0.1.3+build.7".to_vec())];
    let executor = Executor::borrowed(&handler, Duration::from_secs(1));
    assert_eq!(
        executor
            .json::<()>(PACKAGES, &[], &[], None::<&()>)
            .unwrap(),
        None
    );
    assert_eq!(executor.api_version().as_deref(), Some("0.1.3+build.7"));

    for bad in [None, Some("0.1"), Some("0.2.0"), Some("0.1.1-alpha.1")] {
        let mut handler = fake(b"not JSON");
        handler.headers = bad
            .map(|v| vec![("X-Api-Version".into(), v.as_bytes().to_vec())])
            .unwrap_or_default();
        let executor = Executor::borrowed(&handler, Duration::from_secs(1));
        let err = executor
            .json::<()>(PACKAGES, &[], &[], None::<&()>)
            .unwrap_err();
        assert!(matches!(
            err,
            Error::MismatchApiVersion {
                ref reported,
                ref min_supported,
                ref max_supported,
            } if reported.as_deref() == bad
                && min_supported == SDK_API_VERSION
                && max_supported == "0.2.0"
        ));
        assert_eq!(executor.api_version().as_deref(), bad);
    }
}
