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
            panel.push_str("KEYBOARD SHORTCUTS\n\n↑ / ↓ / ← / →  Switch panels\nEsc             Return to Overview\nR               Redraw current panel\nQ               Quit");
        }
    }
    panel
}

fn wrap_lines(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut output = Vec::new();
    for source_line in text.lines() {
        if source_line.is_empty() {
            output.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in source_line.split_whitespace() {
            if current.is_empty() {
                if word.chars().count() <= width {
                    current.push_str(word);
                } else {
                    let mut part = String::new();
                    for ch in word.chars() {
                        if part.chars().count() == width {
                            output.push(part);
                            part = String::new();
                        }
                        part.push(ch);
                    }
                    current = part;
                }
            } else if current.chars().count() + 1 + word.chars().count() <= width {
                current.push(' ');
                current.push_str(word);
            } else {
                output.push(current);
                current = String::new();
                if word.chars().count() <= width {
                    current.push_str(word);
                } else {
                    let mut part = String::new();
                    for ch in word.chars() {
                        if part.chars().count() == width {
                            output.push(part);
                            part = String::new();
                        }
                        part.push(ch);
                    }
                    current = part;
                }
            }
        }
        if !current.is_empty() { output.push(current); }
    }
    output
}

fn put_line(out: &mut io::Stdout, x: u16, y: u16, text: &str, width: usize) -> io::Result<()> {
    let clipped: String = text.chars().take(width).collect();
    execute!(out, MoveTo(x, y))?;
    write!(out, "{clipped}")?;
    Ok(())
}

fn draw(selected: usize, panel: &str) -> io::Result<()> {
    let mut out = io::stdout();
    let (width, height) = terminal::size().unwrap_or((80, 24));
    let width = width.max(1) as usize;
    let height = height.max(1);
    execute!(out, MoveTo(0, 0), Clear(ClearType::All))?;

    put_line(&mut out, 0, 0, "K R A Z E  // CONTROL CENTER", width)?;
    put_line(&mut out, 0, 1, "Arrows: switch panel   Esc: overview   Q: quit", width)?;

    if width < 32 {
        // A single-column menu avoids collisions on very narrow terminals.
        put_line(&mut out, 0, 3, "MODULES", width)?;
        for index in 0..ITEMS.len() {
            let row = 4 + index as u16;
            let marker = if index == selected { ">" } else { " " };
            let label: String = format!("{marker} {}", ITEMS[index].0).chars().take(width).collect();
            let color = if index == selected { GREEN } else { DIM };
            execute!(out, MoveTo(0, row))?;
            write!(out, "{color}{label}{RESET}")?;
        }
        let panel_y = 11u16;
        let heading = format!("{} PANEL", ITEMS[selected].0.to_ascii_uppercase());
        put_line(&mut out, 0, panel_y, &heading, width)?;
        let panel_width = width.saturating_sub(1);
        let lines = wrap_lines(panel, panel_width);
        for (index, line) in lines.iter().enumerate() {
            let y = panel_y + 1 + index as u16;
            if y >= height.saturating_sub(1) { break; }
            put_line(&mut out, 0, y, line, panel_width)?;
        }
    } else if width < 76 {
        put_line(&mut out, 0, 3, "MODULES", width)?;
        // Two-column menu keeps the portrait layout compact.
        let col_width = (width / 2).max(10);
        for index in 0..ITEMS.len() {
            let row = 4 + (index / 2) as u16;
            let col = if index % 2 == 0 { 0 } else { col_width as u16 };
            let marker = if index == selected { ">" } else { " " };
            let label = format!("{marker} {}", ITEMS[index].0);
            let color = if index == selected { GREEN } else { DIM };
            execute!(out, MoveTo(col, row))?;
            write!(out, "{color}{label}{RESET}")?;
        }
        let panel_y = 8u16;
        let heading = format!("{} PANEL", ITEMS[selected].0.to_ascii_uppercase());
        put_line(&mut out, 0, panel_y, &heading, width)?;
        let panel_width = width.saturating_sub(1);
        let lines = wrap_lines(panel, panel_width);
        for (index, line) in lines.iter().enumerate() {
            let y = panel_y + 1 + index as u16;
            if y >= height.saturating_sub(1) { break; }
            put_line(&mut out, 0, y, line, panel_width)?;
        }
    } else {
        put_line(&mut out, 1, 3, "MODULES", 20)?;
        put_line(&mut out, 25, 3, "LIVE PANEL", width.saturating_sub(25))?;
        let panel_width = width.saturating_sub(27);
        let panel_lines = wrap_lines(panel, panel_width);
        let rows = (ITEMS.len()).max(panel_lines.len());
        for row in 0..rows {
            let y = 4 + row as u16;
            if y >= height.saturating_sub(1) { break; }
            if row < ITEMS.len() {
                let (label, _) = ITEMS[row];
                let color = if row == selected { GREEN } else { DIM };
                let marker = if row == selected { ">" } else { " " };
                execute!(out, MoveTo(1, y))?;
                write!(out, "{color}{marker} {label:<18}{RESET}")?;
            }
            if let Some(line) = panel_lines.get(row) {
                put_line(&mut out, 25, y, line, panel_width)?;
            }
        }
    }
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
    let mut panel = panel_text(ITEMS[selected].1, is_android);
    let mut should_quit = false;

    loop {
        if draw(selected, &panel).is_err() { break; }
        match event::read() {
            Ok(Event::Key(key)) => {
                let previous = selected;
                match key.code {
                    KeyCode::Up | KeyCode::Left => selected = if selected == 0 { ITEMS.len() - 1 } else { selected - 1 },
                    KeyCode::Down | KeyCode::Right => selected = (selected + 1) % ITEMS.len(),
                    KeyCode::Home => selected = 0,
                    KeyCode::End => selected = ITEMS.len() - 1,
                    KeyCode::Enter => {}
                    KeyCode::Esc => selected = 0,
                    KeyCode::Char('q') | KeyCode::Char('Q') => should_quit = true,
                    KeyCode::Char('r') | KeyCode::Char('R') => panel = panel_text(ITEMS[selected].1, is_android),
                    _ => {}
                }
                if selected != previous {
                    panel = panel_text(ITEMS[selected].1, is_android);
                }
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
