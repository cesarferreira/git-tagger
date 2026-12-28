use anyhow::{Context, Result, bail};
use std::process::Command;
use url::Url;

fn git(args: &[&str]) -> Result<String> {
    let out = Command::new("git")
        .args(args)
        .output()
        .context("failed to run git")?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Latest tag reachable from HEAD, or `0.0.0` when the repo has none.
pub fn latest_tag() -> String {
    git(&["describe", "--abbrev=0", "--tags"]).unwrap_or_else(|_| "0.0.0".into())
}

pub struct Commit {
    pub id: String,
    pub message: String,
}

/// Commits in `from..to`; when `from` is not a real ref (no tags yet) all commits up to `to`.
pub fn commits(from: &str, to: &str) -> Result<Vec<Commit>> {
    let range = format!("{from}..{to}");
    let log = match git(&["log", "--format=%h %s", &range]) {
        Ok(l) => l,
        Err(_) if from == "0.0.0" => git(&["log", "--format=%h %s", to])?,
        Err(e) => return Err(e),
    };
    Ok(log
        .lines()
        .filter_map(|l| l.split_once(' '))
        .map(|(id, message)| Commit {
            id: id.into(),
            message: message.into(),
        })
        .collect())
}

pub fn create_and_push_tag(tag: &str, message: &str) -> Result<()> {
    git(&["tag", "-a", tag, "-m", message])?;
    if let Err(e) = git(&["push", "origin", tag]) {
        let _ = git(&["tag", "--delete", tag]);
        return Err(e);
    }
    Ok(())
}

pub fn repo_url() -> Result<String> {
    let remote = git(&["config", "--get", "remote.origin.url"])
        .context("no `origin` remote configured")?;
    github_url(&remote).with_context(|| format!("`{remote}` is not a GitHub remote"))
}

/// Normalises ssh/git/https GitHub remotes to `https://github.com/user/repo`.
fn github_url(remote: &str) -> Option<String> {
    let remote = remote.trim().trim_end_matches('/');
    let remote = remote.strip_suffix(".git").unwrap_or(remote);
    let path = if let Some(rest) = remote.strip_prefix("git@github.com:") {
        rest
    } else {
        let rest = remote.split_once("://")?.1;
        let rest = rest.split_once('@').map_or(rest, |(_, r)| r);
        rest.strip_prefix("github.com/")?
    };
    let (user, repo) = path.split_once('/')?;
    if user.is_empty() || repo.is_empty() || repo.contains('/') {
        return None;
    }
    Some(format!("https://github.com/{user}/{repo}"))
}

pub fn new_release_url(repo_url: &str, tag: &str, body: &str, prerelease: bool) -> Result<String> {
    let mut url = Url::parse(&format!("{repo_url}/releases/new"))?;
    url.query_pairs_mut()
        .append_pair("tag", tag)
        .append_pair("body", body)
        .append_pair("prerelease", &prerelease.to_string());
    Ok(url.to_string())
}

pub fn current_folder_name() -> String {
    std::env::current_dir()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_remotes() {
        let want = Some("https://github.com/a/b".to_string());
        assert_eq!(github_url("git@github.com:a/b.git"), want);
        assert_eq!(github_url("https://github.com/a/b.git"), want);
        assert_eq!(github_url("https://github.com/a/b"), want);
        assert_eq!(github_url("ssh://git@github.com/a/b.git"), want);
        assert_eq!(github_url("git://github.com/a/b.git"), want);
        assert_eq!(github_url("git@gitlab.com:a/b.git"), None);
    }

    #[test]
    fn release_url_encodes_body() {
        let u = new_release_url("https://github.com/a/b", "1.0.0", "- x y\n\nz", false).unwrap();
        assert!(u.starts_with("https://github.com/a/b/releases/new?tag=1.0.0&body="));
        assert!(u.contains("prerelease=false"));
        assert!(!u.contains('\n') && !u.contains(' '));
    }
}
