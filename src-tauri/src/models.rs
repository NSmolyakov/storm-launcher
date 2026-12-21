use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: String,
    pub title: String,
    pub executable_path: String,
    pub cover: Option<String>,
    pub installed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_played: Option<u64>,
    #[serde(default, rename = "playTime", with = "minutes", skip_serializing_if = "Option::is_none")]
    pub play_time_seconds: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub compatibility_layer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launch_args: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub install_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub installer_path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub discovered_exes: Option<Vec<String>>,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct InstallGameResult {
    pub success: bool,
    pub executable_path: Option<String>,
    pub discovered_exes: Vec<String>,
    pub cancelled_or_empty: bool,
    pub message: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum CompatibilityLayerSource {
    Storm,
    Steam,
    Heroic,
    System,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityLayer {
    pub id: String,
    pub name: String,
    pub info: String,
    pub path: String,
    pub source: CompatibilityLayerSource,
    pub is_default: bool,
    pub installed: bool,
    pub removable: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_label: Option<String>,
    #[serde(default)]
    pub experimental: bool,
}

#[derive(Serialize, Clone, Debug)]
#[serde(rename_all = "camelCase")]
pub struct RemoteCompatibilityLayer {
    pub id: String,
    pub name: String,
    pub version: String,
    pub family: String,
    pub published_at: String,
    pub date_label: String,
    pub download_url: String,
    pub file_name: String,
    pub size_bytes: u64,
    pub size_label: String,
    pub installed: bool,
    #[serde(default)]
    pub experimental: bool,
}

mod minutes {
    use serde::{Deserialize, Deserializer, Serializer};
    pub fn serialize<S: Serializer>(seconds: &Option<u64>, serializer: S) -> Result<S::Ok, S::Error> {
        seconds.map(|s| s / 60).serialize(serializer)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<u64>, D::Error> {
        Ok(Option::<u64>::deserialize(deserializer)?.map(|m| m.saturating_mul(60)))
    }
    use serde::Serialize;
}

#[cfg(test)]
mod statistics_tests {
    use super::*;
    #[test]
    fn legacy_game_and_minutes() {
        let mut game: Game = serde_json::from_str(r#"{"id":"a","title":"A","executablePath":"a","cover":null,"installed":true}"#).unwrap();
        assert_eq!(game.play_time_seconds, None);
        game.play_time_seconds = Some(125);
        assert_eq!(serde_json::to_value(game).unwrap()["playTime"], 2);
    }
}
