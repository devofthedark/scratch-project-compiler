//! The `config.json` files of a project and its sprites.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::de::{DeserializeOwned, Error};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CostumeConfig {
    pub pivot_x: f64,
    pub pivot_y: f64,
    /// See `ProjectConfig::other`.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ProjectConfig {
    pub sprites: Vec<String>,
    pub costumes: BTreeMap<String, CostumeConfig>,
    pub default_costume: String,
    /// Settings this version does not know. Kept so that rewriting the file does not lose them.
    #[serde(flatten)]
    pub other: Map<String, Value>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SpriteConfig {
    /// Has no effect: the name comes from the project's list of sprites.
    pub name: String,
    pub default_costume: String,
    pub starting_x: f64,
    pub starting_y: f64,
    pub starting_rotation: f64,
    /// Has no effect. `size` is the one that counts.
    pub starting_scale: f64,
    #[serde(deserialize_with = "whole_number")]
    pub layer: i32,
    pub volume: f64,
    pub size: f64,
    pub visible: bool,
    pub draggable: bool,
    pub rotation_style: String,
    pub costumes: BTreeMap<String, CostumeConfig>,
}

impl Default for SpriteConfig {
    fn default() -> Self {
        SpriteConfig {
            name: String::new(),
            default_costume: String::new(),
            starting_x: 0.0,
            starting_y: 0.0,
            starting_rotation: 90.0,
            starting_scale: 1.0,
            layer: 1,
            volume: 100.0,
            size: 100.0,
            visible: true,
            draggable: false,
            rotation_style: "all around".into(),
            costumes: BTreeMap::new(),
        }
    }
}

/// Accepts `2.0` for `2`, because the other numbers in these files are written that way.
fn whole_number<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i32, D::Error> {
    let number = f64::deserialize(deserializer)?;
    let whole = number as i32;
    if f64::from(whole) == number { Ok(whole) } else { Err(D::Error::custom("expected a whole number")) }
}

pub fn read<T: DeserializeOwned>(path: &Path) -> Result<T, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    // Some Windows editors start files with a byte order mark.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    serde_json::from_str(text).map_err(|e| format!("invalid config {}: {e}", path.display()))
}

pub fn write<T: Serialize>(path: &Path, config: &T) -> Result<(), String> {
    super::scaffold::write_atomic(path, &to_text(config))
}

/// Sorted keys and four-space indentation, the format these files have always had.
pub fn to_text<T: Serialize>(config: &T) -> Vec<u8> {
    let mut text = pretty(&serde_json::to_value(config).expect("configs hold only JSON types"));
    text.push(b'\n');
    text
}

pub fn pretty(value: &Value) -> Vec<u8> {
    let mut out = Vec::new();
    let formatter = serde_json::ser::PrettyFormatter::with_indent(b"    ");
    let mut serializer = serde_json::Serializer::with_formatter(&mut out, formatter);
    value.serialize(&mut serializer).expect("writing to memory cannot fail");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn existing_files_round_trip_unchanged() {
        let project = r#"{
    "costumes": {
        "c": {
            "notes": "mine",
            "pivot_x": 1.5,
            "pivot_y": 0.0
        }
    },
    "default_costume": "c",
    "notes": "mine",
    "sprites": [
        "cat"
    ]
}
"#;
        let parsed: ProjectConfig = serde_json::from_str(project).unwrap();
        assert_eq!(String::from_utf8(to_text(&parsed)).unwrap(), project);

        // As written by the C++ version.
        let sprite = r#"{
    "costumes": {},
    "default_costume": "",
    "draggable": false,
    "layer": 1,
    "name": "cat",
    "rotation_style": "all around",
    "size": 100.0,
    "starting_rotation": 90.0,
    "starting_scale": 1.0,
    "starting_x": 0.0,
    "starting_y": 0.0,
    "visible": true,
    "volume": 100.0
}
"#;
        let parsed: SpriteConfig = serde_json::from_str(sprite).unwrap();
        assert_eq!(parsed, SpriteConfig { name: "cat".into(), ..Default::default() });
        assert_eq!(String::from_utf8(to_text(&parsed)).unwrap(), sprite);
    }
}
