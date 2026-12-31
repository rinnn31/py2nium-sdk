use std::time::Duration;

use crate::{Error, command::Executor};

/// Coordinate-based gesture operations on the Android device, obtained from [`crate::Driver::gestures`].
pub struct Gestures<'driver, 'handler>(pub(super) &'driver Executor<'handler>);

/// Optional settings for a coordinate swipe. Unset fields use server defaults.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SwipeOptions {
    /// Speed in pixels per second, at least zero when supplied.
    pub speed_px_per_sec: Option<i32>,
    /// Target display; defaults to the display of the topmost window.
    pub display_id: Option<i32>,
    /// Set to true to drag instead of swipe.
    pub is_drag_mode: Option<bool>,
}

/// One action in a sequential touch gesture, using screen coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GestureStep {
    /// Press at the given coordinates.
    TouchDown {
        /// Screen X coordinate.
        x: i32,
        /// Screen Y coordinate.
        y: i32,
    },
    /// Move to the given coordinates.
    TouchMove {
        /// Screen X coordinate.
        x: i32,
        /// Screen Y coordinate.
        y: i32,
    },
    /// Release at the given coordinates.
    TouchUp {
        /// Screen X coordinate.
        x: i32,
        /// Screen Y coordinate.
        y: i32,
    },
    /// Wait for a nonnegative number of milliseconds.
    Wait {
        /// Wait duration in milliseconds.
        duration_ms: i32,
    },
}

impl Gestures<'_, '_> {
    /// Taps at the given coordinates, or holds for the supplied milliseconds.
    /// Omit the display ID to target the topmost window's display.
    pub fn click(
        &self,
        x: i32,
        y: i32,
        duration_ms: Option<i64>,
        display_id: Option<i32>,
    ) -> Result<(), Error> {
        let duration = click_duration(duration_ms)?;
        self.0
            .execute(endpoint::click(x, y, duration_ms, display_id, duration))
    }

    /// Taps twice at the given coordinates, 300 milliseconds apart.
    /// Omit the display ID to target the topmost window's display.
    pub fn double_click(&self, x: i32, y: i32, display_id: Option<i32>) -> Result<(), Error> {
        self.0.execute(endpoint::double_click(x, y, display_id))
    }

    /// Swipes or drags between two screen points.
    /// A positive explicit speed allows the transport timeout to account for travel time.
    pub fn swipe(
        &self,
        start: (i32, i32),
        end: (i32, i32),
        options: SwipeOptions,
    ) -> Result<(), Error> {
        validate_speed(options.speed_px_per_sec)?;
        let travel = options
            .speed_px_per_sec
            .filter(|&speed| speed > 0)
            .map(|speed| {
                let dx = f64::from(end.0) - f64::from(start.0);
                let dy = f64::from(end.1) - f64::from(start.1);
                Duration::from_secs_f64(dx.hypot(dy) / f64::from(speed))
            });
        self.0.execute(endpoint::swipe(start, end, options, travel))
    }

    /// Executes touch and wait steps in order in one command.
    pub fn perform(&self, steps: &[GestureStep]) -> Result<(), Error> {
        let mut total_wait = Duration::ZERO;
        for step in steps {
            if let GestureStep::Wait { duration_ms } = *step {
                let millis = u64::try_from(duration_ms).map_err(|_| {
                    Error::InvalidRequest("wait duration_ms must be nonnegative".into())
                })?;
                total_wait = total_wait.saturating_add(Duration::from_millis(millis));
            }
        }
        self.0.execute(endpoint::perform(steps, total_wait))
    }
}

pub(super) fn click_duration(duration_ms: Option<i64>) -> Result<Duration, Error> {
    let millis = u64::try_from(duration_ms.unwrap_or(100))
        .map_err(|_| Error::InvalidRequest("duration_ms must be nonnegative".into()))?;
    Ok(Duration::from_millis(millis))
}

pub(super) fn validate_speed(speed_px_per_sec: Option<i32>) -> Result<(), Error> {
    if speed_px_per_sec.is_some_and(|speed| speed < 0) {
        return Err(Error::InvalidRequest(
            "speed_px_per_sec must be nonnegative".into(),
        ));
    }
    Ok(())
}

mod endpoint {
    use serde_json::{Value, json};

    use super::{Duration, GestureStep, SwipeOptions};
    use crate::command::{
        decode_void,
        routes::{
            GESTURE_CLICK, GESTURE_DOUBLE_CLICK, GESTURE_PERFORM, GESTURE_SWIPE, Request, Route,
            Timeout, with_optional,
        },
    };

    pub(in crate::driver) const DOUBLE_CLICK_TIME: Duration = Duration::from_millis(500);

    pub(in crate::driver) fn with_margin(duration: Duration) -> Timeout {
        Timeout::AtLeast(duration.saturating_add(Duration::from_secs(5)))
    }

    pub(super) fn click(
        x: i32,
        y: i32,
        duration_ms: Option<i64>,
        display_id: Option<i32>,
        duration: Duration,
    ) -> Request<()> {
        void(
            GESTURE_CLICK,
            with_optional(
                json!({"x": x, "y": y}),
                [
                    ("duration", duration_ms.map(Value::from)),
                    ("displayId", display_id.map(Value::from)),
                ],
            ),
            Some(duration),
        )
    }

    pub(super) fn double_click(x: i32, y: i32, display_id: Option<i32>) -> Request<()> {
        void(
            GESTURE_DOUBLE_CLICK,
            with_optional(
                json!({"x": x, "y": y}),
                [("displayId", display_id.map(Value::from))],
            ),
            Some(DOUBLE_CLICK_TIME),
        )
    }

    pub(super) fn swipe(
        start: (i32, i32),
        end: (i32, i32),
        options: SwipeOptions,
        travel: Option<Duration>,
    ) -> Request<()> {
        let ((start_x, start_y), (end_x, end_y)) = (start, end);
        void(
            GESTURE_SWIPE,
            with_optional(
                json!({"startX": start_x, "startY": start_y, "endX": end_x, "endY": end_y}),
                [
                    ("speed", options.speed_px_per_sec.map(Value::from)),
                    ("displayId", options.display_id.map(Value::from)),
                    ("isDragMode", options.is_drag_mode.map(Value::from)),
                ],
            ),
            travel,
        )
    }

    pub(super) fn perform(steps: &[GestureStep], total_wait: Duration) -> Request<()> {
        let body = steps
            .iter()
            .map(|step| match *step {
                GestureStep::TouchDown { x, y } => json!({"action": "touch_down", "x": x, "y": y}),
                GestureStep::TouchMove { x, y } => json!({"action": "touch_move", "x": x, "y": y}),
                GestureStep::TouchUp { x, y } => json!({"action": "touch_up", "x": x, "y": y}),
                GestureStep::Wait { duration_ms } => {
                    json!({"action": "wait", "duration": duration_ms})
                }
            })
            .collect();
        void(GESTURE_PERFORM, Value::Array(body), Some(total_wait))
    }

    fn void(route: Route, body: Value, duration: Option<Duration>) -> Request<()> {
        let mut request = Request::new(route, Some(body), decode_void);
        if let Some(duration) = duration {
            request.set_timeout(with_margin(duration));
        }
        request
    }
}

pub(super) use endpoint::{DOUBLE_CLICK_TIME, with_margin};
