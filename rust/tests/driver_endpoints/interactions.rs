use std::collections::BTreeMap;

use py2nium_sdk::{Direction, DragDestination, GestureStep, NodeActionArg, SwipeOptions};

use super::*;

fn timed(timeout_ms: u64, exchange: Exchange) -> Exchange {
    Exchange {
        timeout: Duration::from_millis(timeout_ms),
        ..exchange
    }
}

fn find() -> Exchange {
    post("/elements/find_element", locator_body(), one_element("a/b"))
}

#[test]
fn element_interaction_contracts() -> Result<(), Error> {
    let fake = Fake::new([
        find(),
        timed(5100, get("/elements/a%2Fb/click", no_data())),
        timed(
            5500,
            post(
                "/elements/a%2Fb/click",
                json!({"xOffset": 0, "yOffset": 0, "duration": 500}),
                no_data(),
            ),
        ),
        timed(5500, get("/elements/a%2Fb/double_click", no_data())),
        timed(
            5500,
            post(
                "/elements/a%2Fb/double_click",
                json!({"yOffset": -2}),
                no_data(),
            ),
        ),
        post(
            "/elements/a%2Fb/drag",
            json!({"targetElement": PARENT_ID, "speed": 1000}),
            no_data(),
        ),
        post(
            "/elements/a%2Fb/drag",
            json!({"destX": 120, "destY": 300}),
            no_data(),
        ),
        post(
            "/elements/a%2Fb/swipe",
            json!({"direction": "UP", "percent": 1.0, "speed": 1500}),
            no_data(),
        ),
        timed(
            10_000,
            post(
                "/elements/a%2Fb/fling",
                json!({"direction": "DOWN", "speed": 7500}),
                data(json!(true)),
            ),
        ),
        post(
            "/elements/a%2Fb/pinch_open",
            json!({"percent": 0.5, "speed": 1000}),
            no_data(),
        ),
        post(
            "/elements/a%2Fb/pinch_close",
            json!({"percent": 0.0, "speed": 0}),
            no_data(),
        ),
        post(
            "/elements/a%2Fb/text",
            json!({"text": "hello", "isAppendMode": false}),
            no_data(),
        ),
        post("/elements/a%2Fb/text", json!({"text": ""}), no_data()),
        post(
            "/elements/a%2Fb/action",
            json!({"action": 16, "args": {}}),
            data(json!(true)),
        ),
        post(
            "/elements/a%2Fb/action",
            json!({"action": 32, "args": {"name": "héllo", "count": 2, "enabled": false}}),
            data(json!(false)),
        ),
    ]);
    let driver = fake.driver();
    let element = driver.find_element(&By::xpath(LOGIN_XPATH))?;
    element.click(None, None, None)?;
    element.click(Some(0), Some(0), Some(500))?;
    element.double_click(None, None)?;
    element.double_click(None, Some(-2))?;
    element.drag(DragDestination::Element(PARENT_ID), Some(1000))?;
    element.drag(DragDestination::Coordinates { x: 120, y: 300 }, None)?;
    element.swipe(Direction::Up, 1.0, Some(1500))?;
    assert!(element.fling(Direction::Down, Some(7500))?);
    element.pinch_open(0.5, Some(1000))?;
    element.pinch_close(0.0, Some(0))?;
    element.text("hello", Some(false))?;
    element.text("", None)?;
    assert!(element.action(16, &BTreeMap::new())?);
    let args = BTreeMap::from([
        ("name".into(), NodeActionArg::String("héllo".into())),
        ("count".into(), NodeActionArg::Integer(2)),
        ("enabled".into(), NodeActionArg::Boolean(false)),
    ]);
    assert!(!element.action(32, &args)?);
    fake.finish();
    Ok(())
}

#[test]
fn coordinate_gesture_contracts_and_timeouts() -> Result<(), Error> {
    let fake = Fake::new([
        timed(
            5100,
            post(
                "/gestures/click",
                json!({"x": 540, "y": 1200, "duration": 100, "displayId": 0}),
                no_data(),
            ),
        ),
        timed(
            65_000,
            post(
                "/gestures/click",
                json!({"x": 540, "y": 1200, "duration": 60000}),
                no_data(),
            ),
        ),
        timed(
            5500,
            post(
                "/gestures/double_click",
                json!({"x": 540, "y": 1200}),
                no_data(),
            ),
        ),
        timed(
            5800,
            post(
                "/gestures/swipe",
                json!({"startX": 540, "startY": 1600, "endX": 540, "endY": 400, "speed": 1500, "isDragMode": false}),
                no_data(),
            ),
        ),
        post(
            "/gestures/swipe",
            json!({"startX": 0, "startY": 0, "endX": 1, "endY": 1}),
            no_data(),
        ),
        timed(
            5100,
            post(
                "/gestures/perform",
                json!([
                    {"action": "touch_down", "x": 540, "y": 1200},
                    {"action": "wait", "duration": 100},
                    {"action": "touch_move", "x": 540, "y": 800},
                    {"action": "touch_up", "x": 540, "y": 800}
                ]),
                no_data(),
            ),
        ),
        timed(
            65_000,
            post(
                "/gestures/perform",
                json!([
                    {"action": "wait", "duration": 20000},
                    {"action": "wait", "duration": 40000}
                ]),
                no_data(),
            ),
        ),
        timed(
            90_000,
            post("/gestures/click", json!({"x": 540, "y": 1200}), no_data()),
        ),
    ]);
    let driver = fake.driver();
    let gestures = driver.gestures();
    gestures.click(540, 1200, Some(100), Some(0))?;
    gestures.click(540, 1200, Some(60_000), None)?;
    gestures.double_click(540, 1200, None)?;
    gestures.swipe(
        (540, 1600),
        (540, 400),
        SwipeOptions {
            speed_px_per_sec: Some(1500),
            is_drag_mode: Some(false),
            ..SwipeOptions::default()
        },
    )?;
    gestures.swipe((0, 0), (1, 1), SwipeOptions::default())?;
    gestures.perform(&[
        GestureStep::TouchDown { x: 540, y: 1200 },
        GestureStep::Wait { duration_ms: 100 },
        GestureStep::TouchMove { x: 540, y: 800 },
        GestureStep::TouchUp { x: 540, y: 800 },
    ])?;
    gestures.perform(&[
        GestureStep::Wait {
            duration_ms: 20_000,
        },
        GestureStep::Wait {
            duration_ms: 40_000,
        },
    ])?;
    Driver::with_handler(&fake, Duration::from_secs(90))
        .gestures()
        .click(540, 1200, None, None)?;
    fake.finish();
    Ok(())
}

#[test]
fn invalid_interactions_never_reach_the_handler() -> Result<(), Error> {
    let fake = Fake::new([find()]);
    let driver = fake.driver();
    let element = driver.find_element(&By::xpath(LOGIN_XPATH))?;
    let gestures = driver.gestures();
    for result in [
        element.click(None, None, Some(-1)),
        element.drag(DragDestination::Coordinates { x: 0, y: 0 }, Some(-1)),
        element.swipe(Direction::Left, 0.5, None),
        element.swipe(Direction::Left, f32::NAN, None),
        element.fling(Direction::Right, Some(-1)).map(drop),
        element.pinch_open(-1.0, None),
        element.pinch_close(f32::INFINITY, None),
        gestures.click(0, 0, Some(-1), None),
        gestures.swipe(
            (0, 0),
            (1, 1),
            SwipeOptions {
                speed_px_per_sec: Some(-1),
                ..SwipeOptions::default()
            },
        ),
        gestures.perform(&[GestureStep::Wait { duration_ms: -1 }]),
    ] {
        assert!(matches!(result, Err(Error::InvalidRequest(_))));
    }
    fake.finish();
    Ok(())
}

#[test]
fn failed_mutations_are_not_retried() -> Result<(), Error> {
    let mut stale = timed(
        5100,
        get(
            "/elements/a%2Fb/click",
            json!({
                "success": false,
                "error": {"errorType": "example.ElementNotFoundException", "errorMessage": "Stale id"}
            }),
        ),
    );
    stale.response.status = 500;
    let fake = Fake::new([find(), stale]);
    let driver = fake.driver();
    let element = driver.find_element(&By::xpath(LOGIN_XPATH))?;
    assert!(matches!(
        element.click(None, None, None),
        Err(Error::ElementNotFound(Some(_)))
    ));
    fake.finish();
    Ok(())
}
