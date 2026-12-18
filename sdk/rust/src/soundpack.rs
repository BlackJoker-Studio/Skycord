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
    Notification,
    UserJoined,
    UserLeft,
}

/// Events introduced after SDK 0.1. Soundpacks using them need
/// `minSkycord >= 0.2.0`, because older Skycord versions reject unknown events.
pub const EVENTS_SINCE_0_2: &[SoundEvent] = &[
    SoundEvent::Notification,
    SoundEvent::UserJoined,
    SoundEvent::UserLeft,
];

impl SoundEvent {
    pub const ALL: [SoundEvent; 14] = [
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
        Self::Notification,
        Self::UserJoined,
        Self::UserLeft,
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
            Self::Notification => "notification",
            Self::UserJoined => "user-joined",
            Self::UserLeft => "user-left",
        }
    }

    /// Events that should loop until stopped (ringing).
    pub fn loops(self) -> bool {
        matches!(self, Self::CallIncoming | Self::CallOutgoing)
    }
}

/// Check that the file content matches its audio extension, so renamed
/// executables or other files cannot pose as sounds.
pub fn audio_magic_ok(ext: &str, b: &[u8]) -> bool {
    match ext.to_ascii_lowercase().as_str() {
        "wav" => b.len() >= 12 && &b[0..4] == b"RIFF" && &b[8..12] == b"WAVE",
        "ogg" => b.starts_with(b"OggS"),
        "mp3" => b.starts_with(b"ID3") || (b.len() >= 2 && b[0] == 0xFF && (b[1] & 0xE0) == 0xE0),
        _ => false,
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
        let v02 = semver::Version::new(0, 2, 0);
        for (ev, path) in &self.sounds {
            let f = format!("sounds.{}", ev.key());
            if EVENTS_SINCE_0_2.contains(ev) && self.meta.min_skycord < v02 {
                issues.push(
                    f.clone(),
                    "event.min_version",
                    "this event needs \"minSkycord\": \"0.2.0\" or later",
                );
            }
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
    fn new_events_need_0_2() {
        let src = |min: &str| {
            format!(
                r#"{{"schema":1,"id":"dev.me.p","name":{{"en":"P"}},"version":"1.0.0","author":"me",
                "license":"CC0-1.0","minSkycord":"{min}","sounds":{{"user-joined":"j.wav"}}}}"#
            )
        };
        assert!(SoundpackManifest::from_json(&src("0.1.0")).is_err());
        assert!(SoundpackManifest::from_json(&src("0.2.0")).is_ok());
        assert_eq!(SoundEvent::ALL.len(), 14);
    }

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
    fn magic_bytes() {
        assert!(audio_magic_ok("wav", b"RIFF\x24\0\0\0WAVEfmt "));
        assert!(audio_magic_ok("ogg", b"OggS\0\x02"));
        assert!(audio_magic_ok("mp3", b"ID3\x04"));
        assert!(audio_magic_ok("mp3", &[0xFF, 0xFB, 0x90]));
        assert!(!audio_magic_ok("wav", b"MZ\x90\0"));
        assert!(!audio_magic_ok("ogg", b"RIFF"));
        assert!(!audio_magic_ok("exe", b"MZ"));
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
