use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::Value as JsonValue;
use serde_with::{serde_as, DisplayFromStr};
use std::collections::HashMap;

// Helper type that can deserialize both strings and integers as strings
#[derive(Debug, Clone, Default)]
pub struct NodeId(pub String);

impl std::fmt::Display for NodeId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::str::FromStr for NodeId {
    type Err = std::convert::Infallible;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(NodeId(s.to_string()))
    }
}

impl Serialize for NodeId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for NodeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct NodeIdVisitor;

        impl<'de> serde::de::Visitor<'de> for NodeIdVisitor {
            type Value = NodeId;

            fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
                formatter.write_str("a string or integer node ID")
            }

            fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_borrowed_str<E>(self, v: &'de str) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v))
            }

            fn visit_i8<E>(self, v: i8) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_i16<E>(self, v: i16) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_i32<E>(self, v: i32) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_i64<E>(self, v: i64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_u8<E>(self, v: u8) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_u16<E>(self, v: u16) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_u32<E>(self, v: u32) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }

            fn visit_u64<E>(self, v: u64) -> Result<Self::Value, E>
            where
                E: serde::de::Error,
            {
                Ok(NodeId(v.to_string()))
            }
        }

        deserializer.deserialize_any(NodeIdVisitor)
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PassiveTree {
    pub tree: String,
    pub classes: Vec<Class>,
    pub groups: HashMap<u32, Group>,
    #[serde(skip)]
    pub nodes: HashMap<String, Node>,
    #[serde(rename = "extraImages")]
    pub extra_images: Vec<ExtraImage>,
    #[serde(rename = "jewelSlots")]
    #[serde(skip)]
    pub jewel_slots: Vec<u32>,
    #[serde(skip)]
    pub assets: HashMap<String, HashMap<String, String>>,
    pub constants: Constants,
    #[serde(rename = "skillSprites")]
    #[serde(skip)]
    pub skill_sprites: SkillSprites,
    #[serde(rename = "imageZoomLevels")]
    pub image_zoom_levels: Vec<f64>,
    pub points: Points,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Class {
    pub name: String,
    pub base_str: u32,
    pub base_dex: u32,
    pub base_int: u32,
    pub ascendancies: Vec<Ascendancy>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Ascendancy {
    pub id: String,
    pub name: String,
    #[serde(rename = "flavourText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavour_text: Option<String>,
    #[serde(rename = "flavourTextColour")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavour_text_colour: Option<String>,
    #[serde(rename = "flavourTextRect")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flavour_text_rect: Option<FlavourTextRect>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FlavourTextRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[serde_as]
#[derive(Debug, Serialize, Deserialize)]
pub struct Group {
    pub x: f64,
    pub y: f64,
    pub orbits: Vec<u32>,
    #[serde(skip)]
    pub nodes: Vec<NodeId>,
}

#[serde_as]
#[serde(default)]
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Node {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub skill: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub stats: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub group: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orbit: Option<u32>,
    #[serde(rename = "orbitIndex")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orbit_index: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub out: Option<Vec<NodeId>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub r#in: Option<Vec<NodeId>>,
    #[serde(rename = "isMastery")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_mastery: Option<bool>,
    #[serde(rename = "inactiveIcon")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inactive_icon: Option<String>,
    #[serde(rename = "activeIcon")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_icon: Option<String>,
    #[serde(rename = "activeEffectImage")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_effect_image: Option<String>,
    #[serde(rename = "masteryEffects")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mastery_effects: Option<Vec<MasteryEffect>>,
    #[serde(rename = "isNotable")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_notable: Option<bool>,
    #[serde(rename = "isKeystone")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_keystone: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub recipe: Option<Vec<String>>,
    #[serde(rename = "reminderText")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub reminder_text: Option<Vec<String>>,
    #[serde(rename = "ascendancyName")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub ascendancy_name: Option<String>,
    #[serde(rename = "isAscendancyStart")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_ascendancy_start: Option<bool>,
    #[serde(rename = "isMultipleChoice")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_multiple_choice: Option<bool>,
    #[serde(rename = "isJewelSocket")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_jewel_socket: Option<bool>,
    #[serde(rename = "expansionJewel")]
    #[serde(skip_serializing_if = "Option::is_none")]
    #[serde(skip)]
    pub expansion_jewel: Option<ExpansionJewel>,
    #[serde(rename = "grantedPassivePoints")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted_passive_points: Option<u32>,
    #[serde(rename = "classStartIndex")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub class_start_index: Option<u32>,
    #[serde(rename = "grantedStrength")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted_strength: Option<u32>,
    #[serde(rename = "grantedDexterity")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted_dexterity: Option<u32>,
    #[serde(rename = "grantedIntelligence")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub granted_intelligence: Option<u32>,
}

#[serde_as]
#[derive(Debug, Serialize, Deserialize)]
pub struct ExpansionJewel {
    pub size: u32,
    pub index: u32,
    #[serde(skip)]
    pub proxy: NodeId,
    #[serde(skip)]
    pub parent: NodeId,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct MasteryEffect {
    pub effect: u32,
    pub stats: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ExtraImage {
    pub x: f64,
    pub y: f64,
    pub image: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Constants {
    pub classes: HashMap<String, u32>,
    #[serde(rename = "characterAttributes")]
    pub character_attributes: HashMap<String, u32>,
    #[serde(rename = "PSSCentreInnerRadius")]
    pub pss_centre_inner_radius: u32,
    #[serde(rename = "skillsPerOrbit")]
    pub skills_per_orbit: Vec<u32>,
    #[serde(rename = "orbitRadii")]
    pub orbit_radii: Vec<u32>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct SkillSprites {
    #[serde(rename = "normalActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normal_active: Option<Vec<SpriteSheet>>,
    #[serde(rename = "notableActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notable_active: Option<Vec<SpriteSheet>>,
    #[serde(rename = "keystoneActive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keystone_active: Option<Vec<SpriteSheet>>,
    #[serde(rename = "normalInactive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub normal_inactive: Option<Vec<SpriteSheet>>,
    #[serde(rename = "notableInactive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notable_inactive: Option<Vec<SpriteSheet>>,
    #[serde(rename = "keystoneInactive")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub keystone_inactive: Option<Vec<SpriteSheet>>,
    #[serde(rename = "mastery")]
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mastery: Option<Vec<SpriteSheet>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpriteSheet {
    pub filename: String,
    pub coords: HashMap<String, SpriteCoords>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SpriteCoords {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Points {
    #[serde(rename = "totalPoints")]
    pub total_points: u32,
    #[serde(rename = "ascendancyPoints")]
    pub ascendancy_points: u32,
}