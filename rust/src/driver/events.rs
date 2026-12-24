use serde::Deserialize;

use crate::Error;

use super::Device;

/// A buffered Android accessibility event.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    /// Android accessibility event type constant.
    pub event_id: i32,
    /// Event timestamp in milliseconds of Android uptime.
    pub timestamp: i64,
    /// Query time in milliseconds since the Unix epoch.
    pub query_time: i64,
}

impl Device<'_, '_> {
    /// Queries buffered events newest first. Provide at least one nonnegative
    /// filter. Count takes precedence; the server caps lookback at 300,000 ms.
    pub fn query_events(
        &self,
        count: Option<i32>,
        delta_time_ms: Option<i32>,
    ) -> Result<Vec<Event>, Error> {
        if count.is_none() && delta_time_ms.is_none() {
            return Err(Error::InvalidRequest(
                "count or delta_time_ms is required".into(),
            ));
        }
        if count.is_some_and(|count| count < 0) || delta_time_ms.is_some_and(|ms| ms < 0) {
            return Err(Error::InvalidRequest(
                "event query filters must be nonnegative".into(),
            ));
        }
        self.0.execute(endpoint::query_events(count, delta_time_ms))
    }

    /// Waits for an Android accessibility event type, using a server timeout
    /// of 0 to 600,000 milliseconds. The transport timeout includes a margin.
    pub fn wait_event(&self, event_id: i32, timeout_ms: i32) -> Result<bool, Error> {
        if !(0..=600_000).contains(&timeout_ms) {
            return Err(Error::InvalidRequest(
                "timeout_ms must be in 0..=600000".into(),
            ));
        }
        self.0
            .execute(endpoint::wait_event(event_id, timeout_ms as u64))
    }
}

mod endpoint {
    use super::Event;
    use crate::command::routes::{
        EVENT_QUERY, EVENT_WAIT, Request, Timeout, required, with_optional,
    };
    use serde_json::{Value, json};
    use std::time::Duration;

    pub(super) fn query_events(
        count: Option<i32>,
        delta_time_ms: Option<i32>,
    ) -> Request<Vec<Event>> {
        let body = with_optional(
            json!({}),
            [
                ("count", count.map(Value::from)),
                ("deltaTime", delta_time_ms.map(Value::from)),
            ],
        );
        required(EVENT_QUERY, Some(body))
    }

    pub(super) fn wait_event(event_id: i32, timeout_ms: u64) -> Request<bool> {
        let mut request = required(
            EVENT_WAIT,
            Some(json!({"eventId": event_id, "timeout": timeout_ms})),
        );
        request.set_timeout(Timeout::AtLeast(
            Duration::from_millis(timeout_ms) + Duration::from_secs(5),
        ));
        request
    }
}
