use std::env;
use std::io::{self, IsTerminal, Write};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};

const GREEN: &str = "\x1b[38;2;118;255;3m";
const DIM: &str = "\x1b[38;2;105;125;105m";
const WHITE: &str = "\x1b[1;37m";
const RESET: &str = "\x1b[0m";

#[derive(Clone, Copy)]
enum Page {
    Overview,
    System,
    Network,
    Storage,
    Battery,
    Help,
}

const ITEMS: [(&str, Page); 6] = [
    ("Overview", Page::Overview),
    ("System", Page::System),
    ("Network", Page::Network),
    ("Storage", Page::Storage),
    ("Battery", Page::Battery),
    ("Help", Page::Help),
];

fn draw(selected: usize, page: Page, is_android: bool) -> io::Result<()> {
    let mut out = io::stdout();
    execute!(out, MoveTo(0, 0), Clear(ClearType::All))?;

    println!("{GREEN}  K R A Z E{RESET}  {DIM}// CONTROL CENTER{RESET}");
    println!("{DIM}  ↑ ↓ navigate   Enter open   Esc back   Q quit{RESET}");
    println!();
    println!("{WHITE}  MODULES{RESET}                         {WHITE}LIVE PANEL{RESET}");
    println!("{DIM}  ─────────────────────               ─────────────────────────────────{RESET}");

    let mut panel = String::new();
    match page {
        Page::Overview => {
            panel.push_str("  SYSTEM OVERVIEW\n\n");
            for (key, value) in crate::system_info().iter().filter(|(key, _)| ["OS", "Device", "Architecture", "RAM", "Uptime"].contains(&key.as_str())) {
                panel.push_str(&format!("  {key:<13} {value}\n"));
            }
            panel.push_str(&format!("\n  STORAGE        {}\n", crate::storage().lines().last().unwrap_or("Unavailable")));
            panel.push_str(&format!("  BATTERY        {}\n", crate::battery().replace('\n', " ")));
            panel.push_str("\n  KRAZE CORE ONLINE");
        }
        Page::System => {
            panel.push_str("  SYSTEM TELEMETRY\n\n");
            for (key, value) in crate::system_info() {
                panel.push_str(&format!("  {key:<14} {value}\n"));
            }
        }
        Page::Network => {
            panel.push_str("  NETWORK INTERFACES\n\n  ");
            panel.push_str(&crate::network().replace('\n', "\n  "));
        }
        Page::Storage => {
            panel.push_str("  STORAGE STATUS\n\n  ");
            panel.push_str(&crate::storage().replace('\n', "\n  "));
        }
        Page::Battery => {
            panel.push_str("  BATTERY STATUS\n\n  ");
            let battery = if is_android { crate::battery() } else { "Battery telemetry is available on supported devices.".to_string() };
            panel.push_str(&battery);
        }
        Page::Help => {
            panel.push_str("  KEYBOARD SHORTCUTS\n\n  ↑ / ↓     Move through modules\n  Enter     Open selected module\n  Esc       Return to module list\n  R         Refresh current panel\n  Q         Quit KRAZE Terminal\n\n  COMMANDS\n  ksys      System information\n  knet      Network information\n  kstorage  Storage information\n  kbat      Battery information\n  khelp     Show command help");
        }
    }

    for (index, (label, _)) in ITEMS.iter().enumerate() {
        let marker = if index == selected { "▶" } else { " " };
        let color = if index == selected { GREEN } else { DIM };
        println!("  {color}{marker} {label:<17}{RESET}");
    }
    println!();
    println!("{DIM}  Tip: select a module and press Enter.{RESET}");
    execute!(out, MoveTo(42, 3))?;
    write!(out, "{WHITE}{panel}{RESET}")?;
    out.flush()
}

pub fn run(is_android: bool) {
    if !io::stdout().is_terminal() || env::var_os("KRAZE_NO_TUI").is_some() {
        return;
    }

    let mut out = io::stdout();
    if terminal::enable_raw_mode().is_err() {
        return;
    }
    if execute!(out, EnterAlternateScreen, Hide).is_err() {
        let _ = terminal::disable_raw_mode();
        return;
    }

    let mut selected = 0usize;
    let mut opened = false;
    let mut should_quit = false;

    loop {
        let page = if opened { ITEMS[selected].1 } else { Page::Overview };
        if draw(selected, page, is_android).is_err() {
            break;
        }

        match event::read() {
            Ok(Event::Key(key)) => match key.code {
                KeyCode::Up | KeyCode::Left => selected = if selected == 0 { ITEMS.len() - 1 } else { selected - 1 },
                KeyCode::Down | KeyCode::Right => selected = (selected + 1) % ITEMS.len(),
                KeyCode::Home => selected = 0,
                KeyCode::End => selected = ITEMS.len() - 1,
                KeyCode::Enter => opened = true,
                KeyCode::Esc => opened = false,
                KeyCode::Char('q') | KeyCode::Char('Q') => {
                    if opened { opened = false; } else { should_quit = true; }
                }
                KeyCode::Char('r') | KeyCode::Char('R') => {}
                _ => {}
            },
            Ok(Event::Resize(_, _)) => {}
            Ok(_) => {}
            Err(_) => break,
        }
        if should_quit { break; }
    }

    let _ = execute!(out, Show, LeaveAlternateScreen);
    let _ = terminal::disable_raw_mode();
    println!("{GREEN}KRAZE CORE OFFLINE.{RESET}");
}
