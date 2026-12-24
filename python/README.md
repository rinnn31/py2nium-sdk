# Py2nium Python SDK

## Health, applications, and accessibility events

```python
from py2nium import Py2niumDriver

with Py2niumDriver() as driver:
    driver.ping()  # True for a healthy server; raises on failure.
    packages = driver.app.packages()
    info = driver.app.info("com.example.app", should_dump_info=True)
    driver.app.install("/sdcard/app.apk", reinstall=True, timeout_s=300)
    driver.perform_global_action(1)  # Android Back action.
    events = driver.query_events(count=10)
    changed = driver.wait_for_event(32, timeout_ms=5000)
```

Install paths refer to the Android device. The install HTTP timeout is in seconds.
Event queries accept either `count` or `delta_time_ms`; if both are supplied, the
server uses `count`. Event waits use milliseconds and return the server's boolean result.
