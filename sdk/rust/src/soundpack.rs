//! Soundpack manifest (`soundpack.json`) and the list of sound events.

use crate::common::{validate_package_path, CommonMeta};
use crate::error::{Issues, SdkError};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Audio formats a soundpack may contain.
pub const AUDIO_EXTENSIONS: &[&str] = &["wav", "ogg", "mp3"];
/// Maximum size of a single sound file.
pub const MAX_SOUND_BYTES: u64 = 2 * 1024 * 1024;

/// Events Skycord can play a sound for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SoundEvent {
    CallIncoming,
    CallOutgoing,
    CallAccepted,
    CallEnded,
    MessageReceived,
    Mention,
    FriendOnline,
    FriendOffline,
    Connected,
    Disconnected,
    Startup,
}

impl SoundEvent {
    pub const ALL: [SoundEvent; 11] = [
        Self::CallIncoming,
        Self::CallOutgoing,
        Self::CallAccepted,
        Self::CallEnded,
        Self::MessageReceived,
        Self::Mention,
        Self::FriendOnline,
        Self::FriendOffline,
        Self::Connected,
        Self::Disconnected,
        Self::Startup,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::CallIncoming => "call-incoming",
            Self::CallOutgoing => "call-outgoing",
            Self::CallAccepted => "call-accepted",
            Self::CallEnded => "call-ended",
            Self::MessageReceived => "message-received",
            Self::Mention => "mention",
            Self::FriendOnline => "friend-online",
            Self::FriendOffline => "friend-offline",
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::Startup => "startup",
        }
    }

    /// Events that should loop until stopped (ringing).
    pub fn loops(self) -> bool {
        matches!(self, Self::CallIncoming | Self::CallOutgoing)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SoundpackManifest {
    #[serde(flatten)]
    pub meta: CommonMeta,
    /// Event → package-relative audio file. Events may be left out.
    pub sounds: BTreeMap<SoundEvent, String>,
}

impl SoundpackManifest {
    pub fn from_json(src: &str) -> Result<Self, SdkError> {
        let m: Self = serde_json::from_str(src)?;
        m.validate()?;
        Ok(m)
    }

    pub fn validate(&self) -> Result<(), SdkError> {
        let mut issues = Issues::default();
        self.meta.validate(&mut issues);
        if self.sounds.is_empty() {
            issues.push(
                "sounds",
                "sounds.empty",
                "a soundpack needs at least one sound",
            );
        }
        for (ev, path) in &self.sounds {
            let f = format!("sounds.{}", ev.key());
            match validate_package_path(path) {
                Err(e) => issues.push(f, "path.invalid", e),
                Ok(()) => {
                    let ext = path.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
                    if !AUDIO_EXTENSIONS.contains(&ext.as_str()) {
                        issues.push(
                            f,
                            "path.type",
                            format!("sounds must be one of {AUDIO_EXTENSIONS:?}"),
                        );
                    }
                }
            }
        }
        issues.into_result()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses() {
        let s = SoundpackManifest::from_json(
            r#"{"schema":1,"id":"dev.example.beeps","name":"Beeps","version":"1.0.0","author":"Me",
            "license":"CC0-1.0","minSkycord":"0.1.0","sounds":{"call-incoming":"ring.wav","mention":"ping.ogg"}}"#,
        )
        .unwrap();
        assert_eq!(s.sounds.len(), 2);
    }

    #[test]
    fn rejects_bad_files() {
        for f in ["ring.exe", "../ring.wav"] {
            let src = format!(
                r#"{{"schema":1,"id":"dev.example.beeps","name":"B","version":"1.0.0","author":"Me",
                "license":"CC0-1.0","minSkycord":"0.1.0","sounds":{{"startup":"{f}"}}}}"#
            );
            assert!(SoundpackManifest::from_json(&src).is_err(), "{f}");
        }
    }

    #[test]
    fn keys_match_serde() {
        for e in SoundEvent::ALL {
            assert_eq!(
                serde_json::to_string(&e).unwrap(),
                format!("\"{}\"", e.key())
            );
        }
    }
}
