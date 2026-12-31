use std::fmt;

use serde::{Deserialize, Serialize};

use crate::{Error, command::Executor};

/// Screenshot and image matching operations, obtained from [`crate::Driver::capture`].
pub struct Capture<'driver, 'handler>(pub(super) &'driver Executor<'handler>);

/// Screenshot compression format.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ImageFormat {
    /// PNG.
    Png,
    /// JPEG.
    Jpeg,
    /// WebP.
    Webp,
    /// Lossy WebP.
    WebpLossy,
    /// Lossless WebP.
    WebpLossless,
}

/// Screenshot options. Unset fields use server defaults.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct CaptureOptions {
    /// Compression quality, 0 through 100 (default: 100).
    pub quality: Option<i32>,
    /// Compression format (default: PNG).
    pub format: Option<ImageFormat>,
    /// Positive output scale after cropping (default: 1.0).
    pub scale: Option<f32>,
    /// `[left, top, right, bottom]`, intersected with the display bounds.
    pub crop_area: Option<[i32; 4]>,
    /// Nonnegative Android display ID (default: 0).
    pub display_id: Option<i32>,
}

/// Source of a single template. All paths are on Android, not on the SDK host.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Template<'a> {
    /// A Base64-encoded template image.
    Base64(&'a str),
    /// An Android file path.
    Path(&'a str),
    /// Send both fields; the server uses the Base64 image in preference to the path.
    Base64AndPath {
        /// Base64-encoded template image.
        encoded_image: &'a str,
        /// Template file path on Android, not on the SDK host.
        image_path: &'a str,
    },
}

impl fmt::Debug for Template<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Base64(_) => f.debug_tuple("Base64").field(&"<redacted>").finish(),
            Self::Path(path) => f.debug_tuple("Path").field(path).finish(),
            Self::Base64AndPath { image_path, .. } => f
                .debug_struct("Base64AndPath")
                .field("encoded_image", &"<redacted>")
                .field("image_path", image_path)
                .finish(),
        }
    }
}

/// Sources for sequential matching. All paths are on Android, not on the SDK host.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TemplateList<'a> {
    /// A nonempty list of template file paths, in search order.
    Paths(&'a [&'a str]),
    /// A nonempty directory path containing PNG or JPEG templates.
    Folder(&'a str),
    /// Send both fields; the server uses the folder in preference to the paths.
    /// At least one field must be nonempty.
    PathsAndFolder {
        /// Template file paths on Android, not on the SDK host.
        image_paths: &'a [&'a str],
        /// Directory path on Android, not on the SDK host.
        image_folder: &'a str,
    },
}

/// Which matches to return for a single template.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MatchMode {
    /// Return only the best match (the server default).
    Best,
    /// Return local maxima above the threshold.
    LocalMaxima,
}

/// OpenCV preprocessing steps, applied in the order supplied.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CvOperation {
    /// Convert to grayscale.
    Gray,
    /// Gaussian blur with kernel size and optional sigma X (default: 0).
    Blur(i32, Option<f64>),
    /// Resize with an X factor and optional Y factor (default: 1.0).
    Scale(f64, Option<f64>),
    /// Rotate around the center by the given number of degrees.
    Rotate(f64),
    /// Flip vertically (0), horizontally (positive), or both (negative).
    Flip(i32),
    /// Crop to a rectangle specified by X, Y, width, and height.
    Crop {
        /// Left X coordinate.
        x: i32,
        /// Top Y coordinate.
        y: i32,
        /// Crop width in pixels.
        width: i32,
        /// Crop height in pixels.
        height: i32,
    },
}

/// Options shared by both template matching methods. Unset fields use server defaults.
#[derive(Debug, Default, Clone, Copy, PartialEq)]
pub struct MatchOptions<'a> {
    /// Minimum match score, 0.0 through 1.0 (default: 0.8).
    pub threshold: Option<f64>,
    /// Nonnegative Android display ID to capture (default: 0).
    pub capture_display_id: Option<i32>,
    /// Ordered preprocessing steps for the templates.
    pub template_processing: Option<&'a [CvOperation]>,
    /// Ordered preprocessing steps for the screenshot.
    pub screen_processing: Option<&'a [CvOperation]>,
}

/// Bounds of a template match after preprocessing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct MatchBounds {
    /// Top-left X coordinate.
    pub x: i32,
    /// Top-left Y coordinate.
    pub y: i32,
    /// Template width after preprocessing.
    pub width: i32,
    /// Template height after preprocessing.
    pub height: i32,
}

/// The first matching template in a list or directory, and its bounds.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageMatch {
    /// Path of the matched template on Android, not on the SDK host.
    pub image_path: String,
    /// Match bounds.
    #[serde(flatten)]
    pub bounds: MatchBounds,
}

impl Capture<'_, '_> {
    /// Returns a screenshot as a Base64 string without a data URI prefix.
    pub fn take(&self, options: CaptureOptions) -> Result<String, Error> {
        options.validate()?;
        self.0.execute(endpoint::take(options))
    }

    /// Saves a screenshot to a file path on Android, not on the SDK host.
    /// No image data is returned.
    pub fn save(&self, android_path: &str, options: CaptureOptions) -> Result<(), Error> {
        options.validate()?;
        self.0.execute(endpoint::save(android_path, options))
    }

    /// Matches a Base64 image or an Android file against the captured screen.
    /// Returns an empty list if no match is found.
    pub fn r#match(
        &self,
        template: Template<'_>,
        mode: Option<MatchMode>,
        options: MatchOptions<'_>,
    ) -> Result<Vec<MatchBounds>, Error> {
        options.validate()?;
        self.0.execute(endpoint::match_one(template, mode, options))
    }

    /// Returns the first matching template from Android files or a directory,
    /// or `None` if none match.
    pub fn match_list(
        &self,
        templates: TemplateList<'_>,
        options: MatchOptions<'_>,
    ) -> Result<Option<ImageMatch>, Error> {
        let has_source = match templates {
            TemplateList::Paths(paths) => !paths.is_empty(),
            TemplateList::Folder(folder) => !folder.is_empty(),
            TemplateList::PathsAndFolder {
                image_paths,
                image_folder,
            } => !image_paths.is_empty() || !image_folder.is_empty(),
        };
        if !has_source {
            return Err(Error::InvalidRequest(
                "a nonempty imagePaths or imageFolder is required".into(),
            ));
        }
        options.validate()?;
        self.0.execute(endpoint::match_list(templates, options))
    }
}

impl CaptureOptions {
    fn validate(self) -> Result<(), Error> {
        if self
            .quality
            .is_some_and(|quality| !(0..=100).contains(&quality))
        {
            return Err(Error::InvalidRequest("quality must be in 0..=100".into()));
        }
        if self
            .scale
            .is_some_and(|scale| !scale.is_finite() || scale <= 0.0)
        {
            return Err(Error::InvalidRequest(
                "scale must be finite and positive".into(),
            ));
        }
        validate_display(self.display_id, "displayId")
    }
}

impl MatchOptions<'_> {
    fn validate(self) -> Result<(), Error> {
        if self
            .threshold
            .is_some_and(|threshold| !(0.0..=1.0).contains(&threshold))
        {
            return Err(Error::InvalidRequest(
                "threshold must be in 0.0..=1.0".into(),
            ));
        }
        validate_display(self.capture_display_id, "captureDisplayId")?;
        validate_processing(self.template_processing)?;
        validate_processing(self.screen_processing)
    }
}

fn validate_processing(operations: Option<&[CvOperation]>) -> Result<(), Error> {
    for op in operations.into_iter().flatten().copied() {
        let valid = match op {
            CvOperation::Blur(_, Some(sigma)) => sigma.is_finite(),
            CvOperation::Scale(fx, fy) => fx.is_finite() && fy.is_none_or(f64::is_finite),
            CvOperation::Rotate(angle) => angle.is_finite(),
            CvOperation::Gray
            | CvOperation::Blur(_, None)
            | CvOperation::Flip(_)
            | CvOperation::Crop { .. } => true,
        };
        if !valid {
            return Err(Error::InvalidRequest(
                "OpenCV preprocessing float parameters must be finite".into(),
            ));
        }
    }
    Ok(())
}

fn validate_display(display: Option<i32>, name: &str) -> Result<(), Error> {
    if display.is_some_and(|id| id < 0) {
        return Err(Error::InvalidRequest(format!("{name} must be nonnegative")));
    }
    Ok(())
}

mod endpoint {
    use serde_json::{Value, json};

    use super::{
        CaptureOptions, CvOperation, ImageMatch, MatchBounds, MatchMode, MatchOptions, Template,
        TemplateList,
    };
    use crate::command::{
        decode_envelope, decode_void,
        routes::{
            CAPTURE_MATCH, CAPTURE_MATCH_LIST, CAPTURE_TAKE, Request, required, with_optional,
        },
    };

    fn take_body(options: CaptureOptions, save_path: Option<&str>) -> Value {
        with_optional(
            json!({}),
            [
                ("quality", options.quality.map(Value::from)),
                ("format", options.format.map(|value| json!(value))),
                ("scale", options.scale.map(Value::from)),
                ("cropArea", options.crop_area.map(|value| json!(value))),
                ("savePath", save_path.map(Value::from)),
                ("displayId", options.display_id.map(Value::from)),
            ],
        )
    }

    pub(super) fn take(options: CaptureOptions) -> Request<String> {
        required(CAPTURE_TAKE, Some(take_body(options, None)))
    }

    pub(super) fn save(path: &str, options: CaptureOptions) -> Request<()> {
        Request::new(
            CAPTURE_TAKE,
            Some(take_body(options, Some(path))),
            decode_void,
        )
    }

    fn processing_codes(operations: &[CvOperation]) -> Value {
        json!(
            operations
                .iter()
                .copied()
                .map(|op| match op {
                    CvOperation::Gray => "gray".into(),
                    CvOperation::Blur(size, Some(sigma)) => format!("blur:{size},{sigma}"),
                    CvOperation::Blur(size, None) => format!("blur:{size}"),
                    CvOperation::Scale(x, Some(y)) => format!("scale:{x},{y}"),
                    CvOperation::Scale(x, None) => format!("scale:{x}"),
                    CvOperation::Rotate(angle) => format!("rotate:{angle}"),
                    CvOperation::Flip(code) => format!("flip:{code}"),
                    CvOperation::Crop {
                        x,
                        y,
                        width,
                        height,
                    } => format!("crop:{x},{y},{width},{height}"),
                })
                .collect::<Vec<_>>()
        )
    }

    fn match_body(source: Value, options: MatchOptions<'_>) -> Value {
        with_optional(
            source,
            [
                ("threshold", options.threshold.map(Value::from)),
                (
                    "captureDisplayId",
                    options.capture_display_id.map(Value::from),
                ),
                (
                    "templateCvProcessingCodes",
                    options.template_processing.map(processing_codes),
                ),
                (
                    "screenCvProcessingCodes",
                    options.screen_processing.map(processing_codes),
                ),
            ],
        )
    }

    pub(super) fn match_one(
        template: Template<'_>,
        mode: Option<MatchMode>,
        options: MatchOptions<'_>,
    ) -> Request<Vec<MatchBounds>> {
        let source = match template {
            Template::Base64(image) => json!({"encodedImage": image}),
            Template::Path(path) => json!({"imagePath": path}),
            Template::Base64AndPath {
                encoded_image,
                image_path,
            } => json!({"encodedImage": encoded_image, "imagePath": image_path}),
        };
        let body = with_optional(
            match_body(source, options),
            [(
                "findFirstMatchOnly",
                mode.map(|mode| Value::from(mode == MatchMode::Best)),
            )],
        );
        required(CAPTURE_MATCH, Some(body))
    }

    pub(super) fn match_list(
        templates: TemplateList<'_>,
        options: MatchOptions<'_>,
    ) -> Request<Option<ImageMatch>> {
        let source = match templates {
            TemplateList::Paths(paths) => json!({"imagePaths": paths}),
            TemplateList::Folder(folder) => json!({"imageFolder": folder}),
            TemplateList::PathsAndFolder {
                image_paths,
                image_folder,
            } => json!({"imagePaths": image_paths, "imageFolder": image_folder}),
        };
        Request::new(
            CAPTURE_MATCH_LIST,
            Some(match_body(source, options)),
            decode_envelope,
        )
    }
}
