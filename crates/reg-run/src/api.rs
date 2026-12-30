//! The agent API's contract (DESIGN.md, "Agents"): its request and answer types,
//! which the server uses. Git under `/git/<project>.git/` is beside it, not in it:
//! git's own protocol.
//!
//! It serves no logs, timings, counts, unapproved files or review content; a job's
//! message is one of the server config's slugs, and a refusal's gate findings are
//! rules and declared names, never a value. Errors are fixed codes, never text from
//! a run.

use serde::{Deserialize, Serialize};

use crate::engine::Release;
use crate::gate::{FileSize, Finding};
use crate::project::Mismatch;
use crate::status::{CacheUse, Status, WaitReason};

/// The longest `wait` a status request may hold, in seconds.
pub const MAX_WAIT: u64 = 60;

/// `POST /runs`: a run of `job` at the commit `ref` (a branch name) points at.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Submission {
    pub project: String,
    #[serde(rename = "ref")]
    pub branch: String,
    pub job: String,
    /// The store this run alone uses, in place of the job's: a name as
    /// `runner.toml`'s `cache` takes.
    #[serde(default)]
    pub cache: Option<String>,
}

/// The run's id and the commit the branch resolved to (`null` when it did not).
#[derive(Debug, Serialize)]
pub struct Submitted {
    pub id: u64,
    pub commit: Option<String>,
}

/// A run's status; `message`, once the job has ended with an exit code the server
/// config names, that code's message (the admin's words, whatever the run's status
/// becomes); and on a `gate_refused:*` the gate's findings: each a rule,
/// and the file and column where the schema declares them (an undeclared one by
/// its `position`), never a value. Absent when the run was not refused or its
/// report could not be relayed; at most 100. Beside a `too_large` finding, `files`:
/// the report's sizes of the declared files. On `gate_config_mismatch`,
/// `mismatch`: which gate file is not the pinned one, and both SHA-256s; that status
/// carries no `message` and no earlier user of the `cache`, also after the job. On
/// `queued`, `wait_reason`: why the scheduler has not started the run yet (config
/// paths and budget numbers, never a value). `cache`: the job's store, its name and
/// never its path, once the job has it (who had it before) or when `submit` set the
/// name. On `interrupted`, `job_started`: whether the job had started.
#[derive(Debug, Serialize)]
pub struct RunStatus {
    pub status_version: u32,
    pub status: Status,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub findings: Option<Vec<Finding>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<FileSize>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mismatch: Option<Mismatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wait_reason: Option<WaitReason>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cache: Option<CacheUse>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub job_started: Option<bool>,
}

/// A human's note on a failed or rejected run, if there is one. It never holds a
/// value from the run: the note form says so and flags identity-number shapes.
#[derive(Debug, Serialize)]
pub struct Note {
    pub note: Option<String>,
}

/// The project's approved releases, in approval order.
#[derive(Debug, Serialize)]
pub struct Releases {
    pub releases: Vec<Release>,
}
