//! SigmaOS-indicator-sound2 — audio output indicator backend.
//!
//! Parses `pactl list short sinks/sources`, default device
//! queries, volume/mute state, and server detection
//! (PipeWire vs PulseAudio). Inspired by GNOME sound indicator
//! and pactl conventions.

use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Device {
    pub index: u32,
    pub name: String,
    pub driver: String,
    pub spec: String,  // format description
    pub state: String, // RUNNING/SUSPENDED/IDLE...
}

#[derive(Debug, Clone)]
pub struct AudioStack {
    pub server: String, // "pipewire" | "pulseaudio" | "unknown"
    pub sinks: Vec<Device>,
    pub sources: Vec<Device>,
    pub default_sink: Option<String>,
    pub default_source: Option<String>,
    pub volumes: BTreeMap<String, u32>, // name -> percent
    pub muted: BTreeMap<String, bool>,
}

/// Parse `pactl list short sinks` rows:
/// idx name driver spec state
pub fn parse_short(text: &str) -> Vec<Device> {
    let mut out = Vec::new();
    for line in text.lines() {
        let t: Vec<&str> = line.split('\t').collect();
        if t.len() < 5 {
            continue;
        }
        let Ok(idx) = t[0].trim().parse() else {
            continue;
        };
        out.push(Device {
            index: idx,
            name: t[1].to_string(),
            driver: t[2].to_string(),
            spec: t[3].to_string(),
            state: t[4].trim().to_string(),
        });
    }
    out
}

/// Parse `Volume: front-left: 65536 / 100% / ...` style or
/// `pactl get-sink-volume` output → percent map.
pub fn parse_volume(text: &str) -> Option<u32> {
    // look for "NN%" pattern
    for tok in text.split_whitespace() {
        if let Some(p) = tok.strip_suffix('%') {
            if let Ok(v) = p.parse::<u32>() {
                return Some(v);
            }
        }
    }
    // "Volume: front-left: 43691 /  67% /" — covered above
    None
}

/// Detect mute from `pactl get-sink-mute` / `list sinks` [MUTED].
pub fn parse_mute(text: &str) -> Option<bool> {
    let t = text.trim().to_lowercase();
    if t.contains("mute: yes") || t.contains("[muted]") {
        return Some(true);
    }
    if t.contains("mute: no") || t.contains("[unmuted]") {
        return Some(false);
    }
    None
}

/// Classify audio server from `pactl info` Server Name or binary check.
pub fn detect_server(info_text: &str, pipewire_procs: usize, pulse_procs: usize) -> String {
    let info = info_text.to_lowercase();
    if info.contains("pipewire") || pipewire_procs > 0 && info.contains("pulseaudio") {
        // pactl talks PA protocol either way; check proc counts
    }
    if pipewire_procs > 0 {
        "pipewire".into()
    } else if pulse_procs > 0 {
        "pulseaudio".into()
    } else if info.contains("pipewire") {
        "pipewire".into()
    } else if info.contains("pulseaudio") {
        "pulseaudio".into()
    } else {
        "unknown".into()
    }
}

/// Active (non-suspended) device count.
pub fn active_count(devs: &[Device]) -> usize {
    devs.iter()
        .filter(|d| d.state == "RUNNING" || d.state == "IDLE")
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_short() {
        let t = "51\tsink_name\tPipeWire\ts32le 2ch 48000Hz\tSUSPENDED\n\
                 52\tusb_headset\tPipeWire\ts16le 2ch 44100Hz\tRUNNING\n";
        let d = parse_short(t);
        assert_eq!(d.len(), 2);
        assert_eq!(d[0].name, "sink_name");
        assert_eq!(d[1].state, "RUNNING");
    }

    #[test]
    fn volume_parse() {
        assert_eq!(
            parse_volume("Volume: front-left: 43691 /  67% / -14.00 dB"),
            Some(67)
        );
        assert_eq!(parse_volume("no percent here"), None);
    }

    #[test]
    fn mute_parse() {
        assert_eq!(parse_mute("Mute: yes"), Some(true));
        assert_eq!(parse_mute("Mute: no"), Some(false));
    }
}
