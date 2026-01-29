use chrono::{DateTime, FixedOffset};
use reqwest::Method;
use serde::{Deserialize, Deserializer, Serialize};
use strum::{Display, EnumString};
use uuid::Uuid;
use crate::framework::endpoint::{EndpointSpec, Paged};

pub struct ListPrints {
    pub params: ListPrintsParams
}

impl EndpointSpec for ListPrints {
    type Response = Paged<PrintRunWithFleetControlData>;
    type Request = ();

    fn method(&self) -> reqwest::Method { Method::GET }
    fn path(&self) -> String { "developer/v1/prints/".to_string() }
    fn query(&self) -> Option<String> { serde_urlencoded::to_string(&self.params).ok() }
}

#[derive(Serialize)]
pub struct ListPrintsParams {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<DateTime<FixedOffset>>,
    #[serde(rename = "date__gt", skip_serializing_if = "Option::is_none")]
    pub date_gt: Option<DateTime<FixedOffset>>,
    #[serde(rename = "date__lt", skip_serializing_if = "Option::is_none")]
    pub date_lt: Option<DateTime<FixedOffset>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub machine_type_id: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub material: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub printer: Option<String>,
    #[serde(default)]
    pub page: i32,
    #[serde(rename = "per_page", default)]
    pub page_size: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<PrintStatus>,
}
impl Default for ListPrintsParams {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 100,
            // Just a bunch of Nones
            date: None,
            date_gt: None,
            date_lt: None,
            machine_type_id: None,
            material: None,
            name: None,
            printer: None,
            status: None
        }
    }
}

#[derive(EnumString, Display, Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[strum(serialize_all = "SCREAMING_SNAKE_CASE")]
pub enum PrintStatus {
    Queued,
    Preprint,
    Printing,
    Pausing,
    Paused,
    Finished,
    Aborting,
    Aborted,
    Error,
    WaitingForResolution,
    Preheat,
    Precoat,
    Postcoat,
}

#[derive(Debug, Deserialize)]
pub struct PrintRunWithFleetControlData {
    pub guid: Uuid,
    pub name: String,
    pub printer: String,
    pub status: PrintStatus,
    
    #[serde(flatten)]
    pub properties: Properties,

    #[serde(flatten)]
    pub timing: Timing,

    #[serde(flatten)]
    pub media: Media,

    pub created_at: DateTime<FixedOffset>,

    #[serde(rename = "print_run_success")]
    pub outcome: Option<PrintOutcome>,

    pub parts: Option<Vec<Part>>,

    pub user: Option<User>,
    pub group: Option<Group>,

    pub note: Option<Note>,
    #[serde(deserialize_with = "empty_to_none")]
    pub message: Option<String>,
    #[serde(deserialize_with = "empty_to_none")]
    pub print_job: Option<String>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug, Clone)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum PrintFeedback {
    Unknown,
    Success,
    Failure,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct User {
    pub id: i32,
    pub username: String,
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email: Option<String>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Group {
    pub id: Uuid,
    pub name: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct PrintOutcome {
    #[serde(rename = "print_run_success")]
    pub feedback: PrintFeedback,
    #[serde(rename = "created_at")]
    pub timestamp: DateTime<FixedOffset>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Note {
    note: String,
    author: User,
    updated_at: DateTime<FixedOffset>
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Properties {
    // Important fields
    pub material_name: String,
    pub layer_count: i32,
    pub volume_ml: f64,

    // Less useful
    pub material: Option<String>,
    pub using_open_mode: Option<bool>,
    pub z_height_offset_mm: Option<f64>,
    pub firmware_version: Option<String>,
    pub cartridge: Option<String>,
    pub front_cartridge: Option<String>,
    pub back_cartridge: Option<String>,
    pub tank: Option<String>,
    pub cylinder: Option<String>,
    pub adaptive_thickness: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Timing {
    pub print_started_at: Option<DateTime<FixedOffset>>,
    pub print_finished_at: Option<DateTime<FixedOffset>>,
    pub currently_printing_layer: i32,
    pub estimated_duration_ms: i32,
    pub elapsed_duration_ms: i32,
    pub estimated_time_remaining_ms: i32,
}


#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Part {
    id: i32,
    guid: Uuid,
    display_name: Option<String>,
    end_layer: i32,
    name: Option<String>,
    raw_mesh_hash: Option<String>,
    start_layer: i32,
    volume_ml: Option<f64>,
    prepared_scene: String
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Media {
    #[serde(deserialize_with = "unwrap_thumbnail")]
    #[serde(rename = "print_thumbnail")]
    pub thumbnail_url: Option<String>,
    pub post_print_photo_url: Option<String>,
}

fn unwrap_thumbnail<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    #[derive(Deserialize)]
    struct PrintThumbnail {
        thumbnail: Option<String>,
    }

    let opt = Option::<PrintThumbnail>::deserialize(deserializer)?;
    Ok(opt.and_then(|tw| tw.thumbnail))
}
fn empty_to_none<'de, D>(deserializer: D) -> Result<Option<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let string = Option::<String>::deserialize(deserializer)?;
    if let Some(string) = &string
        && string.trim().len() == 0
    {
        Ok(None)
    } else {
        Ok(string)
    }
}