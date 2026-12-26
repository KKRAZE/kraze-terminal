use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const GREEN: &str = "\x1b[38;2;118;255;3m";
const DIM: &str = "\x1b[38;2;76;150;28m";
const WHITE: &str = "\x1b[1;37m";
const RESET: &str = "\x1b[0m";

fn enabled() -> bool {
    env::var_os("KRAZE_NO_ANIMATION").is_none()
        && env::var("TERM").map(|v| v != "dumb").unwrap_or(true)
}

fn session_file() -> Option<PathBuf> {
    let home = env::var_os("HOME")?;
    Some(PathBuf::from(home).join(".kraze").join("session"))
}

fn record_session(now: u64) -> (Option<u64>, u64) {
    let Some(path) = session_file() else { return (None, 1) };
    let previous = fs::read_to_string(&path).ok();
    let mut fields = previous.as_deref().unwrap_or("").split_whitespace();
    let last = fields.next().and_then(|v| v.parse::<u64>().ok());
    let count = fields.next().and_then(|v| v.parse::<u64>().ok()).unwrap_or(0).saturating_add(1);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    let _ = fs::write(path, format!("{now} {count}\n"));
    (last, count)
}

fn ago(seconds: u64) -> String {
    if seconds < 60 { "less than a minute ago".into() }
    else if seconds < 3600 { format!("{} min ago", seconds / 60) }
    else if seconds < 86400 { format!("{} hr ago", seconds / 3600) }
    else { format!("{} days ago", seconds / 86400) }
}

fn line(text: &str, delay: u64) {
    let mut out = io::stdout();
    for ch in text.chars() {
        print!("{ch}");
        let _ = out.flush();
        if delay > 0 { thread::sleep(Duration::from_millis(delay)); }
    }
    println!();
}

fn check(label: &str, ok: bool) {
    let status = if ok { "READY" } else { "UNAVAILABLE" };
    let color = if ok { GREEN } else { DIM };
    println!("  {color}{}{status}{}{RESET}  {label}", "[ ", " ]");
}

pub fn run() {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let (last, count) = record_session(now);
    let animated = enabled();
    let logo = [
        "██╗  ██╗██████╗  █████╗ ███████╗███████╗",
        "██║ ██╔╝██╔══██╗██╔══██╗╚══███╔╝██╔════╝",
        "█████╔╝ ██████╔╝███████║  ███╔╝ █████╗  ",
        "██╔═██╗ ██╔══██╗██╔══██║ ███╔╝  ██╔══╝  ",
        "██║  ██╗██║  ██║██║  ██║███████╗███████╗",
        "╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝",
    ];

    print!("\x1b[2J\x1b[H");
    println!();
    for row in logo {
        if animated { line(&format!("{GREEN}{row}{RESET}"), 2); }
        else { println!("{GREEN}{row}{RESET}"); }
    }
    println!("{DIM}          BUILD SMARTER. WORK SIMPLER.{RESET}");
    println!("{WHITE}          KRAZE MOTION // STARTUP{RESET}");
    println!();

    let info = super::system_info();
    let ram_ok = info.iter().find(|(k, _)| k == "RAM").map(|(_, v)| v != "Not available").unwrap_or(false);
    let storage = super::storage();
    let network = super::network();
    let battery = super::battery();
    if animated { thread::sleep(Duration::from_millis(180)); }
    println!("{WHITE}  SYSTEM SCAN{RESET}");
    check("Device information", !info.is_empty());
    check("Memory telemetry", ram_ok);
    check("Storage access", !storage.contains("unavailable"));
    check("Network interface", !network.contains("unavailable") && !network.contains("Unavailable"));
    if super::detect_device() == super::DeviceKind::Android {
        check("Battery telemetry", !battery.contains("Not available"));
    }
    println!();

    println!("{WHITE}  SESSION RECAP{RESET}");
    match last {
        Some(previous) if previous > 0 => println!("{DIM}  Last launch: {}{RESET}", ago(now.saturating_sub(previous))),
        _ => println!("{DIM}  First recorded KRAZE session on this device.{RESET}"),
    }
    println!("{DIM}  Recorded launches: {count}{RESET}");
    println!();
    if animated { thread::sleep(Duration::from_millis(350)); }
    println!("{GREEN}  INITIALIZATION COMPLETE{RESET}");
    println!("{DIM}  Opening dashboard...{RESET}");
    if animated { thread::sleep(Duration::from_millis(300)); }
    println!();
}
