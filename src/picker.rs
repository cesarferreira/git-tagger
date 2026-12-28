use anyhow::{Result, bail};
use colored::Colorize;
use dialoguer::console::{Key, Term};

pub struct Item {
    pub label: String,
    /// Already-styled text shown after the label.
    pub detail: String,
}

/// Single-select list with a separator line before the last item, e.g. "Other (specify)".
/// Returns the index of the chosen item.
pub fn select(prompt: &str, items: &[Item]) -> Result<usize> {
    let term = Term::stderr();
    if !term.is_term() {
        bail!("interactive selection needs a terminal; pass a bump like `tag patch`");
    }
    let last = items.len() - 1;
    let lines = items.len() + 2; // prompt + items + separator
    let mut cur = 0;

    term.hide_cursor()?;
    let result = (|| -> Result<usize> {
        loop {
            term.write_line(&format!(
                "{} {} {}",
                "?".green(),
                prompt.bold(),
                "›".dimmed()
            ))?;
            for (i, item) in items.iter().enumerate() {
                if i == last {
                    term.write_line(&format!("  {}", "───────────────".dimmed()))?;
                }
                if i == cur {
                    term.write_line(&format!(
                        "{} {}{}",
                        "❯".green(),
                        format!("{:<14}", item.label).cyan(),
                        item.detail
                    ))?;
                } else {
                    term.write_line(&format!("  {:<14}{}", item.label, item.detail))?;
                }
            }
            match term.read_key()? {
                Key::ArrowDown | Key::Char('j') | Key::Tab => cur = (cur + 1) % items.len(),
                Key::ArrowUp | Key::Char('k') | Key::BackTab => {
                    cur = (cur + items.len() - 1) % items.len()
                }
                Key::Enter | Key::Char(' ') => return Ok(cur),
                Key::Escape | Key::CtrlC | Key::Char('q') => bail!("interrupted"),
                _ => {}
            }
            term.clear_last_lines(lines)?;
        }
    })();
    term.clear_last_lines(lines)?;
    term.show_cursor()?;

    let chosen = result?;
    term.write_line(&format!(
        "{} {} {} {}",
        "✔".green(),
        prompt.bold(),
        "·".dimmed(),
        items[chosen].label.cyan()
    ))?;
    Ok(chosen)
}
