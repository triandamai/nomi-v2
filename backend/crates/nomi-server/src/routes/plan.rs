use nomi_agent_core::build::PlanParts;
use serde::Deserialize;

#[derive(Deserialize)]
pub struct EditPlanRequest {
    pub version: i32,
    pub title: String,
    pub parts: PlanParts,
}

#[derive(Deserialize)]
pub struct BuildPlanRequest {
    pub version: i32,
}
