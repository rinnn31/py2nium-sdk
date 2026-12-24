use std::{cell::Cell, io, time::Duration};

use py2nium_sdk::{
    Command, CommandHandler, Error, Method, RawResponse, ServerError, TransportError,
};
use serde_json::json;

struct FakeHandler<'a> {
    calls: Cell<usize>,
    dropped: &'a Cell<bool>,
}

impl CommandHandler for FakeHandler<'_> {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        self.calls.set(self.calls.get() + 1);
        assert_eq!(command.method, Method::Post);
        assert_eq!(command.path, "/fixture/a%2Fb");
        assert_eq!(
            command.query,
            [("q".into(), "a%20b".into()), ("q".into(), "%2B".into())]
        );
        assert_eq!(command.body.as_deref(), Some(br#"{"value":1}"#.as_slice()));
        assert_eq!(command.timeout, Duration::from_millis(750));
        Ok(RawResponse {
            status: 500,
            headers: vec![
                ("x-fixture".into(), vec![0xff]),
                ("x-fixture".into(), b"second".to_vec()),
            ],
            body: vec![0, 0xff],
        })
    }
}

impl Drop for FakeHandler<'_> {
    fn drop(&mut self) {
        self.dropped.set(true);
    }
}

struct Forwarder<'a>(&'a dyn CommandHandler);

impl CommandHandler for Forwarder<'_> {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        self.0.execute(command)
    }
}

#[test]
fn borrowed_handler_can_be_wrapped_and_returns_raw_error_response() {
    let dropped = Cell::new(false);
    let fake = FakeHandler {
        calls: Cell::new(0),
        dropped: &dropped,
    };
    let response = {
        let wrapper = Forwarder(&fake);
        let handler: &dyn CommandHandler = &wrapper;
        let command = Command {
            method: Method::Post,
            path: "/fixture/a%2Fb".into(),
            query: vec![("q".into(), "a%20b".into()), ("q".into(), "%2B".into())],
            body: Some(br#"{"value":1}"#.to_vec()),
            timeout: Duration::from_millis(750),
        };
        handler.execute(&command).unwrap()
    };

    assert_eq!(fake.calls.get(), 1);
    assert!(!dropped.get());
    drop(fake);
    assert!(dropped.get());
    assert_eq!(response.status, 500);
    assert_eq!(
        response.headers,
        [
            ("x-fixture".into(), vec![0xff]),
            ("x-fixture".into(), b"second".to_vec())
        ]
    );
    assert_eq!(response.body, [0, 0xff]);
}

struct TimeoutHandler;

impl CommandHandler for TimeoutHandler {
    fn execute(&self, command: &Command) -> Result<RawResponse, TransportError> {
        assert_eq!(command.method, Method::Get);
        assert!(command.body.is_none());
        Err(io::Error::from(io::ErrorKind::TimedOut).into())
    }
}

#[test]
fn handler_failure_converts_to_sdk_transport_error() {
    let result = TimeoutHandler.execute(&Command {
        method: Method::Get,
        path: "/fixture".into(),
        query: Vec::new(),
        body: None,
        timeout: Duration::from_secs(1),
    });
    let error = Error::from(result.unwrap_err());
    assert!(error.server_error().is_none());
    assert!(matches!(error, Error::Transport(error) if error.0.kind() == io::ErrorKind::TimedOut));
    assert!(
        Error::InvalidRequest("bad input".into())
            .server_error()
            .is_none()
    );
}

#[test]
fn server_variants_preserve_wire_details_without_classifying_responses() {
    type ServerVariant = fn(ServerError) -> Error;
    let cases: [(ServerVariant, u16, &str); 6] = [
        (Error::InvalidInput, 400, "InvalidInputException"),
        (Error::UnknownPath, 404, "UnknowPathException"),
        (
            |details| Error::ElementNotFound(Some(details)),
            500,
            "ElementNotFoundException",
        ),
        (
            Error::FeatureNotSupported,
            500,
            "FeatureNotSupportedException",
        ),
        (Error::ServerError, 500, "ScreenshotException"),
        (Error::UnknownServer, 404, "UnrecognizedException"),
    ];
    for (variant, status, wire_type) in cases {
        let details = ServerError {
            status,
            error_type: format!("example.{wire_type}"),
            message: "original server message".into(),
            metadata: Some(
                [("context".into(), json!([1, null, {"nested": true}]))]
                    .into_iter()
                    .collect(),
            ),
        };
        let error = variant(details.clone());
        assert_eq!(error.server_error(), Some(&details));
        assert!(!error.to_string().contains(&details.message));
    }
}
