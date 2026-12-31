use serde::Serialize;

use crate::{ElementAttribute, Error};

/// How the server combines selector rules. The server defaults to matching all rules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectorMatchType {
    /// All rules must match.
    MatchAll,
    /// At least one rule must match.
    MatchAny,
}

/// How the server compares an element attribute to a selector rule's value.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum SelectorStrategy {
    /// Compare the entire value for equality.
    Equals,
    /// Match a substring.
    Contains,
    /// Match a prefix.
    StartsWith,
    /// Match a suffix.
    EndsWith,
    /// Match the entire value against a Java regular expression.
    Pattern,
}

/// One attribute comparison in a selector locator.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SelectorRule {
    /// Attribute to compare.
    pub attribute: ElementAttribute,
    /// Target value. Selector values are strings even for numeric or boolean attributes.
    pub value: String,
    /// Server-side comparison strategy.
    pub strategy: SelectorStrategy,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Locator {
    XPath(String),
    Selector(Vec<SelectorRule>, Option<SelectorMatchType>),
}

/// An XPath or selector locator with optional search settings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct By {
    pub(super) locator: Locator,
    pub(super) timeout_secs: Option<u32>,
    pub(super) find_invisible_element: Option<bool>,
}

impl By {
    /// Creates an XPath locator with server-default search settings.
    pub fn xpath(value: impl Into<String>) -> Self {
        Self::new(Locator::XPath(value.into()))
    }

    /// Creates a selector locator with server-default search settings.
    pub fn selector(rules: impl Into<Vec<SelectorRule>>) -> Self {
        Self::new(Locator::Selector(rules.into(), None))
    }

    fn new(locator: Locator) -> Self {
        Self {
            locator,
            timeout_secs: None,
            find_invisible_element: None,
        }
    }

    /// Sets how selector rules are combined. This has no effect on XPath locators.
    #[must_use]
    pub fn with_selector_match_type(mut self, match_type: SelectorMatchType) -> Self {
        if let Locator::Selector(_, mode) = &mut self.locator {
            *mode = Some(match_type);
        }
        self
    }

    /// Sets the server-side wait in seconds (0–60,000). Searches reject out-of-range values.
    #[must_use]
    pub fn with_timeout_secs(mut self, timeout_secs: u32) -> Self {
        self.timeout_secs = Some(timeout_secs);
        self
    }

    /// Sets whether nodes not visible to the user are included.
    #[must_use]
    pub fn with_invisible_elements(mut self, include: bool) -> Self {
        self.find_invisible_element = Some(include);
        self
    }

    pub(crate) fn validate(&self) -> Result<(), Error> {
        if self.timeout_secs.is_some_and(|timeout| timeout > 60_000) {
            return Err(Error::InvalidRequest(
                "locator timeout must be in 0..=60000 seconds".into(),
            ));
        }
        Ok(())
    }
}
