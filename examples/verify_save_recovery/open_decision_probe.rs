//! Optional, read-only Open decision input for the verification example.
//! This is not part of the Framework's Project storage format or public API.

use serde::Deserialize;
use std::{fs, io};
use workflow_ide_framework::{
    project::ProjectContext,
    project_resource::{ProjectDataCompatibility, ProjectDataConsistency},
};

const PROFILE_FILE: &str = "open_decision_probe.toml";

/// Strict input schema. Both axes are required even when only one is queried.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProfileInput {
    case: String,
    compatibility: CompatibilityInput,
    consistency: ConsistencyInput,
}

/// Keep the kind and its fields typed so TOML errors can identify the field.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CompatibilityInput {
    kind: CompatibilityKind,
    reason: Option<String>,
    handled: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum CompatibilityKind {
    Compatible,
    Converted,
    Incompatible,
}

/// Only the consistency axis accepts the two independent recovery flags.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ConsistencyInput {
    kind: ConsistencyKind,
    reason: Option<String>,
    can_open: Option<bool>,
    can_recover: Option<bool>,
    handled: Option<bool>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum ConsistencyKind {
    Consistent,
    Inconsistent,
}

/// Fully validated profile; no cached or active Project state lives here.
struct DecisionProfile {
    case: String,
    compatibility: ProjectDataCompatibility,
    consistency: ProjectDataConsistency,
}

/// Reject an explicitly supplied abnormal field on a normal kind.
fn reject_field(present: bool, axis: &str, field: &str) -> Result<(), String> {
    if present {
        return Err(format!("{axis}.{field} is not allowed for the normal kind"));
    }
    Ok(())
}

/// Require an abnormal kind's flag without assigning a default.
fn require_flag(value: Option<bool>, axis: &str, field: &str) -> Result<bool, String> {
    value.ok_or_else(|| format!("{axis}.{field} is required for this kind"))
}

impl CompatibilityInput {
    /// Validate kind-specific fields and preserve the exact optional reason.
    fn into_result(self) -> Result<ProjectDataCompatibility, String> {
        let axis = "compatibility";
        match self.kind {
            CompatibilityKind::Compatible => {
                reject_field(self.reason.is_some(), axis, "reason")?;
                reject_field(self.handled.is_some(), axis, "handled")?;
                Ok(ProjectDataCompatibility::Compatible)
            }
            CompatibilityKind::Converted => Ok(ProjectDataCompatibility::Converted {
                reason: self.reason,
                handled: require_flag(self.handled, axis, "handled")?,
            }),
            CompatibilityKind::Incompatible => Ok(ProjectDataCompatibility::Incompatible {
                reason: self.reason,
                handled: require_flag(self.handled, axis, "handled")?,
            }),
        }
    }
}

impl ConsistencyInput {
    /// Validate and map consistency independently of the compatibility axis.
    fn into_result(self) -> Result<ProjectDataConsistency, String> {
        let axis = "consistency";
        match self.kind {
            ConsistencyKind::Consistent => {
                reject_field(self.reason.is_some(), axis, "reason")?;
                reject_field(self.can_open.is_some(), axis, "can_open")?;
                reject_field(self.can_recover.is_some(), axis, "can_recover")?;
                reject_field(self.handled.is_some(), axis, "handled")?;
                Ok(ProjectDataConsistency::Consistent)
            }
            ConsistencyKind::Inconsistent => Ok(ProjectDataConsistency::Inconsistent {
                reason: self.reason,
                can_open: require_flag(self.can_open, axis, "can_open")?,
                can_recover: require_flag(self.can_recover, axis, "can_recover")?,
                handled: require_flag(self.handled, axis, "handled")?,
            }),
        }
    }
}

impl ProfileInput {
    /// Validate the case identifier and both decision axes before returning either.
    fn into_profile(self) -> Result<DecisionProfile, String> {
        if self.case.trim().is_empty() {
            return Err("case must not be empty or whitespace only".into());
        }
        Ok(DecisionProfile {
            case: self.case,
            compatibility: self.compatibility.into_result()?,
            consistency: self.consistency.into_result()?,
        })
    }
}

/// Read and validate the candidate's profile on each call.
///
/// Only NotFound selects the legacy path. For other read errors, preserve the
/// original io error kind; syntax and schema errors are InvalidData. Include
/// the candidate file path and actual error detail without altering the file.
fn load_profile(context: &ProjectContext) -> io::Result<Option<DecisionProfile>> {
    let path = context.application_directory().join(PROFILE_FILE);
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(io::Error::new(
                error.kind(),
                format!("Open decision profile {path:?}: {error}"),
            ));
        }
    };
    let input: ProfileInput = toml::from_str(&text).map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Open decision TOML profile {path:?}: {error}"),
        )
    })?;
    let profile = input.into_profile().map_err(|error| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            format!("Open decision profile {path:?}: {error}"),
        )
    })?;
    Ok(Some(profile))
}

/// Return the candidate's real public compatibility result and log it.
/// The caller must first perform the existing payload inspection.
pub(super) fn inspect_compatibility(
    context: &ProjectContext,
) -> io::Result<ProjectDataCompatibility> {
    let Some(profile) = load_profile(context)? else {
        return Ok(ProjectDataCompatibility::Compatible);
    };
    let result = profile.compatibility;
    println!(
        "SR-UI-03 INSPECT_PROFILE case={:?} root={:?} result={result:?}",
        profile.case,
        context.root()
    );
    Ok(result)
}

/// Return the candidate's real public consistency result and log it.
/// The caller must first perform the existing payload inspection.
pub(super) fn check_consistency(context: &ProjectContext) -> io::Result<ProjectDataConsistency> {
    let Some(profile) = load_profile(context)? else {
        return Ok(ProjectDataConsistency::Consistent);
    };
    let result = profile.consistency;
    println!(
        "SR-UI-03 CHECK_PROFILE case={:?} root={:?} result={result:?}",
        profile.case,
        context.root()
    );
    Ok(result)
}
