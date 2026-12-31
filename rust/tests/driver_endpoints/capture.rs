use py2nium_sdk::{
    CaptureOptions, CvOperation, Error, ImageFormat, ImageMatch, MatchBounds, MatchMode,
    MatchOptions, Template, TemplateList,
};
use serde_json::json;

use super::{Fake, data, no_data, post};

const BASE64: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mP8/x8AAwMCAO+aL1sAAAAASUVORK5CYII=";

#[test]
fn screenshot_return_and_save_contracts() -> Result<(), Error> {
    let fake = Fake::new([
        post(
            "/capture/take",
            json!({"quality":100,"format":"PNG","scale":1.0,"cropArea":[0,0,1080,1920],"displayId":0}),
            data(json!(BASE64)),
        ),
        post(
            "/capture/take",
            json!({"quality":90,"format":"JPEG","scale":0.5,"savePath":"/sdcard/screen.jpg","displayId":0}),
            no_data(),
        ),
        post("/capture/take", json!({}), data(json!(BASE64))),
    ]);
    let driver = fake.driver();
    let capture = driver.capture();
    assert_eq!(
        capture.take(CaptureOptions {
            quality: Some(100),
            format: Some(ImageFormat::Png),
            scale: Some(1.0),
            crop_area: Some([0, 0, 1080, 1920]),
            display_id: Some(0),
        })?,
        BASE64
    );
    capture.save(
        "/sdcard/screen.jpg",
        CaptureOptions {
            quality: Some(90),
            format: Some(ImageFormat::Jpeg),
            scale: Some(0.5),
            display_id: Some(0),
            ..CaptureOptions::default()
        },
    )?;
    assert_eq!(capture.take(CaptureOptions::default())?, BASE64);
    fake.finish();
    Ok(())
}

#[test]
fn single_template_contracts() -> Result<(), Error> {
    let fake = Fake::new([
        post(
            "/capture/match",
            json!({"imagePath":"/sdcard/btn.png","threshold":0.8,"captureDisplayId":0,"findFirstMatchOnly":true,"templateCvProcessingCodes":["gray"],"screenCvProcessingCodes":["gray"]}),
            data(json!([{"x":120,"y":480,"width":80,"height":40}])),
        ),
        post(
            "/capture/match",
            json!({"encodedImage":BASE64}),
            data(json!([])),
        ),
        post(
            "/capture/match",
            json!({"encodedImage":BASE64,"imagePath":"/sdcard/btn.png","findFirstMatchOnly":false,"threshold":1.0,"templateCvProcessingCodes":["blur:5,1.5","scale:0.5","rotate:90","flip:-1","crop:0,1,2,3"],"screenCvProcessingCodes":["scale:2,3","blur:7"]}),
            data(json!([])),
        ),
    ]);
    let driver = fake.driver();
    let capture = driver.capture();
    assert_eq!(
        capture.r#match(
            Template::Path("/sdcard/btn.png"),
            Some(MatchMode::Best),
            MatchOptions {
                threshold: Some(0.8),
                capture_display_id: Some(0),
                template_processing: Some(&[CvOperation::Gray]),
                screen_processing: Some(&[CvOperation::Gray]),
            }
        )?,
        [MatchBounds {
            x: 120,
            y: 480,
            width: 80,
            height: 40
        }]
    );
    assert!(
        capture
            .r#match(Template::Base64(BASE64), None, MatchOptions::default())?
            .is_empty()
    );
    assert!(
        capture
            .r#match(
                Template::Base64AndPath {
                    encoded_image: BASE64,
                    image_path: "/sdcard/btn.png"
                },
                Some(MatchMode::LocalMaxima),
                MatchOptions {
                    threshold: Some(1.0),
                    template_processing: Some(&[
                        CvOperation::Blur(5, Some(1.5)),
                        CvOperation::Scale(0.5, None),
                        CvOperation::Rotate(90.0),
                        CvOperation::Flip(-1),
                        CvOperation::Crop {
                            x: 0,
                            y: 1,
                            width: 2,
                            height: 3
                        },
                    ]),
                    screen_processing: Some(&[
                        CvOperation::Scale(2.0, Some(3.0)),
                        CvOperation::Blur(7, None)
                    ]),
                    ..MatchOptions::default()
                }
            )?
            .is_empty()
    );
    fake.finish();
    Ok(())
}

#[test]
fn template_list_contracts() -> Result<(), Error> {
    let paths = ["/sdcard/a.png", "/sdcard/b.png"];
    let fake = Fake::new([
        post(
            "/capture/match_list",
            json!({"imagePaths":paths,"captureDisplayId":0,"threshold":0.8,"templateCvProcessingCodes":[],"screenCvProcessingCodes":[]}),
            data(
                json!({"imagePath":"/sdcard/a.png","x":10,"y":20,"width":30,"height":40,"futureField":true}),
            ),
        ),
        post(
            "/capture/match_list",
            json!({"imageFolder":"/sdcard/templates"}),
            no_data(),
        ),
        post(
            "/capture/match_list",
            json!({"imagePaths":paths,"imageFolder":"/sdcard/templates"}),
            no_data(),
        ),
    ]);
    let driver = fake.driver();
    let capture = driver.capture();
    assert_eq!(
        capture.match_list(
            TemplateList::Paths(&paths),
            MatchOptions {
                capture_display_id: Some(0),
                threshold: Some(0.8),
                template_processing: Some(&[]),
                screen_processing: Some(&[]),
            }
        )?,
        Some(ImageMatch {
            image_path: paths[0].into(),
            bounds: MatchBounds {
                x: 10,
                y: 20,
                width: 30,
                height: 40
            }
        })
    );
    assert_eq!(
        capture.match_list(
            TemplateList::Folder("/sdcard/templates"),
            MatchOptions::default()
        )?,
        None
    );
    assert_eq!(
        capture.match_list(
            TemplateList::PathsAndFolder {
                image_paths: &paths,
                image_folder: "/sdcard/templates"
            },
            MatchOptions::default()
        )?,
        None
    );
    fake.finish();
    Ok(())
}

#[test]
fn invalid_capture_inputs_do_not_reach_the_handler() {
    let fake = Fake::new([]);
    let driver = fake.driver();
    let capture = driver.capture();
    for quality in [-1, 101] {
        assert!(matches!(
            capture.take(CaptureOptions {
                quality: Some(quality),
                ..CaptureOptions::default()
            }),
            Err(Error::InvalidRequest(_))
        ));
    }
    for scale in [-1.0, 0.0, f32::NAN, f32::INFINITY] {
        assert!(matches!(
            capture.take(CaptureOptions {
                scale: Some(scale),
                ..CaptureOptions::default()
            }),
            Err(Error::InvalidRequest(_))
        ));
    }
    assert!(matches!(
        capture.save(
            "/sdcard/screen.jpg",
            CaptureOptions {
                display_id: Some(-1),
                ..CaptureOptions::default()
            }
        ),
        Err(Error::InvalidRequest(_))
    ));
    for threshold in [-0.1, 1.1, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            capture.r#match(
                Template::Path("/sdcard/btn.png"),
                None,
                MatchOptions {
                    threshold: Some(threshold),
                    ..MatchOptions::default()
                }
            ),
            Err(Error::InvalidRequest(_))
        ));
    }
    assert!(matches!(
        capture.match_list(
            TemplateList::Folder("/sdcard"),
            MatchOptions {
                capture_display_id: Some(-1),
                ..MatchOptions::default()
            }
        ),
        Err(Error::InvalidRequest(_))
    ));
    for templates in [
        TemplateList::Paths(&[]),
        TemplateList::Folder(""),
        TemplateList::PathsAndFolder {
            image_paths: &[],
            image_folder: "",
        },
    ] {
        assert!(matches!(
            capture.match_list(templates, MatchOptions::default()),
            Err(Error::InvalidRequest(_))
        ));
    }
    for op in [
        CvOperation::Blur(5, Some(f64::NAN)),
        CvOperation::Scale(f64::INFINITY, None),
        CvOperation::Scale(1.0, Some(f64::NEG_INFINITY)),
        CvOperation::Rotate(f64::NAN),
    ] {
        let ops = [op];
        assert!(matches!(
            capture.r#match(
                Template::Path("/sdcard/btn.png"),
                None,
                MatchOptions {
                    template_processing: Some(&ops),
                    ..MatchOptions::default()
                }
            ),
            Err(Error::InvalidRequest(_))
        ));
        assert!(matches!(
            capture.match_list(
                TemplateList::Folder("/sdcard/templates"),
                MatchOptions {
                    screen_processing: Some(&ops),
                    ..MatchOptions::default()
                }
            ),
            Err(Error::InvalidRequest(_))
        ));
    }
    fake.finish();
}

#[test]
fn template_debug_redacts_base64_payload() {
    let base64_debug = format!("{:?}", Template::Base64(BASE64));
    assert!(!base64_debug.contains(BASE64));
    let both_debug = format!(
        "{:?}",
        Template::Base64AndPath {
            encoded_image: BASE64,
            image_path: "/sdcard/btn.png",
        }
    );
    assert!(!both_debug.contains(BASE64));
    assert!(both_debug.contains("/sdcard/btn.png"));
}

#[test]
fn capture_preserves_server_errors_and_requires_screenshot_data() {
    let mut error = post(
        "/capture/match_list",
        json!({"imageFolder":"/sdcard/templates"}),
        json!({
            "success": false, "error": {"errorType":"example.InvalidInputException","errorMessage":"cannot read directory","metadata":{"field":"imageFolder"}}
        }),
    );
    error.response.status = 400;
    let fake = Fake::new([error, post("/capture/take", json!({}), no_data())]);
    let driver = fake.driver();
    let capture = driver.capture();
    let error = capture
        .match_list(
            TemplateList::Folder("/sdcard/templates"),
            MatchOptions::default(),
        )
        .unwrap_err();
    assert!(matches!(error, Error::InvalidInput(_)));
    let details = error.server_error().unwrap();
    assert_eq!(details.status, 400);
    assert_eq!(details.error_type, "example.InvalidInputException");
    assert_eq!(details.message, "cannot read directory");
    assert_eq!(
        details.metadata.as_ref(),
        json!({"field":"imageFolder"}).as_object()
    );
    assert!(matches!(
        capture.take(CaptureOptions::default()),
        Err(Error::InvalidResponse { status: 200, .. })
    ));
    fake.finish();
}
