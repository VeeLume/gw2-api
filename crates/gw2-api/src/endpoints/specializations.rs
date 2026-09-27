//! `/v2/specializations` endpoint — core and elite specializations.

use gw2_api_macros::gw2_endpoint;
use serde::{Deserialize, Serialize};

use crate::common::Profession;
use crate::endpoints::traits::TraitId;

/// A specialization (e.g. "Dueling", or the elite "Chronomancer").
#[gw2_endpoint(path = "specializations", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Specialization {
    pub id: SpecializationId,
    pub name: String,
    pub profession: Profession,
    pub elite: bool,
    pub icon: String,
    /// Background image of the specialization panel.
    pub background: String,
    pub minor_traits: Vec<TraitId>,
    pub major_traits: Vec<TraitId>,
    /// Elite specializations with a new weapon: the trait that unlocks it.
    #[serde(default)]
    pub weapon_trait: Option<TraitId>,
    /// Elite specializations: the profession icon they replace the core one with.
    #[serde(default)]
    pub profession_icon: Option<String>,
    #[serde(default)]
    pub profession_icon_big: Option<String>,
}
