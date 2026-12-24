use std::fmt;

use serde::Deserialize;

use crate::{By, Driver, Error, command::Executor};

/// An attribute supported by the element query and selector APIs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ElementAttribute {
    Index,
    Class,
    Package,
    ResourceId,
    Text,
    Hint,
    ContentDesc,
    Bounds,
    Checkable,
    Checked,
    Clickable,
    Enabled,
    Focusable,
    Focused,
    LongClickable,
    Password,
    Scrollable,
    Selected,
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
        .ok_or(Error::ElementNotFound(None))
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
    use super::{AttributeValue, By, ElementAttribute};
    use crate::{
        Error, RawResponse,
        command::{
            decode_envelope, decode_required, decode_void,
            routes::{
                ATTRIBUTE, CHILDREN, DELETE, FIND_ALL, FIND_ALL_SCOPED, FIND_ONE, FIND_ONE_SCOPED,
                PARENT, REFRESH, Request, Route, Timeout, with_optional,
            },
        },
        driver::Locator,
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
        search(scope, by, FIND_ONE, FIND_ONE_SCOPED, |response| {
            let mut found: Vec<ElementModel> = decode_required(response)?;
            if found.len() > 1 {
                return Err(Error::InvalidResponse {
                    status: response.status,
                    reason: "single-element search returned more than one element",
                });
            }
            Ok(found.pop())
        })
    }

    pub(super) fn find_all(scope: Option<&str>, by: &By) -> Request<Vec<ElementModel>> {
        search(scope, by, FIND_ALL, FIND_ALL_SCOPED, decode_required)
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
        let mut request = element_request(CHILDREN, id, decode);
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
        element_request(PARENT, id, decode_envelope)
    }

    pub(super) fn refresh(id: &str) -> Request<bool> {
        element_request(REFRESH, id, decode_required)
    }

    pub(super) fn delete(id: &str) -> Request<()> {
        element_request(DELETE, id, decode_void)
    }

    pub(super) fn attribute(
        id: &str,
        attribute: ElementAttribute,
    ) -> Request<Option<AttributeValue>> {
        let mut request = element_request(ATTRIBUTE, id, decode_envelope);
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
}
