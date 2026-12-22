use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct MediaTrack {
    pub service: String,
    pub player_name: String,
    pub title: String,
    pub artist: String,
    pub playing: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaAction {
    PlayPause,
    Next,
    Previous,
}

/// Queries the first active MPRIS2 media player over the Linux session D-Bus
/// using `busctl --user` (zero extra crate dependencies, zero idle daemon cost).
pub fn poll_active_player() -> Option<MediaTrack> {
    #[cfg(target_os = "linux")]
    {
        let out = Command::new("busctl")
            .args(["--user", "list", "--no-legend", "--acquired"])
            .output()
            .ok()?;
        if !out.status.success() {
            return None;
        }
        let text = String::from_utf8_lossy(&out.stdout);
        let mut service: Option<String> = None;
        for line in text.lines() {
            let name = line.split_whitespace().next().unwrap_or("");
            if name.starts_with("org.mpris.MediaPlayer2.") {
                service = Some(name.to_string());
                // Prefer active Spotify / Firefox / VLC if multiple exist
                if name.contains("spotify") || name.contains("vlc") || name.contains("mpv") {
                    break;
                }
            }
        }
        let svc = service?;
        let short = svc
            .trim_start_matches("org.mpris.MediaPlayer2.")
            .split('.')
            .next()
            .unwrap_or("Media")
            .to_string();

        let status_out = Command::new("busctl")
            .args([
                "--user",
                "get-property",
                &svc,
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2.Player",
                "PlaybackStatus",
            ])
            .output()
            .ok()?;
        let status_txt = String::from_utf8_lossy(&status_out.stdout);
        let playing = status_txt.contains("Playing");

        let meta_out = Command::new("busctl")
            .args([
                "--user",
                "get-property",
                &svc,
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2.Player",
                "Metadata",
            ])
            .output()
            .ok()?;
        let meta_txt = String::from_utf8_lossy(&meta_out.stdout);
        let (title, artist) = parse_busctl_metadata(&meta_txt);
        if title.is_empty() && !playing {
            return None;
        }
        Some(MediaTrack {
            service: svc,
            player_name: short,
            title: if title.is_empty() {
                "Unknown Track".to_string()
            } else {
                title
            },
            artist,
            playing,
        })
    }
    #[cfg(not(target_os = "linux"))]
    {
        None
    }
}

pub fn send_action(service: &str, action: MediaAction) {
    #[cfg(target_os = "linux")]
    {
        if !service.starts_with("org.mpris.MediaPlayer2.") {
            return;
        }
        let method = match action {
            MediaAction::PlayPause => "PlayPause",
            MediaAction::Next => "Next",
            MediaAction::Previous => "Previous",
        };
        let _ = Command::new("busctl")
            .args([
                "--user",
                "call",
                service,
                "/org/mpris/MediaPlayer2",
                "org.mpris.MediaPlayer2.Player",
                method,
            ])
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (service, action);
    }
}

/// Extracts `xesam:title` and first `xesam:artist` from `busctl get-property ... Metadata` output.
pub fn parse_busctl_metadata(raw: &str) -> (String, String) {
    let title = extract_quoted_after(raw, "\"xesam:title\" s \"").unwrap_or_default();
    let artist = extract_quoted_after(raw, "\"xesam:artist\" as 1 \"").unwrap_or_default();
    (title, artist)
}

fn extract_quoted_after(haystack: &str, marker: &str) -> Option<String> {
    let start = haystack.find(marker)? + marker.len();
    let mut out = String::new();
    let mut escaped = false;
    for c in haystack[start..].chars() {
        if escaped {
            out.push(c);
            escaped = false;
        } else if c == '\\' {
            escaped = true;
        } else if c == '"' {
            return Some(out);
        } else {
            out.push(c);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_busctl_metadata_cleanly() {
        let sample = r#"a{sv} 3 "xesam:title" s "Midnight City" "xesam:artist" as 1 "M83" "mpris:length" x 243000000"#;
        assert_eq!(
            parse_busctl_metadata(sample),
            ("Midnight City".to_string(), "M83".to_string())
        );
    }

    #[test]
    fn handles_escaped_quotes_in_metadata() {
        let sample = r#"a{sv} 2 "xesam:title" s "Say \"Hi\"" "xesam:artist" as 1 "Test""#;
        assert_eq!(
            parse_busctl_metadata(sample),
            ("Say \"Hi\"".to_string(), "Test".to_string())
        );
    }
}
