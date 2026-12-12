use serde::Serialize;
use std::fmt;

/// A single problem found while validating a manifest or a stylesheet.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ValidationIssue {
    /// JSON-pointer-like location, e.g. `tokens.color.accent` or `theme.css:12`.
    pub field: String,
    /// Human readable explanation (English; UIs localise by `code`).
    pub message: String,
    /// Stable machine readable code.
    pub code: &'static str,
}

impl ValidationIssue {
    pub fn new(field: impl Into<String>, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            field: field.into(),
            message: message.into(),
            code,
        }
    }
}

impl fmt::Display for ValidationIssue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {} ({})", self.field, self.message, self.code)
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    #[error("manifest is not valid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("manifest failed validation with {} issue(s): {}", .0.len(), join(.0))]
    Invalid(Vec<ValidationIssue>),
}

fn join(issues: &[ValidationIssue]) -> String {
    issues
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

/// Collects issues and turns them into a result.
#[derive(Debug, Default)]
pub struct Issues(pub Vec<ValidationIssue>);

impl Issues {
    pub fn push(&mut self, field: impl Into<String>, code: &'static str, msg: impl Into<String>) {
        self.0.push(ValidationIssue::new(field, code, msg));
    }
    pub fn extend(&mut self, other: Vec<ValidationIssue>) {
        self.0.extend(other);
    }
    pub fn into_result(self) -> Result<(), SdkError> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(SdkError::Invalid(self.0))
        }
    }
}
