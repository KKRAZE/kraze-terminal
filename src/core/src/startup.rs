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

fn storage_summary(raw: &str) -> String {
    raw.lines().skip(1).find_map(|row| {
        let fields: Vec<&str> = row.split_whitespace().collect();
        if fields.len() >= 6 {
            Some(format!("{} used / {} total ({} free, {})", fields[2], fields[1], fields[3], fields[4]))
        } else { None }
    }).unwrap_or_else(|| "Unavailable".into())
}

fn battery_summary(raw: &str) -> String {
    if raw.trim_start().starts_with('{') {
        let number = |key: &str| -> Option<String> {
            let marker = format!("\"{key}\"");
            let tail = raw.split_once(&marker)?.1.split_once(':')?.1.trim_start();
            let value: String = tail.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
            if value.is_empty() { None } else { Some(value) }
        };
        let word = |key: &str| -> Option<String> {
            let marker = format!("\"{key}\"");
            let tail = raw.split_once(&marker)?.1.split_once(':')?.1.trim_start();
            let value = tail.strip_prefix('"')?.split('"').next()?;
            Some(value.to_string())
        };
        let mut parts = Vec::new();
        if let Some(v) = number("percentage") { parts.push(format!("{v}%")); }
        if let Some(v) = word("status") { parts.push(v.to_ascii_uppercase()); }
        if let Some(v) = number("temperature") { parts.push(format!("{v}°C")); }
        if !parts.is_empty() { return parts.join(" | "); }
    }
    raw.trim().to_string()
}

fn network_summary(raw: &str) -> Vec<String> {
    let mut lines = Vec::new();
    for row in raw.lines() {
        let fields: Vec<&str> = row.split_whitespace().collect();
        if fields.len() < 3 || fields[0] == "lo" { continue; }
        let name = fields[0];
        let state = fields[1];
        let address = fields.iter().find(|v| v.contains('.') && v.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false)).copied();
        let label = if name.starts_with("wlan") { "Wi-Fi" }
            else if name.starts_with("rmnet") { "Mobile data" }
            else if name.starts_with("tun") { "VPN" }
            else { continue };
        let status = if state == "UP" { "Connected" } else { "Disconnected" };
        lines.push(match address {
            Some(ip) => format!("{label}: {status} ({ip})"),
            None => format!("{label}: {status}"),
        });
    }
    if lines.is_empty() { lines.push("No active network interfaces detected".into()); }
    lines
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

    println!("{WHITE}  MOBILE DASHBOARD{RESET}");
    for (key, value) in info.iter().filter(|(key, _)| ["OS", "Device", "Architecture", "RAM", "Uptime"].contains(&key.as_str())) {
        println!("  {key:<12} {value}");
    }
    println!("  STORAGE      {}", storage_summary(&storage));
    println!("  BATTERY      {}", battery_summary(&battery));
    for item in network_summary(&network) { println!("  {item}"); }
    println!();
    println!("{GREEN}  KRAZE CORE ONLINE{RESET}");
    println!("  Type khelp for commands.");

}
