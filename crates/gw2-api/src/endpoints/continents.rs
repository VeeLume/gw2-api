//! `/v2/continents` endpoint — continents (Tyria, the Mists) and the map data
//! below them: floors, regions, maps, and each map's points of interest, renown
//! hearts, sectors, hero challenges, adventures and mastery points.
//!
//! The tree is nested: `continents/:id/floors/:id/regions/:id/maps/:id/pois/:id`.
//! Every level is addressable on its own, and every level also holds all levels
//! below it, so one floor carries its whole map data (a Tyria floor is about 8 MB).
//! Fetch a single map for the data of one map:
//!
//! ```rust,ignore
//! let queensdale = client.continents().floors(1).regions(1).maps(4).get(15).await?;
//! ```
//!
//! The same map appears on every floor it spans, with the same content.
//!
//! Known data errors (wiki): `continent_rect` is wrong for regions added after
//! core Tyria, and many adventures are missing.

use std::collections::HashMap;

use gw2_api_macros::{gw2_endpoint, gw2_enum};
use serde::{Deserialize, Serialize};

use crate::endpoints::maps::MapId;
use crate::endpoints::masteries::{MasteryPointId, MasteryRegion};

/// A position on the continent, `[x, y]`, in continent coordinates.
pub type Coord = [f64; 2];

/// A rectangle as two corners, `[[x, y], [x, y]]`.
pub type Rect = [Coord; 2];

/// A continent.
#[gw2_endpoint(path = "continents", id_type = u32, paged)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Continent {
    pub id: ContinentId,
    pub name: String,
    /// Width and height.
    pub continent_dims: [u32; 2],
    /// Zoom levels of the map tile service.
    pub min_zoom: u32,
    pub max_zoom: u32,
    pub floors: Vec<FloorId>,
}

/// One floor of a continent, with all its regions and maps.
#[gw2_endpoint(
    path = "continents/:id/floors",
    id_type = i32,
    paged,
    parent(ContinentId),
    test_parent = (ContinentId(1),),
    check_parents((ContinentId(1),), (ContinentId(2),))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Floor {
    /// Floor ids can be negative.
    pub id: FloorId,
    /// Width and height of the floor's texture.
    pub texture_dims: [u32; 2],
    /// The part of the texture that has map tiles. Missing on some floors.
    #[serde(default)]
    pub clamped_view: Option<Rect>,
    pub regions: HashMap<RegionId, Region>,
}

/// A region of a floor (e.g. Kryta, Maguuma Jungle).
#[gw2_endpoint(
    path = "continents/:id/floors/:floor/regions",
    id_type = u32,
    paged,
    parent(ContinentId, FloorId),
    test_parent = (ContinentId(1), FloorId(1))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Region {
    pub id: RegionId,
    pub name: String,
    /// Where the region's name is drawn.
    pub label_coord: Coord,
    /// Wrong for regions added after core Tyria (wiki).
    pub continent_rect: Rect,
    pub maps: HashMap<MapId, ContinentMap>,
}

/// A map as placed on a floor, with everything on it.
///
/// `/v2/maps` describes the map itself; this is its content on the continent.
#[gw2_endpoint(
    path = "continents/:id/floors/:floor/regions/:region/maps",
    id_type = MapId,
    paged,
    parent(ContinentId, FloorId, RegionId),
    test_parent = (ContinentId(1), FloorId(1), RegionId(4))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContinentMap {
    pub id: MapId,
    pub name: String,
    pub min_level: u32,
    pub max_level: u32,
    pub default_floor: FloorId,
    /// Where the map's name is drawn. Missing on some maps.
    #[serde(default)]
    pub label_coord: Option<Coord>,
    /// The map's own coordinate space: lower-left and upper-right corners.
    pub map_rect: Rect,
    /// Where the map lies on the continent: upper-left and lower-right corners.
    pub continent_rect: Rect,
    /// Landmarks, waypoints, vistas and unlocks.
    pub points_of_interest: HashMap<PoiId, Poi>,
    /// The Orr temples; empty on every other map.
    #[serde(default)]
    pub god_shrines: Vec<GodShrine>,
    /// Renown hearts.
    pub tasks: HashMap<RenownHeartId, RenownHeart>,
    /// Hero challenges.
    pub skill_challenges: Vec<SkillChallenge>,
    /// Named areas.
    pub sectors: HashMap<SectorId, Sector>,
    pub adventures: Vec<Adventure>,
    pub mastery_points: Vec<MasteryPointOnMap>,
}

/// A point of interest: landmark, waypoint, vista or unlock.
#[gw2_endpoint(
    path = "continents/:id/floors/:floor/regions/:region/maps/:map/pois",
    id_type = u32,
    paged,
    parent(ContinentId, FloorId, RegionId, MapId),
    test_parent = (ContinentId(1), FloorId(1), RegionId(4), MapId(15))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Poi {
    pub id: PoiId,
    /// Missing on vistas, most unlocks and a few waypoints.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(rename = "type")]
    pub poi_type: PoiType,
    pub floor: FloorId,
    pub coord: Coord,
    pub chat_link: String,
    /// Only on `unlock` points (e.g. dungeon entrances).
    #[serde(default)]
    pub icon: Option<String>,
}

#[gw2_enum(lowercase)]
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PoiType {
    Landmark,
    Waypoint,
    Vista,
    /// An entrance, e.g. to a dungeon; has an icon.
    Unlock,
}

/// A renown heart.
#[gw2_endpoint(
    path = "continents/:id/floors/:floor/regions/:region/maps/:map/tasks",
    id_type = u32,
    paged,
    parent(ContinentId, FloorId, RegionId, MapId),
    test_parent = (ContinentId(1), FloorId(1), RegionId(4), MapId(15))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenownHeart {
    pub id: RenownHeartId,
    pub objective: String,
    pub level: u32,
    pub coord: Coord,
    /// The heart's area as a closed polygon.
    pub bounds: Vec<Coord>,
    pub chat_link: String,
}

/// A named area of a map.
#[gw2_endpoint(
    path = "continents/:id/floors/:floor/regions/:region/maps/:map/sectors",
    id_type = u32,
    paged,
    parent(ContinentId, FloorId, RegionId, MapId),
    test_parent = (ContinentId(1), FloorId(1), RegionId(4), MapId(15))
)]
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Sector {
    pub id: SectorId,
    /// Missing on a few sectors.
    #[serde(default)]
    pub name: Option<String>,
    pub level: u32,
    /// Usually the centre.
    pub coord: Coord,
    /// The area as a closed polygon.
    pub bounds: Vec<Coord>,
    pub chat_link: String,
}

/// An Orr temple, which switches between contested and uncontested.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GodShrine {
    pub id: u32,
    /// Uncontested name; contains `<c=…>` colour markup and `<br>`.
    pub name: String,
    pub name_contested: String,
    pub coord: Coord,
    pub poi_id: PoiId,
    pub icon: String,
    pub icon_contested: String,
}

/// A hero challenge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillChallenge {
    /// Expansion and challenge, e.g. `"0-7"` (0 is core Tyria). Missing on the
    /// End of Dragons and Visions of Eternity ones:
    /// <https://github.com/gw2-api/issues/issues/35>.
    #[serde(default)]
    pub id: Option<String>,
    pub coord: Coord,
}

/// An adventure. Many are missing from the API (wiki).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Adventure {
    /// A GUID.
    pub id: String,
    pub name: String,
    pub description: String,
    pub coord: Coord,
}

/// A mastery point on a map.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasteryPointOnMap {
    pub id: MasteryPointId,
    /// The mastery region, which sets its colour.
    pub region: MasteryRegion,
    pub coord: Coord,
}
