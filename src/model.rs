use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
pub struct Task {
    pub project: String,
    pub description: String,
    pub time: f32,
    pub date: chrono::NaiveDate,
}
