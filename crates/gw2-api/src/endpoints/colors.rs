//! `/v2/colors` endpoint — dye colors.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::items::ItemId;

/// A dye color, with how it looks on each armor material.
#[gw2_endpoint(path = "colors", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Color {
    pub id: ColorId,
    pub name: String,
    pub base_rgb: [u8; 3],
    pub cloth: ColorAppearance,
    pub leather: ColorAppearance,
    pub metal: ColorAppearance,
    /// Missing on one color (1594) as of 2026-09-27.
    #[serde(default)]
    pub fur: Option<ColorAppearance>,
    /// The dye item that unlocks this color. Missing on starter and special colors.
    #[serde(default)]
    pub item: Option<ItemId>,
    #[serde(default)]
    pub categories: Vec<ColorCategory>,
}

/// How a color looks on one armor material.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorAppearance {
    /// Signed; ranges from -68 to 127 as of 2026-09-27.
    pub brightness: i32,
    pub contrast: f64,
    /// HSL hue in degrees, 0–360.
    pub hue: u32,
    pub saturation: f64,
    pub lightness: f64,
    /// Precalculated RGB.
    pub rgb: [u8; 3],
}

/// Hue, material and rarity group of a color.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ColorCategory {
    // Hue
    Gray,
    Brown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Purple,
    // Material
    Vibrant,
    Leather,
    Metal,
    // Rarity
    Starter,
    Common,
    Uncommon,
    Rare,
    Exclusive,
}

/// The default dye of one dye channel (mount skins, skiffs, armor skins).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DyeSlot {
    pub color_id: ColorId,
    pub material: DyeMaterial,
}

/// Material a dye channel is applied to. Lowercase in JSON; not listed on the wiki.
#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum DyeMaterial {
    Cloth,
    Fur,
    Leather,
    Metal,
}
