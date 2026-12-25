use serde::{Deserialize, Serialize};

macro_rules! stored_as_text {
    ($(#[$meta:meta])* $name:ident { $($(#[$variant_meta:meta])* $variant:ident = $text:literal),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, sqlx::Type)]
        #[serde(rename_all = "snake_case")]
        #[sqlx(type_name = "TEXT", rename_all = "snake_case")]
        pub enum $name { $($(#[$variant_meta])* $variant),+ }

        impl $name {
            pub fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $text),+ }
            }
        }
    };
}

stored_as_text!(Mode { #[default] Build = "build", Plan = "plan" });
stored_as_text!(Delivery { #[default] Next = "next", After = "after" });
stored_as_text!(Origin { #[default] Person = "person", Answer = "answer", SelfFix = "self_fix" });
stored_as_text!(BuildOrder { #[default] Relay = "relay", BuildFirst = "build_first" });
stored_as_text!(PageStatus { #[default] Todo = "todo", Building = "building", Done = "done", LeftOut = "left_out" });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Taken {
    Now,
    Next,
    After,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanParts {
    pub purpose: String,
    pub pages: Vec<PlanPage>,
    pub data: String,
    pub look: Option<PlanLook>,
    pub not_included: Vec<String>,
    pub assumed: Vec<String>,
    pub technical: String,
    pub existing: Option<PlanExisting>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanPage {
    pub id: String,
    pub name: String,
    pub detail: Option<String>,
    pub status: PageStatus,
    pub why: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanLook {
    pub summary: String,
    pub colors: Vec<String>,
    pub font: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlanExisting {
    pub changes: Vec<String>,
    pub stays: Vec<String>,
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuiltPage {
    pub name: String,
    pub path: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub private: bool,
}
