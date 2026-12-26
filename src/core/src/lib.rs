mod startup;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind { Android, Desktop }

pub fn detect_device() -> DeviceKind {
    if env::var_os("ANDROID_ROOT").is_some()
        || Path::new("/system/build.prop").exists()
        || Command::new("getprop").arg("ro.build.version.release").output().map(|o| o.status.success() && !String::from_utf8_lossy(&o.stdout).trim().is_empty()).unwrap_or(false)
    { DeviceKind::Android } else { DeviceKind::Desktop }
}

pub fn terminal_width() -> usize {
    env::var("COLUMNS").ok().and_then(|v| v.parse().ok()).filter(|v| *v > 0).unwrap_or(80)
}

fn run(command: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(command).args(args).output().ok()?;
    if !output.status.success() { return None; }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn read_first_line(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.lines().next().unwrap_or("").trim().to_string()).filter(|s| !s.is_empty())
}

pub fn battery() -> String {
    if let Some(value) = run("termux-battery-status", &[]) { return value; }
    let root = Path::new("/sys/class/power_supply");
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let p = entry.path();
            let kind = fs::read_to_string(p.join("type")).unwrap_or_default();
            if kind.trim() == "Battery" {
                if let Some(capacity) = fs::read_to_string(p.join("capacity")).ok() {
                    return format!("{}%", capacity.trim());
                }
            }
        }
    }
    "Not available on this system".into()
}

pub fn system_info() -> Vec<(String, String)> {
    let os = if detect_device() == DeviceKind::Android {
        format!("Android {}", run("getprop", &["ro.build.version.release"]).unwrap_or_else(|| "(version unknown)".into()))
    } else if cfg!(target_os = "windows") { "Windows".into() }
      else if cfg!(target_os = "macos") { "macOS".into() }
      else if cfg!(target_os = "linux") { "Linux".into() }
      else { env::consts::OS.into() };
    let model = run("getprop", &["ro.product.model"]).filter(|s| !s.is_empty())
        .or_else(|| run("hostname", &[])).unwrap_or_else(|| "Unknown device".into());
    let cpu = read_first_line("/proc/cpuinfo").unwrap_or_else(|| "See OS system monitor".into());
    let ram = fs::read_to_string("/proc/meminfo").ok().and_then(|data| {
        let total = data.lines().find(|l| l.starts_with("MemTotal:"))?.split_whitespace().nth(1)?.parse::<u64>().ok()?;
        let available = data.lines().find(|l| l.starts_with("MemAvailable:"))?.split_whitespace().nth(1)?.parse::<u64>().ok()?;
        Some(format!("{} MiB used / {} MiB total", (total.saturating_sub(available))/1024, total/1024))
    }).unwrap_or_else(|| "Not available".into());
    vec![
        ("OS".into(), os),
        ("Device".into(), model),
        ("Architecture".into(), env::consts::ARCH.into()),
        ("Kernel".into(), run("uname", &["-r"]).unwrap_or_else(|| "Not available".into())),
        ("CPU".into(), cpu),
        ("RAM".into(), ram),
        ("Uptime".into(), run("uptime", &["-p"]).or_else(|| run("uptime", &[])).unwrap_or_else(|| "Not available".into())),
    ]
}

pub fn storage() -> String {
    run("df", &["-h", if cfg!(target_os = "windows") { "C:\\" } else { "." }]).unwrap_or_else(|| "Storage command unavailable".into())
}

pub fn network() -> String {
    run("ip", &["-brief", "address"]).or_else(|| run("ifconfig", &[])).unwrap_or_else(|| "Network details unavailable (install iproute2 or net-tools)".into())
}

fn animations_enabled() -> bool {
    env::var_os("KRAZE_NO_ANIMATION").is_none()
        && env::var("TERM").map(|v| v != "dumb").unwrap_or(true)
}

fn type_line(line: &str, delay_ms: u64) {
    let mut out = io::stdout();
    for ch in line.chars() {
        print!("{ch}");
        let _ = out.flush();
        if delay_ms > 0 { thread::sleep(Duration::from_millis(delay_ms)); }
    }
    println!();
}

pub fn print_header() {
    const GREEN: &str = "\x1b[38;2;118;255;3m";
    const DIM: &str = "\x1b[38;2;76;150;28m";
    const WHITE: &str = "\x1b[1;37m";
    const RESET: &str = "\x1b[0m";

    let art_a = [
        "██╗  ██╗██████╗  █████╗ ███████╗███████╗",
        "██║ ██╔╝██╔══██╗██╔══██╗╚══███╔╝██╔════╝",
        "█████╔╝ ██████╔╝███████║  ███╔╝ █████╗  ",
        "██╔═██╗ ██╔══██╗██╔══██║ ███╔╝  ██╔══╝  ",
        "██║  ██╗██║  ██║██║  ██║███████╗███████╗",
        "╚═╝  ╚═╝╚═╝  ╚═╝╚═╝  ╚═╝╚══════╝╚══════╝",
    ];
    let art_b = [
        "╭──────────────────────────────────────╮",
        "│  ██╗  ██╗██████╗  █████╗ ███████╗     │",
        "│  ██║ ██╔╝██╔══██╗██╔══██╗╚══███╔╝     │",
        "│  █████╔╝ ██████╔╝███████║  ███╔╝      │",
        "│  ██╔═██╗ ██╔══██╗██╔══██║ ███╔╝       │",
        "│  ██║  ██╗██║  ██║██║  ██║███████╗     │",
        "╰──────────────────────────────────────╯",
    ];
    let art_c = [
        "ＫＫＲＡＺＥ  //  TERMINAL",
        "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━",
        "     SYSTEMS READY  •  BUILD SMARTER",
    ];
    let art_d = [
        "      .--------------------------.",
        "      |  K R A Z E  //  CORE     |",
        "      |  [##########]  ONLINE    |",
        "      '--------------------------'",
    ];
    let art_e = [
        "  _  __ ____  ___   ______ ______",
        " | |/ // __ |/ _ | / ____// ____/",
        " |   // /_/ // __ |/ /   / __/   ",
        " |   // _, _// /_/ / /___/ /___   ",
        " |_//_/ |_|_/_____/\\____/_____/   ",
    ];
    let art_f = [
        "  +--------------------------------+",
        "  |  KRAZE TERMINAL                |",
        "  |  > ACCESS: LOCAL               |",
        "  |  > STATUS: READY               |",
        "  +--------------------------------+",
    ];
    let art_g = [
        "       [ K ]  [ R ]  [ Z ]",
        "     =======================",
        "       BUILD  /  CREATE  /  RUN",
    ];
    let art_h = [
        "  /\\  KRAZE  /\\",
        " <  > TERMINAL <  >",
        "  \\/  SYSTEMS \\/",
        "       ONLINE",
    ];

    let seed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().subsec_nanos() as usize;
    let style = seed % 8;
    let animated = animations_enabled();

    println!();
    match style {
        0 => for line in art_a { println!("{GREEN}{line}{RESET}"); },
        1 => for line in art_b { println!("{GREEN}{line}{RESET}"); },
        2 => for line in art_c { println!("{GREEN}{line}{RESET}"); },
        3 => for line in art_d { println!("{GREEN}{line}{RESET}"); },
        4 => for line in art_e { println!("{GREEN}{line}{RESET}"); },
        5 => for line in art_f { println!("{GREEN}{line}{RESET}"); },
        6 => for line in art_g { println!("{GREEN}{line}{RESET}"); },
        _ => for line in art_h { println!("{GREEN}{line}{RESET}"); },
    }
    println!("{DIM}          BUILD SMARTER. WORK SIMPLER.{RESET}");
    if animated {
        type_line(&format!("{GREEN}          [ SYSTEM INITIALIZING ]{RESET}"), 7);
    } else {
        println!("{GREEN}          [ SYSTEM INITIALIZING ]{RESET}");
    }
    println!("{DIM}          KRAZE TERMINAL  •  v0.1{RESET}");
    println!();
}

pub fn dashboard(force_mobile: bool) {
    if force_mobile { startup::run(); return; } else { print_header(); }
    let kind = if force_mobile { DeviceKind::Android } else { detect_device() };
    let title = if kind == DeviceKind::Android { "MOBILE SYSTEM" } else { "DESKTOP SYSTEM" };
    println!("\n== {title} ==");
    if terminal_width() < 60 { println!("[compact layout]"); }
    for (key, value) in system_info() { println!("{key:>14}: {value}"); }
    println!("\n== STORAGE ==\n{}", storage());
    if kind == DeviceKind::Android { println!("\n== BATTERY ==\n{}", battery()); }
    println!("\n== NETWORK ==\n{}", network());
    println!("\nKRAZE CORE ONLINE | {}", run("date", &[]).unwrap_or_default());
    println!("Type khelp for commands.");
}

pub fn help() {
    println!("KRAZE TERMINAL COMMANDS\n  k          Dashboard\n  ksys       System information\n  knet       Network information\n  kstorage   Storage information\n  kbat       Battery information\n  khelp      Help\n  kversion   Version");
}

pub fn dispatch(force_mobile: bool) {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str).unwrap_or("dashboard") {
        "dashboard" | "" => dashboard(force_mobile),
        "ksys" => for (k, v) in system_info() { println!("{k}: {v}"); },
        "knet" => println!("{}", network()),
        "kstorage" => println!("{}", storage()),
        "kbat" => println!("{}", battery()),
        "khelp" | "help" => help(),
        "kversion" => println!("KRAZE Terminal v0.1.0"),
        other => { eprintln!("Unknown command: {other}"); help(); std::process::exit(2); }
    }
}