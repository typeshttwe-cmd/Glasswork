//! Extensions are JSON manifests dropped into `%APPDATA%\Glasswork\extensions`.
//! They are declarative (no code is loaded into Glasswork) and can add:
//!
//! * Spotlight commands: a keyword that opens a URL, file or program, with
//!   `{query}` replaced by what the user typed.
//! * Island modules: a line of text produced by running a program on an
//!   interval (stdout's first line is shown), e.g. a build status or a stock
//!   ticker script.
//!
//! ```json
//! {
//!   "name": "Developer tools",
//!   "version": "1.0",
//!   "commands": [{ "keyword": "npm", "title": "Search npm", "target": "https://www.npmjs.com/search?q={query}" }],
//!   "islandModules": [{ "id": "git", "title": "Git", "program": "git", "args": ["-C", "C:\\src", "branch", "--show-current"], "intervalSecs": 30 }]
//! }
//! ```

use crate::settings::CustomCommand;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct IslandModuleDef {
    pub id: String,
    pub title: String,
    pub program: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default = "default_interval")]
    pub interval_secs: u64,
    /// Optional emoji or single glyph shown beside the text.
    #[serde(default)]
    pub glyph: String,
}

fn default_interval() -> u64 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub name: String,
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub commands: Vec<CustomCommand>,
    #[serde(default)]
    pub island_modules: Vec<IslandModuleDef>,
}

impl Manifest {
    /// What this extension can start on the computer: island module
    /// programs, and command targets that are not web addresses. Empty
    /// means it only opens web pages.
    pub fn programs(&self) -> Vec<String> {
        let mut out: Vec<String> = self
            .island_modules
            .iter()
            .map(|m| {
                let args = m.args.join(" ");
                format!("{} {}", m.program, args).trim().to_string()
                    + &format!(" (every {}s)", m.interval_secs)
            })
            .collect();
        for c in &self.commands {
            let t = c.target.trim().to_lowercase();
            if !(t.starts_with("https://") || t.starts_with("http://")) {
                out.push(format!("{} {}", c.target, c.args).trim().to_string());
            }
        }
        out
    }

    /// A fingerprint of everything the extension can do. Approval is tied
    /// to it, so editing the file (or replacing it with another of the same
    /// name) needs approval again.
    pub fn fingerprint(&self, file: &str) -> String {
        let body = serde_json::to_string(&(file, &self.commands, &self.island_modules))
            .unwrap_or_default();
        // FNV-1a, 64-bit: stable across versions and platforms.
        let mut h: u64 = 0xcbf29ce484222325;
        for b in body.bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001b3);
        }
        format!("{h:016x}")
    }

    pub fn parse(text: &str) -> Result<Self, String> {
        let mut m: Manifest = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if m.name.trim().is_empty() {
            return Err("Extension needs a \"name\".".into());
        }
        m.commands
            .retain(|c| !c.keyword.trim().is_empty() && !c.target.trim().is_empty());
        m.island_modules
            .retain(|x| !x.id.is_empty() && !x.program.is_empty());
        for x in &mut m.island_modules {
            x.interval_secs = x.interval_secs.clamp(5, 86_400);
        }
        Ok(m)
    }
}

/// Splits Spotlight input into a command keyword and the rest, if the first
/// word matches one of `commands`.
pub fn match_command<'a>(
    input: &'a str,
    commands: &'a [CustomCommand],
) -> Option<(&'a CustomCommand, &'a str)> {
    let input = input.trim_start();
    let (head, rest) = match input.split_once(char::is_whitespace) {
        Some((h, r)) => (h, r.trim()),
        None => (input, ""),
    };
    commands
        .iter()
        .find(|c| c.keyword.eq_ignore_ascii_case(head))
        .map(|c| (c, rest))
}

/// Replaces `{query}` with the URL-encoded query when the target is a URL,
/// otherwise with the raw text.
pub fn expand_target(target: &str, query: &str) -> String {
    let is_url = target.contains("://");
    let q = if is_url {
        url_encode(query)
    } else {
        query.to_string()
    };
    target.replace("{query}", &q)
}

pub fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(b as char)
            }
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_manifest_and_drops_invalid_entries() {
        let m = Manifest::parse(
            r#"{"name":"Dev","commands":[{"keyword":"npm","title":"npm","target":"https://npmjs.com/?q={query}"},{"keyword":"","title":"x","target":"y"}],
                "islandModules":[{"id":"g","title":"Git","program":"git","intervalSecs":1}]}"#,
        )
        .unwrap();
        assert_eq!(m.commands.len(), 1);
        assert_eq!(m.island_modules[0].interval_secs, 5);
        assert!(Manifest::parse(r#"{"name":" "}"#).is_err());
        assert!(Manifest::parse("nope").is_err());
    }

    #[test]
    fn command_matching_and_expansion() {
        let cmds = vec![CustomCommand {
            keyword: "gh".into(),
            title: "GitHub".into(),
            target: "https://github.com/search?q={query}".into(),
            args: String::new(),
        }];
        let (c, rest) = match_command("GH  rust tauri", &cmds).unwrap();
        assert_eq!(rest, "rust tauri");
        assert_eq!(
            expand_target(&c.target, rest),
            "https://github.com/search?q=rust+tauri"
        );
        assert!(match_command("ghost", &cmds).is_none());
        assert_eq!(expand_target("C:\\x\\{query}.txt", "a b"), "C:\\x\\a b.txt");
        assert_eq!(url_encode("c++ & ü"), "c%2B%2B+%26+%C3%BC");
    }
}

#[cfg(test)]
mod approval_tests {
    use super::*;

    const M: &str = r#"{"name":"T","commands":[{"keyword":"w","title":"Wiki","target":"https://w.org/?q={query}"}],"islandModules":[{"id":"a","title":"A","program":"hostname"}]}"#;

    #[test]
    fn web_commands_are_not_programs_but_modules_are() {
        let m = Manifest::parse(M).unwrap();
        let p = m.programs();
        assert_eq!(p.len(), 1);
        assert!(p[0].starts_with("hostname"));
    }

    #[test]
    fn fingerprint_changes_with_content_and_name() {
        let m = Manifest::parse(M).unwrap();
        let a = m.fingerprint("x.json");
        assert_eq!(a, m.fingerprint("x.json"));
        assert_ne!(a, m.fingerprint("y.json"));
        let mut m2 = m.clone();
        m2.island_modules[0].program = "evil.exe".into();
        assert_ne!(a, m2.fingerprint("x.json"));
    }
}
