use sigmaos_indicator_sound2::*;
use std::process::Command;

fn pactl(args: &[&str]) -> String {
    Command::new("pactl")
        .args(args)
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

fn pgrep(pat: &str) -> usize {
    Command::new("pgrep")
        .args(["-c", "-f", pat])
        .output()
        .ok()
        .and_then(|o| String::from_utf8_lossy(&o.stdout).trim().parse().ok())
        .unwrap_or(0)
}

fn main() {
    let info = pactl(&["info"]);
    let server = detect_server(&info, pgrep("pipewire"), pgrep("pulse"));
    let sinks = parse_short(&pactl(&["list", "short", "sinks"]));
    let sources = parse_short(&pactl(&["list", "short", "sources"]));
    let def_sink = pactl(&["get-default-sink"]).trim().to_string();
    let def_src = pactl(&["get-default-source"]).trim().to_string();
    println!("server: {server}");
    println!(
        "sinks: {} ({} active)  sources: {}",
        sinks.len(),
        active_count(&sinks),
        sources.len()
    );
    println!(
        "default sink: {}",
        if def_sink.is_empty() {
            "none"
        } else {
            &def_sink
        }
    );
    println!(
        "default source: {}",
        if def_src.is_empty() { "none" } else { &def_src }
    );
    for s in sinks.iter().take(10) {
        let mark = if s.name == def_sink { "*" } else { " " };
        println!(" {mark}{} [{}] {}", s.index, s.state, s.name);
    }
    // volume of default sink
    if !def_sink.is_empty() {
        let v = pactl(&["get-sink-volume", &def_sink]);
        let pct = parse_volume(&v);
        let m = pactl(&["get-sink-mute", &def_sink]);
        println!("default volume: {:?} mute: {:?}", pct, parse_mute(&m));
    }
}
