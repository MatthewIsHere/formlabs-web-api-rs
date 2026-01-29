use chrono::{DateTime, Utc};
use http::Method;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::framework::endpoint::{EndpointSpec, Paged};
pub struct ListTanks {
    pub params: ListTanksParams
}

impl EndpointSpec for ListTanks {
    type Request = ();
    type Response = Paged<Tank>;

    fn method(&self) -> http::Method { Method::GET }    
    fn path(&self) -> String { "developer/v1/tanks/".to_string() }
    fn query(&self) -> Option<String> { serde_urlencoded::to_string(&self.params).ok() }
}


#[derive(Serialize)]
pub struct ListTanksParams {
    #[serde(default)]
    pub page: i32,
    #[serde(rename = "per_page", default)]
    pub page_size: i32,
}

impl Default for ListTanksParams {
    fn default() -> Self {
        Self {
            page: 1,
            page_size: 100
        }  
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Tank {
    pub serial: String,
    pub material: Option<String>,
    pub layers_printed: Option<i32>,
    pub print_time_ms: Option<i64>,
    pub heatmap: Option<String>,
    pub heatmap_gif: Option<String>,
    pub mechanical_version: Option<String>,
    pub manufacture_date: DateTime<Utc>,
    pub manufacturer: String,
    pub display_name: Option<String>,
    pub lot_number: String,
    pub last_modified: DateTime<Utc>,
    pub inside_printer: Option<String>,
    pub write_count: i32,
    pub tank_type: Option<String>,
    pub connected_group: Option<Uuid>,
    pub first_fill_date: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub last_print_date: Option<DateTime<Utc>>
}