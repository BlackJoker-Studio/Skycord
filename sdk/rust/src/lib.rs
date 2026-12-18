//! # Skycord SDK
//!
//! The public, versioned interface between Skycord and its extensions.
//!
//! This crate defines the manifest formats for **themes**, **plugins** and
//! **soundpacks**, and the validation rules Skycord applies before it installs
//! or loads any of them. Extension authors can use it to validate their
//! packages offline exactly the way Skycord will.
//!
//! The SDK never depends on the proprietary Skycord core.

pub mod color;
pub mod common;
pub mod css;
pub mod error;
pub mod package;
pub mod palette;
pub mod plugin;
pub mod soundpack;
pub mod theme;

pub use common::{ExtensionId, ExtensionKind, LocalizedText};
pub use error::{SdkError, ValidationIssue};

/// Version of the manifest schema family described by this SDK.
pub const SCHEMA_VERSION: u32 = 1;

/// Version of this SDK crate.
pub const SDK_VERSION: &str = env!("CARGO_PKG_VERSION");

/// File name of a theme manifest inside a theme package.
pub const THEME_MANIFEST: &str = "theme.json";
/// File name of a plugin manifest inside a plugin package.
pub const PLUGIN_MANIFEST: &str = "plugin.json";
/// File name of a soundpack manifest inside a soundpack package.
pub const SOUNDPACK_MANIFEST: &str = "soundpack.json";
