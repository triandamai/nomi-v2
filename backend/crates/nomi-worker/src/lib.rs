//! The background loops: turns, delegations, schedules, reminders, memory, issues, billing,
//! sandboxes, attachments, background tasks and erasing closed accounts.

pub mod shutdown;
pub mod worker;
pub mod delegation_worker;
pub mod scheduler_worker;
pub mod reminders_worker;
pub mod memory_worker;
pub mod issue_worker;
pub mod billing_worker;
pub mod app_worker;
pub mod attachment_worker;
pub mod background_worker;
pub mod picture_worker;
pub mod sandbox_worker;
pub mod export_worker;
pub mod retention_worker;
pub mod waiting_alerts;
pub mod waitlist_mail;
pub mod sandbox_cleanup;
pub mod account_erasure;
pub mod pg_wake;
pub mod spawn;
