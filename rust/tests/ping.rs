use std::{cell::Cell, io, time::Duration};

use py2nium_sdk::{Command, CommandHandler, Driver, Error, Method, RawResponse, TransportError};
use serde_json::json;

const TIMEOUT: Duration = Duration::from_millis(750);

fn response(status: u16, body: &[u8]) -> RawResponse {
    RawResponse {
        status,
        headers: Vec::new(),
        body: body.to_vec(),
    }
}

struct Fake(Cell<Option<Result<RawResponse, TransportError>>>);

impl CommandHandler for Fake {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        assert_eq!(
            *command,
            Command {
                method: Method::Get,
                path: "/ping".into(),
                query: Vec::new(),
                body: None,
                timeout: TIMEOUT,
            }
        );
        self.0.take().expect("ping must issue exactly one command")
    }
}

#[test]
fn ping_checks_exact_body_and_records_latest_version() {
    let mut pong = response(200, b"pong");
    pong.headers
        .push(("x-aPi-vErSiOn".into(), b"vNext".to_vec()));
    let fake = Fake(Cell::new(Some(Ok(pong))));
    let driver = Driver::with_handler(&fake, TIMEOUT);
    assert_eq!(driver.api_version(), None);
    assert!(driver.ping().unwrap());
    assert_eq!(driver.api_version().as_deref(), Some("vNext"));
    fake.0.set(Some(Ok(response(200, b"pong\n"))));
    assert!(!driver.ping().unwrap());
    assert_eq!(driver.api_version().as_deref(), Some("vNext"));
    fake.0.set(Some(Ok(response(200, &[0xff]))));
    assert!(!driver.ping().unwrap());
}

#[test]
fn ping_maps_errors_by_simple_class_name_and_preserves_details() {
    for (case, status, name) in [
        (0, 400, "InvalidInputException"),
        (4, 500, "ElementNotFoundException"),
        (5, 500, "FeatureNotSupportedException"),
        (1, 500, "ScreenshotException"),
        (1, 500, "UnrecognizedException"),
        (0, 500, "InvalidInputException"),
        (2, 500, "UnknowPathException"),
        (2, 404, "UnknowPathException"),
        (3, 404, "UnknownPathException"),
    ] {
        let qualified = format!("example.server.{name}");
        let metadata = json!({"nested": [1, null, {"value": true}]});
        let body = serde_json::to_vec(&json!({"success": false, "error": {
            "errorType": qualified, "errorMessage": "original message", "metadata": metadata,
            "futureField": true,
        }}))
        .unwrap();
        let mut raw = response(status, &body);
        raw.headers
            .push(("X-Api-Version".into(), b"error-build".to_vec()));
        let fake = Fake(Cell::new(Some(Ok(raw))));
        let driver = Driver::with_handler(&fake, TIMEOUT);
        let error = driver.ping().unwrap_err();
        assert!(matches!(
            (case, &error),
            (0, Error::InvalidInput(_))
                | (1, Error::ServerError(_))
                | (2, Error::UnknownPath(_))
                | (3, Error::UnknownServer(_))
                | (4, Error::ElementNotFound(Some(_)))
                | (5, Error::FeatureNotSupported(_))
        ));
        let details = error.server_error().unwrap();
        assert_eq!(details.status, status);
        assert_eq!(details.error_type, qualified);
        assert_eq!(details.message, "original message");
        assert_eq!(details.metadata.as_ref(), metadata.as_object());
        assert_eq!(driver.api_version().as_deref(), Some("error-build"));
    }
}

#[test]
fn ping_rejects_unsuccessful_non_envelopes_and_propagates_transport_failure() {
    for body in [
        b"pong".as_slice(),
        br#"{"success":true}"#,
        br#"{"success":false}"#,
    ] {
        let fake = Fake(Cell::new(Some(Ok(response(502, body)))));
        assert!(matches!(
            Driver::with_handler(&fake, TIMEOUT).ping(),
            Err(Error::InvalidResponse { status: 502, .. })
        ));
    }
    let error = io::Error::from(io::ErrorKind::TimedOut);
    let fake = Fake(Cell::new(Some(Err(error.into()))));
    assert!(
        matches!(Driver::with_handler(&fake, TIMEOUT).ping(), Err(Error::Transport(error)) if error.0.kind() == io::ErrorKind::TimedOut)
    );
}

#[test]
fn server_error_without_error_message_defaults_to_empty_string() {
    for body in [
        br#"{"success":false,"error":{"errorType":"NullPointerException"}}"#.as_slice(),
        br#"{"success":false,"error":{"errorType":"NullPointerException","errorMessage":null}}"#,
    ] {
        let fake = Fake(Cell::new(Some(Ok(response(500, body)))));
        let error = Driver::with_handler(&fake, TIMEOUT).ping().unwrap_err();
        assert!(matches!(error, Error::ServerError(_)));
        let details = error.server_error().unwrap();
        assert_eq!(details.status, 500);
        assert_eq!(details.error_type, "NullPointerException");
        assert_eq!(details.message, "");
    }
}
