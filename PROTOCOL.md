# Py2nium HTTP Protocol Reference

## 1. Overview & Transport

| Property          | Value                                                                                                                                     |
| ----------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Protocol          | HTTP/1.1 over TCP (plain HTTP, no TLS)                                                                                                    |
| Default Base URL  | `http://127.0.0.1:8080/py2nium` (instrumentation args: `host` default `"127.0.0.1"`, `port` default `8080`, range `1..65535`) |
| Path Prefix       | `/py2nium/` (all routes in this document include this prefix)                                                                           |
| Authentication    | None                                                                                                                                      |
| Request Headers   | `Content-Type: application/json` for JSON bodies (not strictly enforced)                                                                |
| Response Headers  | `Content-Type: application/json` (`text/plain` for `/py2nium/ping`), `Content-Length`, `X-Api-Version` (server build version)   |
| Encoding          | UTF-8 for request and response bodies                                                                                                     |
| Max Request Size  | 16 MiB (`16,777,216` bytes)                                                                                                             |
| Empty / Null Body | Empty body or `"null"` is treated as `{}` on JSON-body endpoints                                                                      |
| Route Matching    | Case-sensitive HTTP methods and literal path segments; dynamic segments use `:name`                                                     |
| Query Parameters  | Duplicate keys use the first value                                                                                                        |

## 2. Response Envelope & Error Format

All JSON endpoints return a single-layer envelope. Null fields and null map entries are omitted from serialized JSON.

**Success with data** (HTTP `200`):

```json
{"success": true, "data": "<value>"}
```

**Success without data** (HTTP `200`):

```json
{"success": true}
```

**Error** (HTTP `400`, `404`, or `500`):

```json
{
  "success": false,
  "error": {
    "errorMessage": "Description of the error",
    "errorType": "InvalidInputException"
  }
}
```

`error.metadata` (JSON object) is included only when non-null.

| HTTP Status                   | Condition                                                                                                                                                                                                                  |
| ----------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `200 OK`                    | Request succeeded                                                                                                                                                                                                          |
| `400 Bad Request`           | `InvalidInputException` (malformed JSON, missing required field, invalid field/query/path value, package not found, invalid child index)                                                                                 |
| `404 Not Found`             | `UnknowPathException`                                                                                                                                                                                               |
| `500 Internal Server Error` | Other `Py2niumException` subclasses (`ElementNotFoundException`, `FeatureNotSupportedException`, `ScreenshotException` for unmatched path/method or missing `/py2nium/` prefix) and unhandled runtime exceptions |

## 3. Endpoint Index

| Method        | Path                                                | Request             | Response `data`                         | Description                                       |
| ------------- | --------------------------------------------------- | ------------------- | ----------------------------------------- | ------------------------------------------------- |
| `GET`       | `/py2nium/ping`                                   | —                  | `text/plain` `"pong"`                 | Health check                                      |
| `POST`      | `/py2nium/app/info`                               | JSON                | `AppInfo`                               | Get application metadata                          |
| `GET`       | `/py2nium/app/packages`                           | —                  | `string[]`                              | List installed package names                      |
| `POST`      | `/py2nium/app/install`                            | JSON                | void                                      | Install `.apk` or `.xapk` from device path    |
| `POST`      | `/py2nium/capture/take`                           | JSON                | `string` (Base64) / void                | Capture screenshot or save to device file         |
| `POST`      | `/py2nium/capture/match`                          | JSON                | `MatchResultModel[]`                    | Match one template against screen                 |
| `POST`      | `/py2nium/capture/match_list`                     | JSON                | `MatchResultModel` / void               | Match first template from list or folder          |
| `GET`       | `/py2nium/device/clipboard/get`                   | —                  | `ClipBoardModel` / void                 | Read primary clipboard item                       |
| `POST`      | `/py2nium/device/clipboard/set`                   | JSON                | `boolean`                               | Write text or URI to clipboard                    |
| `POST`      | `/py2nium/device/clipboard/clear`                 | —                  | void                                      | Clear clipboard (API 28+)                         |
| `GET`       | `/py2nium/device/info`                            | —                  | `DeviceInfoModel`                       | Get device properties and screen size             |
| `POST`      | `/py2nium/device/shell`                           | JSON                | `string`                                | Execute shell command                             |
| `GET`       | `/py2nium/device/source`                          | Query               | `string` (XML)                          | Dump UI hierarchy XML                             |
| `POST`      | `/py2nium/device/key`                             | JSON                | `boolean`                               | Inject single key event                           |
| `POST`      | `/py2nium/device/keys`                            | JSON                | `boolean`                               | Inject sequence of key events                     |
| `POST`      | `/py2nium/device/rotation`                        | JSON                | void                                      | Set display rotation or freeze/unfreeze           |
| `POST`      | `/py2nium/device/network`                         | JSON                | `boolean`                               | Query or toggle Wi-Fi, mobile data, airplane mode |
| `GET`       | `/py2nium/device/global_action`                   | Query               | `boolean`                               | Perform global accessibility action               |
| `POST`      | `/py2nium/device/toast`                           | JSON                | void                                      | Display Android toast                             |
| `POST`      | `/py2nium/device/event/query`                     | JSON                | `EventModel[]`                          | Query buffered accessibility events               |
| `POST`      | `/py2nium/device/event/wait`                      | JSON                | `boolean`                               | Wait for accessibility event type                 |
| `POST`      | `/py2nium/elements/find_element`                  | JSON                | `ElementModel[]`                        | Find first matching element (0 or 1)              |
| `POST`      | `/py2nium/elements/:element/find_element`         | Path, JSON          | `ElementModel[]`                        | Find first matching descendant (0 or 1)           |
| `POST`      | `/py2nium/elements/find_elements`                 | JSON                | `ElementModel[]`                        | Find all matching elements                        |
| `POST`      | `/py2nium/elements/:element/find_elements`        | Path, JSON          | `ElementModel[]`                        | Find all matching descendants                     |
| `GET`       | `/py2nium/elements/:element/children`             | Path, Query         | `ElementModel[]` / `int`              | List, get by index, or count direct children      |
| `GET`       | `/py2nium/elements/:element/parent`               | Path                | `string` (UUID) / void                  | Get and cache parent element UUID                 |
| `GET`       | `/py2nium/elements/:element/refresh`              | Path                | `boolean`                               | Refresh cached node                               |
| `GET`       | `/py2nium/elements/:element/delete`               | Path                | void                                      | Remove element from cache                         |
| `GET`       | `/py2nium/elements/:element/attribute/:attribute` | Path                | `int` / `string` / `boolean` / void | Read element attribute value                      |
| `POST, GET` | `/py2nium/elements/:element/click`                | Path, optional JSON | void                                      | Click or long-click element                       |
| `POST, GET` | `/py2nium/elements/:element/double_click`         | Path, optional JSON | void                                      | Double-click element                              |
| `POST`      | `/py2nium/elements/:element/drag`                 | Path, JSON          | void                                      | Drag element to target element or point           |
| `POST`      | `/py2nium/elements/:element/swipe`                | Path, JSON          | void                                      | Swipe within element bounds                       |
| `POST`      | `/py2nium/elements/:element/fling`                | Path, JSON          | `boolean`                               | Fling within element bounds                       |
| `POST`      | `/py2nium/elements/:element/pinch_open`           | Path, JSON          | void                                      | Pinch open on element                             |
| `POST`      | `/py2nium/elements/:element/pinch_close`          | Path, JSON          | void                                      | Pinch close on element                            |
| `POST`      | `/py2nium/elements/:element/text`                 | Path, JSON          | void                                      | Set or append element text                        |
| `POST`      | `/py2nium/elements/:element/action`               | Path, JSON          | `boolean`                               | Perform accessibility node action                 |
| `POST`      | `/py2nium/gestures/click`                         | JSON                | void                                      | Click or long-click screen coordinates            |
| `POST`      | `/py2nium/gestures/double_click`                  | JSON                | void                                      | Double-click screen coordinates                   |
| `POST`      | `/py2nium/gestures/swipe`                         | JSON                | void                                      | Swipe or drag between coordinates                 |
| `POST`      | `/py2nium/gestures/perform`                       | JSON array          | void                                      | Execute raw touch/wait sequence                   |

## 4. Shared Types & Enums

### Element Reference (`ElementModel`)

```json
{"elementId": "29c9d768-a200-4338-8060-4b67773bce37"}
```

Cached in an in-memory LRU cache (capacity `1024`). Unknown or evicted IDs return HTTP `500` (`ElementNotFoundException`).

### Locator (`ByModel`)

| Field                    | Type        | Required        | Default         | Description                                                            |
| ------------------------ | ----------- | --------------- | --------------- | ---------------------------------------------------------------------- |
| `locator`              | `string`  | Yes             | —              | `"xpath"` or `"selector"`                                          |
| `value`                | `string     | SelectorRule[]` | Yes             | —                                                                     |
| `selectorMatchType`    | `string`  | No              | `"match_all"` | `"match_all"` or `"match_any"`                                     |
| `timeout`              | `int`     | No              | `0`           | Search timeout in**seconds** (`0..60000`), polled every 200 ms |
| `findInvisibleElement` | `boolean` | No              | `false`       | Include nodes not visible to the user                                  |

Each `SelectorRule` object in `value` (when `locator = "selector"`):

| Field         | Type       | Required | Description                                                                                                |
| ------------- | ---------- | -------- | ---------------------------------------------------------------------------------------------------------- |
| `attribute` | `string` | Yes      | Element attribute name (case-insensitive)                                                                  |
| `value`     | `string` | Yes      | Target value to match                                                                                      |
| `strategy`  | `string` | Yes      | `"equals"`, `"contains"`, `"starts-with"`, `"ends-with"`, or `"pattern"` (Java regex full match) |

### Element Attributes

All attribute names are case-insensitive on the wire.

| Name               | Type        | Notes                                |
| ------------------ | ----------- | ------------------------------------ |
| `index`          | `int`     | Node index                           |
| `class`          | `string`  | Class name                           |
| `package`        | `string`  | Package name                         |
| `resource-id`    | `string`  | View resource ID (omitted when null) |
| `text`           | `string`  | Node text                            |
| `hint`           | `string`  | Hint text (empty string on API < 26) |
| `content-desc`   | `string`  | Content description                  |
| `bounds`         | `string`  | `"[left,top][right,bottom]"`       |
| `checkable`      | `boolean` | —                                   |
| `checked`        | `boolean` | —                                   |
| `clickable`      | `boolean` | —                                   |
| `enabled`        | `boolean` | —                                   |
| `focusable`      | `boolean` | —                                   |
| `focused`        | `boolean` | —                                   |
| `long-clickable` | `boolean` | —                                   |
| `password`       | `boolean` | —                                   |
| `scrollable`     | `boolean` | —                                   |
| `selected`       | `boolean` | —                                   |
| `displayed`      | `boolean` | Visible to user                      |

### Direction Enum

Case-sensitive values: `"LEFT"`, `"RIGHT"`, `"UP"`, `"DOWN"`.

### Match Result (`MatchResultModel`)

```json
{"imagePath": "/sdcard/a.png", "x": 10, "y": 20, "width": 30, "height": 40}
```

| Field         | Type       | Notes                                                              |
| ------------- | ---------- | ------------------------------------------------------------------ |
| `imagePath` | `string` | Included by `/capture/match_list`; omitted by `/capture/match` |
| `x`         | `int`    | Top-left X coordinate                                              |
| `y`         | `int`    | Top-left Y coordinate                                              |
| `width`     | `int`    | Template width after preprocessing                                 |
| `height`    | `int`    | Template height after preprocessing                                |

### OpenCV Preprocessing Operations

Used in `templateCvProcessingCodes` and `screenCvProcessingCodes` (`string[]`). Operations execute in order using the format `"<op>"` or `"<op>:<arg1>,<arg2>,..."`.

| Operation  | Arguments            | Behavior                                                                                                         |
| ---------- | -------------------- | ---------------------------------------------------------------------------------------------------------------- |
| `gray`   | None                 | Convert to grayscale                                                                                             |
| `blur`   | `[ksize[,sigmaX]]` | Gaussian blur (defaults:`ksize=5`, `sigmaX=0.0`; even `ksize` incremented to odd; `<1` clamped to `1`) |
| `scale`  | `[fx[,fy]]`        | Resize by scale factors (defaults:`fx=1.0`, `fy=1.0`; values `<= 0` ignored)                               |
| `rotate` | `[angle]`          | Rotate around center in degrees (default `0`)                                                                  |
| `flip`   | `[flipCode]`       | Flip image (`0` vertical, `>0` horizontal, `<0` both; default `0`)                                       |
| `crop`   | `x,y,width,height` | Crop rectangle within image bounds                                                                               |

## 5. Endpoint Reference

### 5.1. Health

#### `GET /py2nium/ping`

Returns HTTP `200`, `Content-Type: text/plain`, body `pong` (unwrapped plain text; matched for any HTTP method on `/py2nium/ping`).

### 5.2. Applications

#### `POST /py2nium/app/info`

| Field              | Type        | Required | Default   | Description                                              |
| ------------------ | ----------- | -------- | --------- | -------------------------------------------------------- |
| `packageName`    | `string`  | Yes      | —        | Target Android package name                              |
| `shouldDumpInfo` | `boolean` | No       | `false` | Populate `dumpInfo` with `ApplicationInfo.dump(...)` |

Request:

```json
{"packageName": "com.example.app", "shouldDumpInfo": false}
```

Response (`AppInfo`):

```json
{
  "success": true,
  "data": {
    "packageName": "com.example.app",
    "applicationName": "Example",
    "uid": 10234,
    "activities": ["com.example.app.MainActivity"],
    "services": ["com.example.app.SyncService"]
  }
}
```

`activities`, `services`, and `dumpInfo` are omitted when null. Returns HTTP `400` if the package is not found.

#### `GET /py2nium/app/packages`

Response:

```json
{"success": true, "data": ["com.android.settings", "com.example.app"]}
```

#### `POST /py2nium/app/install`

| Field                | Type        | Required | Default   | Description                                    |
| -------------------- | ----------- | -------- | --------- | ---------------------------------------------- |
| `apkPath`          | `string`  | Yes      | —        | On-device path ending in `.apk` or `.xapk` |
| `reinstall`        | `boolean` | No       | `false` | Pass `-r`                                    |
| `allowDowngrade`   | `boolean` | No       | `false` | Pass `-d`                                    |
| `userId`           | `int`     | No       | `0`     | Pass `--user ` (`>= 0`)            |
| `grantPermissions` | `boolean` | No       | `true`  | Pass `-g`                                    |

Installs `.apk` with `pm install`, or extracts `.xapk` and installs with `pm install-multiple` (copying an `Android/` directory to `/sdcard/Android/` if present).

Request:

```json
{"apkPath": "/sdcard/app.apk", "reinstall": true, "allowDowngrade": false, "userId": 0, "grantPermissions": true}
```

Response:

```json
{"success": true}
```

### 5.3. Capture & Image Matching

#### `POST /py2nium/capture/take`

| Field         | Type       | Required | Default   | Description                                                                                                |
| ------------- | ---------- | -------- | --------- | ---------------------------------------------------------------------------------------------------------- |
| `quality`   | `int`    | No       | `100`   | Compression quality (`0..100`)                                                                           |
| `format`    | `string` | No       | `"PNG"` | Case-insensitive `Bitmap.CompressFormat`: `PNG`, `JPEG`, `WEBP`, `WEBP_LOSSY`, `WEBP_LOSSLESS` |
| `scale`     | `float`  | No       | `1.0`   | Output scale factor after cropping (`> 0`)                                                               |
| `cropArea`  | `int[4]` | No       | —        | `[left, top, right, bottom]` intersected with screen bounds                                              |
| `savePath`  | `string` | No       | —        | Save compressed image to this device file path instead of returning Base64                                 |
| `displayId` | `int`    | No       | `0`     | Target display ID (`>= 0`)                                                                               |

Request (Base64):

```json
{"quality": 100, "format": "PNG", "scale": 1.0, "cropArea": [0, 0, 1080, 1920], "displayId": 0}
```

Response (Base64, no line breaks or data URI prefix):

```json
{"success": true, "data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aL1sAAAAASUVORK5CYII="}
```

Request (save to file):

```json
{"quality": 90, "format": "JPEG", "scale": 0.5, "savePath": "/sdcard/screen.jpg", "displayId": 0}
```

Response (when `savePath` is provided):

```json
{"success": true}
```

#### `POST /py2nium/capture/match`

Template matching uses OpenCV `TM_CCOEFF_NORMED`. At least one of `encodedImage` or `imagePath` is required; `encodedImage` takes precedence when both are provided.

| Field                         | Type         | Required    | Default  | Description                                                                      |
| ----------------------------- | ------------ | ----------- | -------- | -------------------------------------------------------------------------------- |
| `encodedImage`              | `string`   | Conditional | —       | Base64-encoded template image                                                    |
| `imagePath`                 | `string`   | Conditional | —       | On-device template image path                                                    |
| `threshold`                 | `double`   | No          | `0.8`  | Minimum match score (`0.0..1.0`)                                               |
| `captureDisplayId`          | `int`      | No          | `0`    | Display ID to capture (`>= 0`)                                                 |
| `findFirstMatchOnly`        | `boolean`  | No          | `true` | `true` returns best match only; `false` returns local maxima above threshold |
| `templateCvProcessingCodes` | `string[]` | No          | `[]`   | OpenCV preprocessing steps for template                                          |
| `screenCvProcessingCodes`   | `string[]` | No          | `[]`   | OpenCV preprocessing steps for screenshot                                        |

Request:

```json
{"imagePath": "/sdcard/btn.png", "threshold": 0.8, "captureDisplayId": 0, "findFirstMatchOnly": true, "templateCvProcessingCodes": ["gray"], "screenCvProcessingCodes": ["gray"]}
```

Response (`MatchResultModel[]`, without `imagePath`; `[]` if no match):

```json
{"success": true, "data": [{"x": 120, "y": 480, "width": 80, "height": 40}]}
```

#### `POST /py2nium/capture/match_list`

Matches templates sequentially and returns the first match found. At least one non-empty `imagePaths` or `imageFolder` is required; `imageFolder` takes precedence when non-null and scans `.png`, `.jpg`, and `.jpeg` files in that directory.

| Field                         | Type         | Required    | Default | Description                                                               |
| ----------------------------- | ------------ | ----------- | ------- | ------------------------------------------------------------------------- |
| `imagePaths`                | `string[]` | Conditional | —      | List of on-device template paths                                          |
| `imageFolder`               | `string`   | Conditional | —      | On-device directory containing `.png`, `.jpg`, or `.jpeg` templates |
| `captureDisplayId`          | `int`      | No          | `0`   | Display ID to capture (`>= 0`)                                          |
| `threshold`                 | `double`   | No          | `0.8` | Minimum match score (`0.0..1.0`)                                        |
| `templateCvProcessingCodes` | `string[]` | No          | `[]`  | OpenCV preprocessing steps for templates                                  |
| `screenCvProcessingCodes`   | `string[]` | No          | `[]`  | OpenCV preprocessing steps for screenshot                                 |

Request:

```json
{"imagePaths": ["/sdcard/a.png", "/sdcard/b.png"], "captureDisplayId": 0, "threshold": 0.8, "templateCvProcessingCodes": [], "screenCvProcessingCodes": []}
```

Response (match found):

```json
{"success": true, "data": {"imagePath": "/sdcard/a.png", "x": 10, "y": 20, "width": 30, "height": 40}}
```

Response (no match):

```json
{"success": true}
```

### 5.4. Clipboard

#### `GET /py2nium/device/clipboard/get`

Reads item `0` of the primary clip (text preferred over URI).

Response:

```json
{"success": true, "data": {"dataType": "PLAIN_TEXT", "data": "hello"}}
```

Returns `{"success": true}` when clipboard is empty or contains no supported item.

#### `POST /py2nium/device/clipboard/set`

| Field        | Type       | Required | Description                                    |
| ------------ | ---------- | -------- | ---------------------------------------------- |
| `dataType` | `string` | Yes      | `"PLAIN_TEXT"` or `"URI"` (case-sensitive) |
| `data`     | `string` | Yes      | Plain text or URI string                       |

Request:

```json
{"dataType": "URI", "data": "content://com.example.provider/item/1"}
```

Response:

```json
{"success": true, "data": true}
```

#### `POST /py2nium/device/clipboard/clear`

No request body required. Requires Android 9 (API 28) or higher; returns HTTP `500` (`FeatureNotSupportedException`) on API < 28.

Response:

```json
{"success": true}
```

### 5.5. Device

#### `GET /py2nium/device/info`

Response (`DeviceInfoModel`):

```json
{
  "success": true,
  "data": {
    "sdk": 34,
    "os": "14",
    "screenSize": "1080x2400",
    "manufacturer": "Google",
    "model": "Pixel 8",
    "product": "shiba",
    "brand": "google"
  }
}
```

#### `POST /py2nium/device/shell`

| Field   | Type       | Required | Description                              |
| ------- | ---------- | -------- | ---------------------------------------- |
| `cmd` | `string` | No       | Shell command executed via `sh` script |

Request:

```json
{"cmd": "getprop ro.product.model"}
```

Response:

```json
{"success": true, "data": "Pixel 8\n"}
```

#### `GET /py2nium/device/source`

| Query                 | Type        | Required | Default   | Description                                                         |
| --------------------- | ----------- | -------- | --------- | ------------------------------------------------------------------- |
| `dumpInvisibleNode` | `boolean` | No       | `false` | Include nodes not visible to the user (case-insensitive `"true"`) |

Response (XML string inside JSON envelope):

```json
{"success": true, "data": "<?xml version='1.0' encoding='UTF-8' standalone='yes' ?><hierarchy rotation=\"0\"/>"}
```

#### `POST /py2nium/device/key`

| Field         | Type    | Required | Default | Description                   |
| ------------- | ------- | -------- | ------- | ----------------------------- |
| `keyCode`   | `int` | Yes      | —      | Android `KeyEvent` key code |
| `metaState` | `int` | No       | `0`   | Android meta state bitmask    |

Request:

```json
{"keyCode": 4, "metaState": 0}
```

Response:

```json
{"success": true, "data": true}
```

#### `POST /py2nium/device/keys`

| Field         | Type      | Required | Default | Description                                |
| ------------- | --------- | -------- | ------- | ------------------------------------------ |
| `keyCodes`  | `int[]` | Yes      | —      | Sequence of Android `KeyEvent` key codes |
| `metaState` | `int`   | No       | `0`   | Android meta state bitmask                 |

Request:

```json
{"keyCodes": [3, 4], "metaState": 0}
```

Response:

```json
{"success": true, "data": true}
```

#### `POST /py2nium/device/rotation`

| Field         | Type    | Required | Default | Description                                                                               |
| ------------- | ------- | -------- | ------- | ----------------------------------------------------------------------------------------- |
| `rotation`  | `int` | Yes      | —      | `0`, `90`, `180`, `270`, `360` (degrees), `-1` (freeze), or `-2` (unfreeze) |
| `displayId` | `int` | No       | `0`   | Target display ID (non-zero requires Android 11 / API 30+)                                |

Request:

```json
{"rotation": 90, "displayId": 0}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/device/network`

| Field            | Type        | Required                | Description                                      |
| ---------------- | ----------- | ----------------------- | ------------------------------------------------ |
| `networkType`  | `string`  | Yes                     | `"wifi"`, `"mobile_data"`, or `"airplane"` |
| `action`       | `string`  | Yes                     | `"query"` or `"set"`                         |
| `enabled`      | `boolean` | When `action = "set"` | Target state                                     |
| `wifiSsid`     | `string`  | No                      | Connects to SSID when enabling Wi-Fi             |
| `wifiPassword` | `string`  | No                      | Password used with `wifiSsid`                  |

Request (query):

```json
{"networkType": "wifi", "action": "query"}
```

Request (set):

```json
{"networkType": "wifi", "action": "set", "enabled": true, "wifiSsid": "ExampleWiFi", "wifiPassword": "secret"}
```

Response:

```json
{"success": true, "data": true}
```

#### `GET /py2nium/device/global_action`

| Query      | Type    | Required | Default | Description                                               |
| ---------- | ------- | -------- | ------- | --------------------------------------------------------- |
| `action` | `int` | No       | `0`   | Android `AccessibilityService.GLOBAL_ACTION_*` constant |

Response:

```json
{"success": true, "data": true}
```

#### `POST /py2nium/device/toast`

| Field        | Type       | Required | Description                   |
| ------------ | ---------- | -------- | ----------------------------- |
| `text`     | `string` | Yes      | Toast message                 |
| `duration` | `int`    | Yes      | `0` (short) or `1` (long) |

Request:

```json
{"text": "Done", "duration": 0}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/device/event/query`

At least one of `count` or `deltaTime` is required; `count` takes precedence when both are provided. The server retains up to `1000` events for `5` minutes (`300000` ms).

| Field         | Type    | Required    | Description                                            |
| ------------- | ------- | ----------- | ------------------------------------------------------ |
| `count`     | `int` | Conditional | Maximum number of most recent events (`>= 0`)        |
| `deltaTime` | `int` | Conditional | Lookback window in ms (`>= 0`, capped at `300000`) |

Request:

```json
{"count": 10}
```

Response (`EventModel[]`, newest first; `timestamp` is event uptime ms, `queryTime` is epoch ms):

```json
{"success": true, "data": [{"eventId": 32, "timestamp": 1234567, "queryTime": 1734880000000}]}
```

#### `POST /py2nium/device/event/wait`

| Field       | Type    | Required | Description                                    |
| ----------- | ------- | -------- | ---------------------------------------------- |
| `eventId` | `int` | Yes      | Android `AccessibilityEvent.TYPE_*` constant |
| `timeout` | `int` | Yes      | Wait timeout in ms (`0..600000`)             |

Request:

```json
{"eventId": 32, "timeout": 5000}
```

Response:

```json
{"success": true, "data": true}
```

### 5.6. Elements — Query & Lifecycle

#### `POST /py2nium/elements/find_element`

#### `POST /py2nium/elements/:element/find_element`

Body: `ByModel`. Scoped to `:element` descendants when path parameter is present.

Request (XPath):

```json
{"locator": "xpath", "value": "//*[@text='Login']", "timeout": 5, "findInvisibleElement": false}
```

Request (selector):

```json
{
  "locator": "selector",
  "value": [{"attribute": "text", "value": "Login", "strategy": "equals"}],
  "selectorMatchType": "match_all",
  "timeout": 5,
  "findInvisibleElement": false
}
```

Response (`ElementModel[]`, 0 or 1 item):

```json
{"success": true, "data": [{"elementId": "29c9d768-a200-4338-8060-4b67773bce37"}]}
```

#### `POST /py2nium/elements/find_elements`

#### `POST /py2nium/elements/:element/find_elements`

Body: `ByModel`. Scoped to `:element` descendants when path parameter is present.

Response (`ElementModel[]`, 0 or more items):

```json
{
  "success": true,
  "data": [
    {"elementId": "29c9d768-a200-4338-8060-4b67773bce37"},
    {"elementId": "0d35a2bd-d184-456f-b083-2562c98d39d1"}
  ]
}
```

#### `GET /py2nium/elements/:element/children`

| Query     | Type       | Required | Default       | Description                                          |
| --------- | ---------- | -------- | ------------- | ---------------------------------------------------- |
| `query` | `string` | No       | `"get_all"` | `"get_all"`, `"get"`, or `"count"`             |
| `index` | `int`    | No       | `0`         | Zero-based child index (used when `query = "get"`) |

- `query=get_all` returns `ElementModel[]` of direct children.
- `query=get` returns a single-element `ElementModel[]` (HTTP `400` if index is out of bounds or child is null).
- `query=count` returns `int`.

Response (`query=count`):

```json
{"success": true, "data": 3}
```

#### `GET /py2nium/elements/:element/parent`

Returns the cached parent UUID string, or `{"success": true}` if the element has no parent.

Response:

```json
{"success": true, "data": "ad2e9493-3e37-4d77-a829-149e70c6ba4f"}
```

#### `GET /py2nium/elements/:element/refresh`

Response:

```json
{"success": true, "data": true}
```

#### `GET /py2nium/elements/:element/delete`

Removes `:element` from the server element cache.

Response:

```json
{"success": true}
```

#### `GET /py2nium/elements/:element/attribute/:attribute`

Path `:attribute` is case-insensitive (see Element Attributes table). Returns `{"success": true}` when the attribute value is null.

Response (`/attribute/text`):

```json
{"success": true, "data": "Login"}
```

### 5.7. Elements — Interactions

#### `POST, GET /py2nium/elements/:element/click`

Optional JSON body (use `POST` when sending a body).

| Field        | Type     | Required | Default | Description                                                                 |
| ------------ | -------- | -------- | ------- | --------------------------------------------------------------------------- |
| `xOffset`  | `int`  | No       | `0`   | Horizontal offset from element center (clamped to bounds)                   |
| `yOffset`  | `int`  | No       | `0`   | Vertical offset from element center (clamped to bounds)                     |
| `duration` | `long` | No       | —      | Hold duration in ms (`>= 0`); omitted = 100 ms tap, provided = long-click |

Request:

```json
{"xOffset": 0, "yOffset": 0, "duration": 500}
```

Response:

```json
{"success": true}
```

#### `POST, GET /py2nium/elements/:element/double_click`

Optional JSON body (use `POST` when sending a body). Performs two taps 300 ms apart.

| Field        | Type     | Required | Default | Description                                               |
| ------------ | -------- | -------- | ------- | --------------------------------------------------------- |
| `xOffset`  | `int`  | No       | `0`   | Horizontal offset from element center (clamped to bounds) |
| `yOffset`  | `int`  | No       | `0`   | Vertical offset from element center (clamped to bounds)   |
| `duration` | `long` | No       | —      | Must be `>= 0` if provided (ignored during execution)   |

Response:

```json
{"success": true}
```

#### `POST /py2nium/elements/:element/drag`

Either `targetElement` or both `destX` and `destY` must be provided; `targetElement` takes precedence.

| Field             | Type       | Required    | Description              |
| ----------------- | ---------- | ----------- | ------------------------ |
| `targetElement` | `string` | Conditional | Destination element UUID |
| `destX`         | `int`    | Conditional | Destination X coordinate |
| `destY`         | `int`    | Conditional | Destination Y coordinate |
| `speed`         | `int`    | No          | Speed in px/s (`>= 0`) |

Request:

```json
{"targetElement": "ad2e9493-3e37-4d77-a829-149e70c6ba4f", "speed": 1000}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/elements/:element/swipe`

| Field         | Type          | Required | Description                                      |
| ------------- | ------------- | -------- | ------------------------------------------------ |
| `direction` | `Direction` | Yes      | `"LEFT"`, `"RIGHT"`, `"UP"`, or `"DOWN"` |
| `percent`   | `float`     | Yes      | Swipe distance ratio (`>= 1.0`)                |
| `speed`     | `int`       | No       | Speed in px/s (`>= 0`)                         |

Request:

```json
{"direction": "UP", "percent": 1.0, "speed": 1500}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/elements/:element/fling`

| Field         | Type          | Required | Description                                                       |
| ------------- | ------------- | -------- | ----------------------------------------------------------------- |
| `direction` | `Direction` | Yes      | `"LEFT"`, `"RIGHT"`, `"UP"`, or `"DOWN"`                  |
| `speed`     | `int`       | No       | Speed in px/s (`>= 0` and `>=` device minimum fling velocity) |

Request:

```json
{"direction": "DOWN", "speed": 7500}
```

Response (`true` if more scrollable content remains; `false` if end reached or 5000 ms timeout):

```json
{"success": true, "data": true}
```

#### `POST /py2nium/elements/:element/pinch_open`

| Field       | Type      | Required | Description                     |
| ----------- | --------- | -------- | ------------------------------- |
| `percent` | `float` | Yes      | Pinch distance ratio (`>= 0`) |
| `speed`   | `int`   | No       | Speed in px/s (`>= 0`)        |

Request:

```json
{"percent": 0.5, "speed": 1000}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/elements/:element/pinch_close`

Same request body and response as `/py2nium/elements/:element/pinch_open`.

#### `POST /py2nium/elements/:element/text`

| Field            | Type        | Required | Default   | Description                                              |
| ---------------- | ----------- | -------- | --------- | -------------------------------------------------------- |
| `text`         | `string`  | Yes      | —        | Text to enter                                            |
| `isAppendMode` | `boolean` | No       | `false` | `true` appends to existing text; `false` replaces it |

Request:

```json
{"text": "hello", "isAppendMode": false}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/elements/:element/action`

| Field      | Type       | Required | Description                                                                                    |
| ---------- | ---------- | -------- | ---------------------------------------------------------------------------------------------- |
| `action` | `int`    | Yes      | Android `AccessibilityNodeInfo.ACTION_*` constant                                            |
| `args`   | `object` | Yes      | Action arguments (`{}` if none); supported value types: `string`, `integer`, `boolean` |

Request:

```json
{"action": 16, "args": {}}
```

Response:

```json
{"success": true, "data": true}
```

### 5.8. Gestures (Coordinate-Based)

#### `POST /py2nium/gestures/click`

| Field         | Type     | Required | Description                                                                 |
| ------------- | -------- | -------- | --------------------------------------------------------------------------- |
| `x`         | `int`  | Yes      | Screen X coordinate                                                         |
| `y`         | `int`  | Yes      | Screen Y coordinate                                                         |
| `duration`  | `long` | No       | Hold duration in ms (`>= 0`); omitted = 100 ms tap, provided = long-click |
| `displayId` | `int`  | No       | Target display ID (defaults to topmost window display)                      |

Request:

```json
{"x": 540, "y": 1200, "duration": 100, "displayId": 0}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/gestures/double_click`

Performs two taps 300 ms apart.

| Field         | Type    | Required | Description                                            |
| ------------- | ------- | -------- | ------------------------------------------------------ |
| `x`         | `int` | Yes      | Screen X coordinate                                    |
| `y`         | `int` | Yes      | Screen Y coordinate                                    |
| `displayId` | `int` | No       | Target display ID (defaults to topmost window display) |

Response:

```json
{"success": true}
```

#### `POST /py2nium/gestures/swipe`

| Field          | Type        | Required | Default   | Description                                            |
| -------------- | ----------- | -------- | --------- | ------------------------------------------------------ |
| `startX`     | `int`     | Yes      | —        | Start X coordinate                                     |
| `startY`     | `int`     | Yes      | —        | Start Y coordinate                                     |
| `endX`       | `int`     | Yes      | —        | End X coordinate                                       |
| `endY`       | `int`     | Yes      | —        | End Y coordinate                                       |
| `speed`      | `int`     | No       | —        | Speed in px/s (`>= 0`)                               |
| `displayId`  | `int`     | No       | —        | Target display ID (defaults to topmost window display) |
| `isDragMode` | `boolean` | No       | `false` | `false` swipes; `true` drags                       |

Request:

```json
{"startX": 540, "startY": 1600, "endX": 540, "endY": 400, "speed": 1500, "isDragMode": false}
```

Response:

```json
{"success": true}
```

#### `POST /py2nium/gestures/perform`

Request body is a JSON array of gesture steps executed sequentially.

| Field        | Type       | Required          | Description                                                       |
| ------------ | ---------- | ----------------- | ----------------------------------------------------------------- |
| `action`   | `string` | Yes               | `"touch_down"`, `"touch_up"`, `"touch_move"`, or `"wait"` |
| `x`        | `int`    | For touch actions | Screen X coordinate                                               |
| `y`        | `int`    | For touch actions | Screen Y coordinate                                               |
| `duration` | `int`    | For `"wait"`    | Wait duration in ms (`>= 0`)                                    |

Request:

```json
[
  {"action": "touch_down", "x": 540, "y": 1200},
  {"action": "wait", "duration": 100},
  {"action": "touch_move", "x": 540, "y": 800},
  {"action": "touch_up", "x": 540, "y": 800}
]
```

Response:

```json
{"success": true}
```

