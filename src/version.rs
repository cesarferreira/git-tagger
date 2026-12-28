use anyhow::{Result, bail};
use semver::{Prerelease, Version};

pub const INCREMENTS: [&str; 7] = [
    "patch",
    "minor",
    "major",
    "prepatch",
    "preminor",
    "premajor",
    "prerelease",
];

pub fn is_increment(input: &str) -> bool {
    INCREMENTS.contains(&input)
}

/// Splits an optional leading `v` off a tag so it can be preserved on the bumped tag.
fn split_prefix(tag: &str) -> (&str, &str) {
    match tag.strip_prefix('v') {
        Some(rest) => ("v", rest),
        None => ("", tag),
    }
}

pub fn parse(tag: &str) -> Result<Version> {
    let (_, raw) = split_prefix(tag);
    match Version::parse(raw) {
        Ok(v) => Ok(v),
        Err(_) => bail!("`{tag}` is not a valid semver version"),
    }
}

fn pre(s: &str) -> Prerelease {
    Prerelease::new(s).expect("valid prerelease")
}

/// Mirrors the semantics of node-semver's `inc`.
fn increment(v: &Version, kind: &str) -> Version {
    let mut n = v.clone();
    n.build = semver::BuildMetadata::EMPTY;
    let has_pre = !v.pre.is_empty();
    match kind {
        "major" => {
            if !(has_pre && v.minor == 0 && v.patch == 0) {
                n.major += 1;
            }
            n.minor = 0;
            n.patch = 0;
            n.pre = Prerelease::EMPTY;
        }
        "minor" => {
            if !(has_pre && v.patch == 0) {
                n.minor += 1;
            }
            n.patch = 0;
            n.pre = Prerelease::EMPTY;
        }
        "patch" => {
            if !has_pre {
                n.patch += 1;
            }
            n.pre = Prerelease::EMPTY;
        }
        "premajor" => {
            n.major += 1;
            n.minor = 0;
            n.patch = 0;
            n.pre = pre("0");
        }
        "preminor" => {
            n.minor += 1;
            n.patch = 0;
            n.pre = pre("0");
        }
        "prepatch" => {
            n.patch += 1;
            n.pre = pre("0");
        }
        _ => {
            if has_pre {
                let mut ids: Vec<String> = v.pre.as_str().split('.').map(String::from).collect();
                match ids.iter().rposition(|i| i.parse::<u64>().is_ok()) {
                    Some(i) => ids[i] = (ids[i].parse::<u64>().unwrap() + 1).to_string(),
                    None => ids.push("0".into()),
                }
                n.pre = pre(&ids.join("."));
            } else {
                n.patch += 1;
                n.pre = pre("0");
            }
        }
    }
    n
}

/// Returns the next tag for `old_tag`, keeping a leading `v` if the old tag had one.
pub fn next_tag(old_tag: &str, kind: &str) -> Result<String> {
    let v = parse(old_tag)?;
    let (prefix, _) = split_prefix(old_tag);
    Ok(format!("{prefix}{}", increment(&v, kind)))
}

/// Colours `new` against `old`: the first changed segment (and any prerelease) in cyan, the rest dim.
pub fn pretty_diff(old: &str, new: &str) -> String {
    use colored::Colorize;
    let old_parts: Vec<&str> = old.split('.').collect();
    let mut changed = false;
    new.split('.')
        .enumerate()
        .map(|(i, seg)| {
            if !changed && old_parts.get(i) != Some(&seg) {
                changed = true;
                seg.cyan().dimmed().to_string()
            } else if seg.contains('-') {
                seg.cyan().dimmed().to_string()
            } else {
                seg.dimmed().to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(&".".dimmed().to_string())
}

pub fn is_prerelease(tag: &str) -> bool {
    parse(tag).map(|v| !v.pre.is_empty()).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bump(from: &str, kind: &str) -> String {
        next_tag(from, kind).unwrap()
    }

    #[test]
    fn plain_bumps() {
        assert_eq!(bump("1.2.3", "patch"), "1.2.4");
        assert_eq!(bump("1.2.3", "minor"), "1.3.0");
        assert_eq!(bump("1.2.3", "major"), "2.0.0");
    }

    #[test]
    fn pre_bumps() {
        assert_eq!(bump("1.2.3", "prepatch"), "1.2.4-0");
        assert_eq!(bump("1.2.3", "preminor"), "1.3.0-0");
        assert_eq!(bump("1.2.3", "premajor"), "2.0.0-0");
        assert_eq!(bump("1.2.3", "prerelease"), "1.2.4-0");
        assert_eq!(bump("1.2.4-0", "prerelease"), "1.2.4-1");
        assert_eq!(bump("1.2.4-beta", "prerelease"), "1.2.4-beta.0");
        assert_eq!(bump("1.2.4-beta.1", "prerelease"), "1.2.4-beta.2");
    }

    #[test]
    fn finishing_a_prerelease() {
        assert_eq!(bump("1.2.4-0", "patch"), "1.2.4");
        assert_eq!(bump("1.3.0-0", "minor"), "1.3.0");
        assert_eq!(bump("2.0.0-0", "major"), "2.0.0");
        assert_eq!(bump("1.2.4-0", "minor"), "1.3.0");
    }

    #[test]
    fn keeps_v_prefix() {
        assert_eq!(bump("v1.0.0", "minor"), "v1.1.0");
    }

    #[test]
    fn rejects_garbage() {
        assert!(next_tag("nope", "patch").is_err());
    }

    #[test]
    fn detects_prerelease() {
        assert!(is_prerelease("1.0.0-0"));
        assert!(!is_prerelease("1.0.0"));
    }
}
