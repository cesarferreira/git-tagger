mod git;
mod picker;
mod version;

use anyhow::Result;
use clap::{Parser, Subcommand};
use colored::Colorize;
use dialoguer::{
    Confirm, Input,
    console::{Style, style},
    theme::ColorfulTheme,
};

fn theme() -> ColorfulTheme {
    ColorfulTheme {
        prompt_prefix: style("?".to_string()).green(),
        prompt_suffix: style("›".to_string()).dim(),
        success_prefix: style("✔".to_string()).green(),
        success_suffix: style("·".to_string()).dim(),
        error_prefix: style("✖".to_string()).red(),
        active_item_prefix: style("❯".to_string()).green(),
        inactive_item_prefix: style(" ".to_string()),
        active_item_style: Style::new().cyan(),
        inactive_item_style: Style::new(),
        prompt_style: Style::new().bold(),
        values_style: Style::new().cyan(),
        ..ColorfulTheme::default()
    }
}

#[derive(Parser, Debug)]
#[command(
    name = "tag",
    version,
    about = "Interactive tool that helps with your git tagging",
    after_help = "Run without a command to launch the interactive UI."
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Bump the patch version
    Patch,
    /// Bump the minor version
    Minor,
    /// Bump the major version
    Major,
    /// Bump to the next prepatch version
    Prepatch,
    /// Bump to the next preminor version
    Preminor,
    /// Bump to the next premajor version
    Premajor,
    /// Bump the prerelease version
    Prerelease,
    /// List commits between two refs (default: last tag..HEAD)
    #[command(visible_aliases = ["commits", "releasenotes"])]
    Notes {
        /// Start ref (default: latest tag)
        from: Option<String>,
        /// End ref (default: HEAD)
        to: Option<String>,
    },
    /// About this tool
    About,
}

impl Command {
    fn increment(&self) -> Option<&'static str> {
        Some(match self {
            Command::Patch => "patch",
            Command::Minor => "minor",
            Command::Major => "major",
            Command::Prepatch => "prepatch",
            Command::Preminor => "preminor",
            Command::Premajor => "premajor",
            Command::Prerelease => "prerelease",
            _ => return None,
        })
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        None => interactive(),
        Some(Command::Notes { from, to }) => notes(from, to),
        Some(Command::About) => {
            println!(
                "\n {} {}",
                "Made with ❤ by".bold().white(),
                "http://cesarferreira.com".bold().green()
            );
            Ok(())
        }
        Some(cmd) => {
            let old = git::latest_tag();
            let new = version::next_tag(&old, cmd.increment().expect("bump command"))?;
            header(&old);
            println!("{}", "Commits:".bold().white());
            print_commits(&git::commits(&old, "HEAD")?);
            println!();
            release(&old, &new, &new)
        }
    }
}

fn header(old: &str) {
    println!(
        "\nTag a new version of {} {}\n",
        git::current_folder_name().bold().magenta(),
        format!("(current: {old})").dimmed()
    );
}

fn print_commits(commits: &[git::Commit]) {
    for c in commits {
        println!("- {} {}", c.id.yellow().dimmed(), c.message);
    }
}

fn notes_body(commits: &[git::Commit], repo_url: &str, from: &str, to: &str) -> String {
    let mut body: String = commits
        .iter()
        .map(|c| format!("- {} {}\n", c.id, c.message))
        .collect();
    body.push_str(&format!("\n{repo_url}/compare/{from}...{to}"));
    body
}

fn notes(from: Option<String>, to: Option<String>) -> Result<()> {
    let from = from.unwrap_or_else(git::latest_tag);
    let to = to.unwrap_or_else(|| "HEAD".into());
    let commits = git::commits(&from, &to)?;
    println!();
    if commits.is_empty() {
        println!(
            "{}",
            format!("No commits between {from} and {to}")
                .bold()
                .yellow()
        );
    } else {
        println!("{}", "Commits:".bold().white());
        print_commits(&commits);
        if let Ok(url) = git::repo_url() {
            println!("\n{url}/compare/{from}...{to}");
        }
    }
    Ok(())
}

fn interactive() -> Result<()> {
    let old = git::latest_tag();
    header(&old);

    let commits = git::commits(&old, "HEAD")?;
    if commits.is_empty() {
        println!("{}", "No commits since the last tag".bold().yellow());
    } else {
        println!("{}", "Commits:".bold().white());
        print_commits(&commits);
    }
    println!();

    let theme = theme();
    let mut items: Vec<picker::Item> = version::INCREMENTS
        .iter()
        .map(|inc| {
            let next = version::next_tag(&old, inc).unwrap_or_default();
            picker::Item {
                label: inc.to_string(),
                detail: version::pretty_diff(&old, &next),
            }
        })
        .collect();
    items.push(picker::Item {
        label: "Other (specify)".into(),
        detail: String::new(),
    });

    let choice = picker::select("Select semver increment or specify new version", &items)?;

    let new = if let Some(inc) = version::INCREMENTS.get(choice) {
        version::next_tag(&old, inc)?
    } else {
        let old_v = version::parse(&old)?;
        let input: String = Input::with_theme(&theme)
            .with_prompt("Version")
            .validate_with(|input: &String| -> Result<(), String> {
                if version::is_increment(input) {
                    return Ok(());
                }
                let v = version::parse(input).map_err(|_| {
                    "Please specify a valid semver, for example, `1.2.3`. See http://semver.org"
                        .to_string()
                })?;
                if v <= old_v {
                    return Err(format!("Version must be greater than {old}"));
                }
                Ok(())
            })
            .interact_text()?;
        if version::is_increment(&input) {
            version::next_tag(&old, &input)?
        } else {
            input
        }
    };

    let message: String = Input::with_theme(&theme)
        .with_prompt("What message should the tag have")
        .default(new.clone())
        .interact_text()?;

    release(&old, &new, &message)
}

/// Confirm, create + push the tag, then open the prefilled GitHub release draft.
fn release(old: &str, new: &str, message: &str) -> Result<()> {
    let confirmed = Confirm::with_theme(&theme())
        .with_prompt(format!(
            "Will bump from {} to {}. Continue?",
            old.bold().green(),
            new.bold().green()
        ))
        .default(true)
        .interact()?;
    println!();
    if !confirmed {
        println!("\n{}\n", "Thanks for wasting my time 😪".bold().yellow());
        return Ok(());
    }

    println!("{} Pushing {}", "›".dimmed(), new.bold().green());
    if let Err(e) = git::create_and_push_tag(new, message) {
        eprintln!("{} {e}", "✖".red());
        std::process::exit(1);
    }
    println!(
        "{} {} {} published 🎉",
        "✔".green(),
        git::current_folder_name().bold().white(),
        new.bold().green()
    );

    open_release_draft(old, new);
    Ok(())
}

/// Opens the prefilled GitHub release draft. The tag is already pushed by now,
/// so problems here are reported gently and never fail the command.
fn open_release_draft(old: &str, new: &str) {
    let Ok(repo_url) = git::repo_url() else {
        println!(
            "{}",
            "  No GitHub remote, skipping the release draft.".dimmed()
        );
        return;
    };
    let url = git::commits(old, new).and_then(|commits| {
        let body = notes_body(&commits, &repo_url, old, new);
        git::new_release_url(&repo_url, new, &body, version::is_prerelease(new))
    });
    let Ok(url) = url else {
        return;
    };

    if open::that(&url).is_ok() {
        println!("{} Opened the release draft in your browser", "✔".green());
    } else {
        let short = format!("{repo_url}/releases/new?tag={new}");
        let label = short.trim_start_matches("https://");
        println!(
            "\n{} Couldn't open a browser. Draft the release here:\n  \x1b]8;;{url}\x1b\\{}\x1b]8;;\x1b\\",
            "!".yellow(),
            label.cyan().underline()
        );
    }
}
