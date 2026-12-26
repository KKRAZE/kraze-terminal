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
enum Page { Overview, System, Network, Storage, Battery, Help }

const ITEMS: [(&str, Page); 6] = [
    ("Overview", Page::Overview),
    ("System", Page::System),
    ("Network", Page::Network),
    ("Storage", Page::Storage),
    ("Battery", Page::Battery),
    ("Help", Page::Help),
];

fn panel_text(page: Page, is_android: bool) -> String {
    let mut panel = String::new();
    match page {
        Page::Overview => {
            panel.push_str("SYSTEM OVERVIEW\n\n");
            for (key, value) in crate::system_info().iter().filter(|(key, _)| ["OS", "Device", "Architecture", "RAM", "Uptime"].contains(&key.as_str())) {
                panel.push_str(&format!("{key:<13} {value}\n"));
            }
            panel.push_str(&format!("\nSTORAGE        {}\n", crate::storage().lines().last().unwrap_or("Unavailable")));
            panel.push_str(&format!("BATTERY        {}\n", crate::battery().replace('\n', " ")));
            panel.push_str("\nKRAZE CORE ONLINE");
        }
        Page::System => {
            panel.push_str("SYSTEM TELEMETRY\n\n");
            for (key, value) in crate::system_info() {
                panel.push_str(&format!("{key:<14} {value}\n"));
            }
        }
        Page::Network => {
            panel.push_str("NETWORK INTERFACES\n\n");
            panel.push_str(&crate::network());
        }
        Page::Storage => {
            panel.push_str("STORAGE STATUS\n\n");
            panel.push_str(&crate::storage());
        }
        Page::Battery => {
            panel.push_str("BATTERY STATUS\n\n");
            if is_android { panel.push_str(&crate::battery()); }
            else { panel.push_str("Battery telemetry is available on supported devices."); }
        }
        Page::Help => {
            panel.push_str("KEYBOARD SHORTCUTS\n\n↑ / ↓ / ← / →  Move through modules\nEnter           Select module\nEsc             Return to Overview\nR               Refresh\nQ               Quit");
        }
    }
    panel
}

fn draw(selected: usize, is_android: bool) -> io::Result<()> {
    let mut out = io::stdout();
    let (width, _) = terminal::size().unwrap_or((80, 24));
    execute!(out, MoveTo(0, 0), Clear(ClearType::All))?;

    println!("{GREEN} K R A Z E{RESET}  {DIM}// CONTROL CENTER{RESET}");
    println!("{DIM} ↑ ↓ navigate   Enter select   Esc overview   Q quit{RESET}");
    println!();

    let page = ITEMS[selected].1;
    if width < 76 {
        // Termux screens are narrow: stack the menu and content vertically.
        println!("{WHITE} MODULES{RESET}");
        for (index, (label, _)) in ITEMS.iter().enumerate() {
            if index == selected {
                println!(" {GREEN}▶ {label}{RESET}");
            } else {
                println!(" {DIM}  {label}{RESET}");
            }
        }
        println!();
        println!("{DIM} ────────────────────────────────{RESET}");
        println!("{WHITE} {}{RESET}", ITEMS[selected].0.to_ascii_uppercase());
        println!("{}", panel_text(page, is_android));
    } else {
        println!("{WHITE} MODULES{RESET}                              {WHITE}LIVE PANEL{RESET}");
        println!("{DIM} ─────────────────────               ─────────────────────────────────{RESET}");
        let lines: Vec<&str> = panel_text(page, is_android).lines().collect();
        let menu_rows = ITEMS.len().max(lines.len());
        for row in 0..menu_rows {
            if row < ITEMS.len() {
                let (label, _) = ITEMS[row];
                if row == selected {
                    write!(out, "{GREEN} ▶ {label:<17}{RESET}")?;
                } else {
                    write!(out, "{DIM}   {label:<17}{RESET}")?;
                }
            } else {
                write!(out, "                    ")?;
            }
            if let Some(line) = lines.get(row) {
                write!(out, "   {WHITE}{line}{RESET}")?;
            }
            writeln!(out)?;
        }
    }
    println!();
    println!("{DIM} R refresh  |  Home first  |  End last  |  Q quit{RESET}");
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
    let mut should_quit = false;

    loop {
        if draw(selected, is_android).is_err() { break; }

        match event::read() {
            Ok(Event::Key(key)) => match key.code {
                KeyCode::Up | KeyCode::Left => selected = if selected == 0 { ITEMS.len() - 1 } else { selected - 1 },
                KeyCode::Down | KeyCode::Right => selected = (selected + 1) % ITEMS.len(),
                KeyCode::Home => selected = 0,
                KeyCode::End => selected = ITEMS.len() - 1,
                KeyCode::Enter => {}
                KeyCode::Esc => selected = 0,
                KeyCode::Char('q') | KeyCode::Char('Q') => should_quit = true,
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
