use std::{collections::BTreeMap, fmt};

use serde::{Deserialize, Serialize};

use crate::{By, Driver, Error, command::Executor};

use super::gestures::{click_duration, validate_speed};

/// An attribute supported by the element query and selector APIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElementAttribute {
    /// Node index (`index`).
    Index,
    /// Class name (`class`).
    Class,
    /// Package name (`package`).
    Package,
    /// View resource ID (`resource-id`).
    ResourceId,
    /// Node text (`text`).
    Text,
    /// Hint text (`hint`).
    Hint,
    /// Content description (`content-desc`).
    ContentDesc,
    /// Bounds formatted as `[left,top][right,bottom]` (`bounds`).
    Bounds,
    /// Whether the node is checkable (`checkable`).
    Checkable,
    /// Whether the node is checked (`checked`).
    Checked,
    /// Whether the node is clickable (`clickable`).
    Clickable,
    /// Whether the node is enabled (`enabled`).
    Enabled,
    /// Whether the node is focusable (`focusable`).
    Focusable,
    /// Whether the node is focused (`focused`).
    Focused,
    /// Whether the node is long-clickable (`long-clickable`).
    LongClickable,
    /// Whether the node is a password field (`password`).
    Password,
    /// Whether the node is scrollable (`scrollable`).
    Scrollable,
    /// Whether the node is selected (`selected`).
    Selected,
    /// Whether the node is visible to the user (`displayed`).
    Displayed,
}

impl ElementAttribute {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Index => "index",
            Self::Class => "class",
            Self::Package => "package",
            Self::ResourceId => "resource-id",
            Self::Text => "text",
            Self::Hint => "hint",
            Self::ContentDesc => "content-desc",
            Self::Bounds => "bounds",
            Self::Checkable => "checkable",
            Self::Checked => "checked",
            Self::Clickable => "clickable",
            Self::Enabled => "enabled",
            Self::Focusable => "focusable",
            Self::Focused => "focused",
            Self::LongClickable => "long-clickable",
            Self::Password => "password",
            Self::Scrollable => "scrollable",
            Self::Selected => "selected",
            Self::Displayed => "displayed",
        }
    }
}

/// A non-null attribute value returned by the server.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(untagged)]
pub enum AttributeValue {
    /// An integer, such as the node index.
    Integer(i32),
    /// A string, including text and the formatted bounds.
    String(String),
    /// A boolean flag, such as whether the node is enabled.
    Boolean(bool),
}

/// Direction of an element swipe or fling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Direction {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Up.
    Up,
    /// Down.
    Down,
}

/// Destination for dragging an element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DragDestination<'a> {
    /// The ID of a destination element on the same server.
    Element(&'a str),
    /// An absolute screen point.
    Coordinates {
        /// Destination X coordinate.
        x: i32,
        /// Destination Y coordinate.
        y: i32,
    },
}

/// A supported argument value for an Android accessibility node action.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum NodeActionArg {
    /// String argument (`CharSequence`).
    String(String),
    /// 32-bit integer argument (`int`).
    Integer(i32),
    /// Boolean argument (`boolean`).
    Boolean(bool),
}

/// A handle to an element in the server's cache. A handle may become invalid
/// if its ID is evicted; the SDK does not automatically find the element again.
pub struct Element<'driver, 'handler> {
    executor: &'driver Executor<'handler>,
    id: String,
}

impl fmt::Debug for Element<'_, '_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Element")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl<'handler> Driver<'handler> {
    /// Creates an element handle for a server-cached element ID without issuing a request.
    pub fn element(&self, id: impl Into<String>) -> Element<'_, 'handler> {
        Element::new(&self.executor, id.into())
    }

    /// Finds the first matching element. Returns an element-not-found error if there is no match.
    pub fn find_element(&self, by: &By) -> Result<Element<'_, 'handler>, Error> {
        find_one(&self.executor, None, by)
    }

    /// Finds all matching elements. The returned list may be empty.
    pub fn find_elements(&self, by: &By) -> Result<Vec<Element<'_, 'handler>>, Error> {
        find_all(&self.executor, None, by)
    }
}

impl<'driver, 'handler> Element<'driver, 'handler> {
    fn new(executor: &'driver Executor<'handler>, id: String) -> Self {
        Self { executor, id }
    }

    /// Returns the server-assigned element ID without issuing a request.
    pub fn id(&self) -> &str {
        &self.id
    }

    /// Finds the first matching descendant. Returns an element-not-found error if there is no match.
    pub fn find_element(&self, by: &By) -> Result<Self, Error> {
        find_one(self.executor, Some(self.id()), by)
    }

    /// Finds all matching descendants. The returned list may be empty.
    pub fn find_elements(&self, by: &By) -> Result<Vec<Self>, Error> {
        find_all(self.executor, Some(self.id()), by)
    }

    /// Returns all direct children.
    pub fn children(&self) -> Result<Vec<Self>, Error> {
        let children = self.executor.execute(endpoint::children(self.id()))?;
        Ok(children
            .into_iter()
            .map(|child| Self::new(self.executor, child.id))
            .collect())
    }

    /// Returns a direct child at a zero-based index. The server rejects invalid indices.
    pub fn child(&self, index: i32) -> Result<Self, Error> {
        let [child] = self.executor.execute(endpoint::child(self.id(), index))?;
        Ok(Self::new(self.executor, child.id))
    }

    /// Returns the number of direct children without fetching their IDs.
    pub fn child_count(&self) -> Result<i32, Error> {
        self.executor.execute(endpoint::child_count(self.id()))
    }

    /// Returns a handle to the cached parent, or `None` if there is no parent.
    pub fn get_parent(&self) -> Result<Option<Self>, Error> {
        let parent = self.executor.execute(endpoint::parent(self.id()))?;
        Ok(parent.map(|id| Self::new(self.executor, id)))
    }

    /// Asks the server to refresh this cached node and returns its result.
    pub fn refresh(&self) -> Result<bool, Error> {
        self.executor.execute(endpoint::refresh(self.id()))
    }

    /// Removes this node from the server cache.
    pub fn delete(&self) -> Result<(), Error> {
        self.executor.execute(endpoint::delete(self.id()))
    }

    /// Reads a single attribute, or returns `None` if the server has no value.
    pub fn get_attribute(
        &self,
        attribute: ElementAttribute,
    ) -> Result<Option<AttributeValue>, Error> {
        self.executor
            .execute(endpoint::attribute(self.id(), attribute))
    }

    /// Taps the element or holds for the supplied duration in milliseconds.
    /// Offsets are relative to the center and clamped by the server.
    pub fn click(
        &self,
        x_offset: Option<i32>,
        y_offset: Option<i32>,
        duration_ms: Option<i64>,
    ) -> Result<(), Error> {
        let duration = click_duration(duration_ms)?;
        self.executor.execute(endpoint::click(
            self.id(),
            x_offset,
            y_offset,
            duration_ms,
            duration,
        ))
    }

    /// Taps the element twice, 300 milliseconds apart, with optional center offsets.
    pub fn double_click(&self, x_offset: Option<i32>, y_offset: Option<i32>) -> Result<(), Error> {
        self.executor
            .execute(endpoint::double_click(self.id(), x_offset, y_offset))
    }

    /// Drags the element to another element or a screen point.
    /// Speed is optional and is measured in pixels per second.
    pub fn drag(
        &self,
        destination: DragDestination<'_>,
        speed_px_per_sec: Option<i32>,
    ) -> Result<(), Error> {
        validate_speed(speed_px_per_sec)?;
        self.executor
            .execute(endpoint::drag(self.id(), destination, speed_px_per_sec))
    }

    /// Swipes in the given direction with a distance ratio of at least 1.0.
    /// Speed is optional and is measured in pixels per second.
    pub fn swipe(
        &self,
        direction: Direction,
        percent: f32,
        speed_px_per_sec: Option<i32>,
    ) -> Result<(), Error> {
        validate_motion(percent, 1.0, speed_px_per_sec)?;
        self.executor.execute(endpoint::swipe(
            self.id(),
            direction,
            percent,
            speed_px_per_sec,
        ))
    }

    /// Flings in the given direction and returns whether more content remains.
    /// The server checks the supplied speed (pixels per second) against the device minimum.
    pub fn fling(
        &self,
        direction: Direction,
        speed_px_per_sec: Option<i32>,
    ) -> Result<bool, Error> {
        validate_speed(speed_px_per_sec)?;
        self.executor
            .execute(endpoint::fling(self.id(), direction, speed_px_per_sec))
    }

    /// Pinches outward by a nonnegative distance ratio at an optional speed in pixels per second.
    pub fn pinch_open(&self, percent: f32, speed_px_per_sec: Option<i32>) -> Result<(), Error> {
        validate_motion(percent, 0.0, speed_px_per_sec)?;
        self.executor
            .execute(endpoint::pinch(self.id(), true, percent, speed_px_per_sec))
    }

    /// Pinches inward by a nonnegative distance ratio at an optional speed in pixels per second.
    pub fn pinch_close(&self, percent: f32, speed_px_per_sec: Option<i32>) -> Result<(), Error> {
        validate_motion(percent, 0.0, speed_px_per_sec)?;
        self.executor
            .execute(endpoint::pinch(self.id(), false, percent, speed_px_per_sec))
    }

    /// Sets the element's text, or appends when append mode is enabled. The default is replace.
    pub fn text(&self, text: &str, is_append_mode: Option<bool>) -> Result<(), Error> {
        self.executor
            .execute(endpoint::text(self.id(), text, is_append_mode))
    }

    /// Performs an Android accessibility node action using its raw integer constant.
    /// Pass an empty map for an action without arguments.
    pub fn action(
        &self,
        action: i32,
        args: &BTreeMap<String, NodeActionArg>,
    ) -> Result<bool, Error> {
        self.executor
            .execute(endpoint::action(self.id(), action, args))
    }
}

fn validate_motion(percent: f32, minimum: f32, speed_px_per_sec: Option<i32>) -> Result<(), Error> {
    if !percent.is_finite() || percent < minimum {
        return Err(Error::InvalidRequest(format!(
            "percent must be finite and at least {minimum}"
        )));
    }
    validate_speed(speed_px_per_sec)
}

fn find_one<'driver, 'handler>(
    executor: &'driver Executor<'handler>,
    scope: Option<&str>,
    by: &By,
) -> Result<Element<'driver, 'handler>, Error> {
    by.validate()?;
    executor
        .execute(endpoint::find_one(scope, by))?
        .map(|found| Element::new(executor, found.id))
        .ok_or(Error::ElementNotFound)
}

fn find_all<'driver, 'handler>(
    executor: &'driver Executor<'handler>,
    scope: Option<&str>,
    by: &By,
) -> Result<Vec<Element<'driver, 'handler>>, Error> {
    by.validate()?;
    Ok(executor
        .execute(endpoint::find_all(scope, by))?
        .into_iter()
        .map(|found| Element::new(executor, found.id))
        .collect())
}

mod endpoint {
    use super::{
        AttributeValue, BTreeMap, By, Direction, DragDestination, ElementAttribute, NodeActionArg,
    };
    use crate::{
        Error, RawResponse,
        command::{
            decode_envelope, decode_required, decode_void,
            routes::{self, Request, Route, Timeout, with_optional},
        },
        driver::{
            gestures::{DOUBLE_CLICK_TIME, with_margin},
            locator::Locator,
        },
    };
    use serde::Deserialize;
    use serde_json::{Value, json};
    use std::time::Duration;

    #[derive(Deserialize)]
    pub(super) struct ElementModel {
        #[serde(rename = "elementId")]
        pub(super) id: String,
    }

    pub(super) fn find_one(scope: Option<&str>, by: &By) -> Request<Option<ElementModel>> {
        search(
            scope,
            by,
            routes::FIND_ONE,
            routes::FIND_ONE_SCOPED,
            |response| {
                let mut found: Vec<ElementModel> = decode_required(response)?;
                if found.len() > 1 {
                    return Err(Error::InvalidResponse {
                        status: response.status,
                        reason: "single-element search returned more than one element",
                    });
                }
                Ok(found.pop())
            },
        )
    }

    pub(super) fn find_all(scope: Option<&str>, by: &By) -> Request<Vec<ElementModel>> {
        search(
            scope,
            by,
            routes::FIND_ALL,
            routes::FIND_ALL_SCOPED,
            decode_required,
        )
    }

    fn search<T>(
        scope: Option<&str>,
        by: &By,
        root: Route,
        scoped: Route,
        decode: fn(&RawResponse) -> Result<T, Error>,
    ) -> Request<T> {
        let body = match &by.locator {
            Locator::XPath(value) => json!({"locator": "xpath", "value": value}),
            Locator::Selector(rules, match_type) => {
                let rules: Vec<_> = rules.iter().map(|rule| json!({
                    "attribute": rule.attribute.as_str(), "value": rule.value, "strategy": rule.strategy,
                })).collect();
                with_optional(
                    json!({"locator": "selector", "value": rules}),
                    [("selectorMatchType", match_type.map(|mode| json!(mode)))],
                )
            }
        };
        let body = with_optional(
            body,
            [
                ("timeout", by.timeout_secs.map(Value::from)),
                (
                    "findInvisibleElement",
                    by.find_invisible_element.map(Value::from),
                ),
            ],
        );
        let mut request = Request::new(
            if scope.is_some() { scoped } else { root },
            Some(body),
            decode,
        );
        if let Some(id) = scope {
            request.push_path(id);
        }
        if let Some(seconds) = by.timeout_secs {
            request.set_timeout(Timeout::AtLeast(Duration::from_secs(
                u64::from(seconds) + 5,
            )));
        }
        request
    }

    enum ChildrenQuery {
        All,
        At(i32),
        Count,
    }

    pub(super) fn children(id: &str) -> Request<Vec<ElementModel>> {
        children_request(id, ChildrenQuery::All, decode_required)
    }

    pub(super) fn child(id: &str, index: i32) -> Request<[ElementModel; 1]> {
        children_request(id, ChildrenQuery::At(index), decode_required)
    }

    pub(super) fn child_count(id: &str) -> Request<i32> {
        children_request(id, ChildrenQuery::Count, decode_required)
    }

    fn children_request<T>(
        id: &str,
        query: ChildrenQuery,
        decode: fn(&RawResponse) -> Result<T, Error>,
    ) -> Request<T> {
        let mut request = element_request(routes::CHILDREN, id, decode);
        let mode = match query {
            ChildrenQuery::All => "get_all",
            ChildrenQuery::At(_) => "get",
            ChildrenQuery::Count => "count",
        };
        request.push_query("query", mode);
        if let ChildrenQuery::At(index) = query {
            request.push_query("index", index.to_string());
        }
        request
    }

    pub(super) fn parent(id: &str) -> Request<Option<String>> {
        element_request(routes::PARENT, id, decode_envelope)
    }

    pub(super) fn refresh(id: &str) -> Request<bool> {
        element_request(routes::REFRESH, id, decode_required)
    }

    pub(super) fn delete(id: &str) -> Request<()> {
        element_request(routes::DELETE, id, decode_void)
    }

    pub(super) fn attribute(
        id: &str,
        attribute: ElementAttribute,
    ) -> Request<Option<AttributeValue>> {
        let mut request = element_request(routes::ATTRIBUTE, id, decode_envelope);
        request.push_path(attribute.as_str());
        request
    }

    fn element_request<T>(
        route: Route,
        id: &str,
        decode: fn(&RawResponse) -> Result<T, Error>,
    ) -> Request<T> {
        let mut request = Request::new(route, None, decode);
        request.push_path(id);
        request
    }

    pub(super) fn click(
        id: &str,
        x: Option<i32>,
        y: Option<i32>,
        duration_ms: Option<i64>,
        duration: Duration,
    ) -> Request<()> {
        tap(
            id,
            x,
            y,
            duration_ms,
            duration,
            [routes::ELEMENT_CLICK_GET, routes::ELEMENT_CLICK],
        )
    }

    pub(super) fn double_click(id: &str, x: Option<i32>, y: Option<i32>) -> Request<()> {
        tap(
            id,
            x,
            y,
            None,
            DOUBLE_CLICK_TIME,
            [
                routes::ELEMENT_DOUBLE_CLICK_GET,
                routes::ELEMENT_DOUBLE_CLICK,
            ],
        )
    }

    fn tap(
        id: &str,
        x: Option<i32>,
        y: Option<i32>,
        duration_ms: Option<i64>,
        duration: Duration,
        [get, post]: [Route; 2],
    ) -> Request<()> {
        let mut request = if x.is_none() && y.is_none() && duration_ms.is_none() {
            Request::new(get, None, decode_void)
        } else {
            let body = with_optional(
                json!({}),
                [
                    ("xOffset", x.map(Value::from)),
                    ("yOffset", y.map(Value::from)),
                    ("duration", duration_ms.map(Value::from)),
                ],
            );
            Request::new(post, Some(body), decode_void)
        };
        request.push_path(id);
        request.set_timeout(with_margin(duration));
        request
    }

    pub(super) fn drag(
        id: &str,
        destination: DragDestination<'_>,
        speed: Option<i32>,
    ) -> Request<()> {
        let body = match destination {
            DragDestination::Element(id) => json!({"targetElement": id}),
            DragDestination::Coordinates { x, y } => json!({"destX": x, "destY": y}),
        };
        void(id, routes::ELEMENT_DRAG, with_speed(body, speed))
    }

    pub(super) fn swipe(
        id: &str,
        direction: Direction,
        percent: f32,
        speed: Option<i32>,
    ) -> Request<()> {
        void(
            id,
            routes::ELEMENT_SWIPE,
            with_speed(json!({"direction": direction, "percent": percent}), speed),
        )
    }

    pub(super) fn fling(id: &str, direction: Direction, speed: Option<i32>) -> Request<bool> {
        let mut request = routes::required(
            routes::ELEMENT_FLING,
            Some(with_speed(json!({"direction": direction}), speed)),
        );
        request.push_path(id);
        request.set_timeout(with_margin(Duration::from_secs(5)));
        request
    }

    pub(super) fn pinch(id: &str, open: bool, percent: f32, speed: Option<i32>) -> Request<()> {
        let route = if open {
            routes::ELEMENT_PINCH_OPEN
        } else {
            routes::ELEMENT_PINCH_CLOSE
        };
        void(id, route, with_speed(json!({"percent": percent}), speed))
    }

    pub(super) fn text(id: &str, text: &str, is_append_mode: Option<bool>) -> Request<()> {
        void(
            id,
            routes::ELEMENT_TEXT,
            with_optional(
                json!({"text": text}),
                [("isAppendMode", is_append_mode.map(Value::from))],
            ),
        )
    }

    pub(super) fn action(
        id: &str,
        action: i32,
        args: &BTreeMap<String, NodeActionArg>,
    ) -> Request<bool> {
        let mut request = routes::required(
            routes::ELEMENT_ACTION,
            Some(json!({"action": action, "args": args})),
        );
        request.push_path(id);
        request
    }

    fn void(id: &str, route: Route, body: Value) -> Request<()> {
        let mut request = Request::new(route, Some(body), decode_void);
        request.push_path(id);
        request
    }

    fn with_speed(body: Value, speed: Option<i32>) -> Value {
        with_optional(body, [("speed", speed.map(Value::from))])
    }
}
