//! `/v2/account/*` progress: masteries, mastery points, luck and other progression.

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::account::AccountEndpoint;
use crate::endpoints::masteries::{MasteryId, MasteryPointId};

/// Progress on one mastery track.
#[gw2_endpoint(path = "account/masteries", auth, collection)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountMastery {
    pub id: MasteryId,
    /// Index of the highest trained level in the track's `levels`; `None` if not started.
    #[serde(default)]
    pub level: Option<u32>,
}

/// Handle for `/v2/account/mastery/*`. Access via `client.account().mastery()`.
#[gw2_endpoint(path = "account/mastery", namespace, auth, no_registry)]
pub struct AccountMasteryNamespace;

/// Mastery points per region, and which points are unlocked.
#[gw2_endpoint(path = "account/mastery/points", auth)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryPoints {
    /// Regions the account has not entered are missing.
    pub totals: Vec<MasteryPointTotal>,
    pub unlocked: Vec<MasteryPointId>,
}

/// Earned and spent mastery points of one region.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryPointTotal {
    pub region: MasteryPointRegion,
    pub spent: u32,
    pub earned: u32,
}

/// Region of a mastery point total. Unlike [`MasteryRegion`](crate::endpoints::masteries::MasteryRegion),
/// the API spells these as display names.
#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum MasteryPointRegion {
    #[serde(rename = "Central Tyria")]
    CentralTyria,
    #[serde(rename = "Heart of Thorns")]
    HeartOfThorns,
    #[serde(rename = "Path of Fire")]
    PathOfFire,
    #[serde(rename = "Icebrood Saga")]
    IcebroodSaga,
    #[serde(rename = "End of Dragons")]
    EndOfDragons,
    #[serde(rename = "Secrets of the Obscure")]
    SecretsOfTheObscure,
    #[serde(rename = "Janthir Wilds")]
    JanthirWilds,
    /// Not on the wiki as of 2026-09-27.
    #[serde(rename = "Visions of Eternity")]
    VisionsOfEternity,
}

/// An account-wide progression value. `/v2/account/luck` returns only the `luck` entry.
#[gw2_endpoint(path = "account/progression", auth, collection, also("account/luck"))]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountProgress {
    pub id: ProgressionId,
    /// For `luck`: the total luck consumed.
    pub value: u64,
}

#[gw2_enum]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ProgressionId {
    #[serde(rename = "fractal_agony_impedance")]
    FractalAgonyImpedance,
    #[serde(rename = "fractal_empowerment")]
    FractalEmpowerment,
    #[serde(rename = "fractal_karmic_retribution")]
    FractalKarmicRetribution,
    #[serde(rename = "luck")]
    Luck,
}
