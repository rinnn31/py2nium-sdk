# Py2nium Rust SDK

Synchronous client for the [Py2nium protocol](../PROTOCOL.md). The SDK exposes health checks, application management, device controls and events, clipboard operations, and element search and lifecycle operations.

```rust,no_run
use py2nium_sdk::Driver;

fn main() -> Result<(), py2nium_sdk::Error> {
    let driver = Driver::new();
    if driver.ping()? {
        println!("Py2nium is healthy (version: {:?})", driver.api_version());
    }
    Ok(())
}
```

The default server is `http://127.0.0.1:8080/py2nium` with a 30-second request timeout. Use `Driver::connect` to set a different host, port, or timeout. Py2nium has no authentication or TLS; do not expose it to an untrusted network. For a relay or test double, pass a caller-owned `CommandHandler` to `Driver::with_handler`. Requests are not automatically retried.

### Application, device, and clipboard operations

```rust,no_run
use py2nium_sdk::{Driver, Error, InstallOptions};

fn main() -> Result<(), Error> {
    let driver = Driver::new();
    driver.app().install("/sdcard/app.apk", InstallOptions::default())?;
    let apps = driver.app().packages()?;
    let info = driver.device().info()?;
    let event_seen = driver.device().wait_event(32, 5_000)?;
    let clipboard_item = driver.clipboard().get()?;
    Ok(())
}
```

Install paths are on Android, not on the SDK host. Installs use at least a two-minute request timeout by default; an explicit `InstallOptions::timeout` overrides it locally. Event wait timeouts are in milliseconds, and the SDK allows at least five additional seconds for transport. Clipboard reads return `None` for an empty or unsupported item.

### Finding and inspecting elements

```rust,no_run
use py2nium_sdk::{AttributeValue, By, Driver, ElementAttribute, Error};

fn main() -> Result<(), Error> {
    let driver = Driver::new();
    let login = driver.find_element(&By::xpath("//*[@text='Login']").with_timeout_secs(5))?;
    if let Some(AttributeValue::String(text)) = login.get_attribute(ElementAttribute::Text)? {
        assert_eq!(text, "Login");
    }
    if let Some(parent) = login.get_parent()? {
        let _descendants = parent.find_elements(&By::xpath(".//*"))?;
    }
    Ok(())
}
```

Use [`By::selector`](src/driver/locator.rs:63) for typed attribute rules. The locator timeout is in seconds; when set, the SDK allows at least five additional seconds for transport. A single-element search with no match returns an element-not-found error; a multi-element search can return an empty list. The SDK wraps returned IDs without fetching additional data or searching again if an ID is evicted from the server cache.

### Server errors

Element-not-found and unsupported-feature errors now have distinct variants, even when the server responds with HTTP 500. Other unclassified HTTP 500 errors still return [`Error::ServerError`](src/error.rs:67). Use [`Error::server_error()`](src/error.rs:75) to inspect the original status, error type, message, and optional metadata. A single-element search that succeeds with an empty list has no server error details.
