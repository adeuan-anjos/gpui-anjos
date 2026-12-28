// Added by gpui-anjos; see the README at the repository root.
use std::borrow::Cow;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use schemars::{JsonSchema, json_schema};

/// Axis values for variable fonts, the counterpart of CSS `font-variation-settings`
/// and `font-optical-sizing`.
///
/// - [`FontVariations::axis`] pins an axis (`"wght"`, `"opsz"`, `"GEOM"`, …) to a value,
///   like `font-variation-settings`.
/// - [`FontVariations::optical_sizing`] makes the `opsz` axis follow the font size,
///   like `font-optical-sizing: auto` in browsers.
///
/// Without explicit values, the weight and style of the [`crate::Font`] still select
/// `wght`, `ital` and `slnt`, and the platform picks the remaining axes. The default
/// value has no axes and no optical sizing, which keeps the previous behavior.
#[derive(Clone)]
pub struct FontVariations {
    axes: Arc<Vec<([u8; 4], f32)>>,
    optical_sizing: bool,
}

impl Default for FontVariations {
    /// Shares one empty list, since a default `TextStyle` is built many times per frame.
    fn default() -> Self {
        static EMPTY: std::sync::LazyLock<Arc<Vec<([u8; 4], f32)>>> =
            std::sync::LazyLock::new(|| Arc::new(Vec::new()));
        Self {
            axes: EMPTY.clone(),
            optical_sizing: false,
        }
    }
}

impl FontVariations {
    /// No axis values and no optical sizing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Pins the axis `tag` (four ASCII characters, such as `"wght"`) to `value`.
    /// Invalid tags are ignored and logged. Setting the same axis twice keeps the
    /// last value.
    pub fn axis(mut self, tag: &str, value: f32) -> Self {
        let Some(tag) = axis_tag(tag) else {
            log::error!("Incorrect font variation axis tag: {tag}");
            return self;
        };
        let axes = Arc::make_mut(&mut self.axes);
        match axes.iter_mut().find(|(existing, _)| *existing == tag) {
            Some((_, existing)) => *existing = value,
            None => axes.push((tag, value)),
        }
        self
    }

    /// Makes the `opsz` axis follow the font size, as `font-optical-sizing: auto`
    /// does in browsers. An explicit `opsz` value takes precedence.
    pub fn optical_sizing(mut self, enabled: bool) -> Self {
        self.optical_sizing = enabled;
        self
    }

    /// The pinned axis values, in insertion order.
    pub fn axes(&self) -> &[([u8; 4], f32)] {
        self.axes.as_slice()
    }

    /// The value pinned for `tag`, if any.
    pub fn value(&self, tag: &str) -> Option<f32> {
        let tag = axis_tag(tag)?;
        self.axes
            .iter()
            .find(|(existing, _)| *existing == tag)
            .map(|(_, value)| *value)
    }

    /// Whether `opsz` follows the font size.
    pub fn has_optical_sizing(&self) -> bool {
        self.optical_sizing
    }

    /// Whether this requests anything beyond the default behavior.
    pub fn is_empty(&self) -> bool {
        self.axes.is_empty() && !self.optical_sizing
    }
}

fn axis_tag(tag: &str) -> Option<[u8; 4]> {
    let bytes: [u8; 4] = tag.as_bytes().try_into().ok()?;
    bytes
        .iter()
        .all(|byte| byte.is_ascii_alphanumeric())
        .then_some(bytes)
}

impl PartialEq for FontVariations {
    fn eq(&self, other: &Self) -> bool {
        self.optical_sizing == other.optical_sizing
            && self.axes.len() == other.axes.len()
            && self
                .axes
                .iter()
                .zip(other.axes.iter())
                .all(|((a_tag, a), (b_tag, b))| a_tag == b_tag && a.to_bits() == b.to_bits())
    }
}

impl Eq for FontVariations {}

impl Hash for FontVariations {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.optical_sizing.hash(state);
        for (tag, value) in self.axes.iter() {
            tag.hash(state);
            value.to_bits().hash(state);
        }
    }
}

impl std::fmt::Debug for FontVariations {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut debug = f.debug_struct("FontVariations");
        for (tag, value) in self.axes.iter() {
            debug.field(std::str::from_utf8(tag).unwrap_or("????"), value);
        }
        debug.field("optical_sizing", &self.optical_sizing);
        debug.finish()
    }
}

/// Serialized as `{ "axes": { "wght": 500 }, "optical_sizing": true }`.
#[derive(serde::Serialize, serde::Deserialize)]
struct FontVariationsRepr {
    #[serde(default)]
    axes: std::collections::BTreeMap<String, f32>,
    #[serde(default)]
    optical_sizing: bool,
}

impl serde::Serialize for FontVariations {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        FontVariationsRepr {
            axes: self
                .axes
                .iter()
                .map(|(tag, value)| (String::from_utf8_lossy(tag).into_owned(), *value))
                .collect(),
            optical_sizing: self.optical_sizing,
        }
        .serialize(serializer)
    }
}

impl<'de> serde::Deserialize<'de> for FontVariations {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let repr = FontVariationsRepr::deserialize(deserializer)?;
        Ok(repr
            .axes
            .iter()
            .fold(FontVariations::new(), |variations, (tag, value)| {
                variations.axis(tag, *value)
            })
            .optical_sizing(repr.optical_sizing))
    }
}

impl JsonSchema for FontVariations {
    fn schema_name() -> Cow<'static, str> {
        "FontVariations".into()
    }

    fn json_schema(_: &mut schemars::SchemaGenerator) -> schemars::Schema {
        json_schema!({
            "type": "object",
            "properties": {
                "axes": {
                    "type": "object",
                    "patternProperties": {
                        "^[0-9a-zA-Z]{4}$": { "type": "number" }
                    },
                    "additionalProperties": false
                },
                "optical_sizing": { "type": "boolean" }
            },
            "additionalProperties": false
        })
    }
}

#[cfg(test)]
mod tests {
    use super::FontVariations;

    #[test]
    fn axis_replaces_existing_value_and_ignores_invalid_tags() {
        let variations = FontVariations::new()
            .axis("wght", 400.)
            .axis("wght", 500.)
            .axis("toolong", 1.)
            .axis("op!z", 1.);
        assert_eq!(variations.value("wght"), Some(500.));
        assert_eq!(variations.axes().len(), 1);
    }

    #[test]
    fn default_is_empty_and_equal_to_new() {
        assert!(FontVariations::default().is_empty());
        assert_eq!(FontVariations::default(), FontVariations::new());
        assert!(!FontVariations::new().optical_sizing(true).is_empty());
    }

    #[test]
    fn serde_round_trip() {
        let variations = FontVariations::new()
            .axis("GEOM", 25.)
            .optical_sizing(true);
        let json = serde_json::to_string(&variations).unwrap();
        let back: FontVariations = serde_json::from_str(&json).unwrap();
        assert_eq!(back, variations);
    }
}
