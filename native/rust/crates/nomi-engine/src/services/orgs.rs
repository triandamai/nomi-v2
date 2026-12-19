//! The person's workspaces (`routes/orgs.rs`) and the one projects are listed from and started in
//! (`PUT /api/preferences/project-org`), as frontend-new's shell and workspace switcher use them.

use reqwest::Method;
use serde::{Deserialize, Serialize};

use super::Services;
use crate::error::NomiError;

const ORGS: &str = "orgs";
const PREFERENCES: &str = "preferences";
const PROJECT_ORG: &str = "project-org";

/// A workspace the person is in. `role` is `owner`, `admin` or `member`; `members` counts who's
/// in it and `projects` its projects.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, serde::Serialize)]
pub struct Workspace {
    pub id: String,
    pub name: String,
    pub role: String,
    pub members: i64,
    pub projects: i64,
}

/// The person's workspaces, oldest membership first, and the one projects come from (none only
/// while they're in no workspace, or picking one failed).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WorkspaceList {
    pub workspaces: Vec<Workspace>,
    pub project_workspace_id: Option<String>,
}

#[derive(Deserialize, serde::Serialize)]
struct OrgList {
    orgs: Vec<Workspace>,
    project_org_id: Option<String>,
}

#[derive(Serialize)]
struct ProjectOrg<'a> {
    org_id: &'a str,
}

impl Services {
    /// `GET /api/orgs`. Until someone picks a workspace for projects the backend lists none, so
    /// the first one (the one they signed up with) is picked for them, as frontend-new's shell does.
    pub async fn workspaces(&self) -> Result<WorkspaceList, NomiError> {
        let list: OrgList = self.get(&[ORGS], &[]).await?;
        let mut chosen = list.project_org_id;
        if chosen.is_none() {
            if let Some(first) = list.orgs.first() {
                match self.pick_project_org(&first.id).await {
                    Ok(()) => chosen = Some(first.id.clone()),
                    Err(error) => {
                        tracing::info!(%error, "picking the first workspace for projects failed")
                    }
                }
            }
        }
        Ok(WorkspaceList {
            workspaces: list.orgs,
            project_workspace_id: chosen,
        })
    }

    /// The workspace switcher (frontend-new `chooseProjectsWorkspace`): switches the active
    /// workspace (a new access token), then lists and starts projects from it.
    pub async fn choose_project_workspace(&self, org_id: &str) -> Result<(), NomiError> {
        self.auth.switch_active_org(org_id).await?;
        self.pick_project_org(org_id).await
    }

    async fn pick_project_org(&self, org_id: &str) -> Result<(), NomiError> {
        self.call(
            Method::PUT,
            &[PREFERENCES, PROJECT_ORG],
            Some(&ProjectOrg { org_id }),
        )
        .await
    }
}
