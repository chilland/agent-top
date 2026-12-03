//! The user's settings file, `~/.config/agent-top/config.toml`.
//!
//! Read once at startup by the interactive view and never written. It holds
//! what the terminal front end needs and nothing that changes a number:
//! prices and energy figures keep their own files beside it.
//!
//! ```toml
//! theme = "everforest"
//!
//! [themes.mine]
//! base = "everforest-dark"
//! accent = "#a7c080"
//! ```

use crate::theme::ThemeTable;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Keys this build does not know are ignored, so a file written for a newer
/// agent-top still loads. Inside a theme table an unknown key is an error: it
/// is most likely a misspelt colour.
#[derive(Deserialize, Debug, Default, PartialEq)]
pub struct Config {
    /// A built-in theme or one of `themes`.
    pub theme: Option<String>,
    #[serde(default)]
    pub themes: BTreeMap<String, ThemeTable>,
}

/// `$AGENT_TOP_CONFIG` wins, then the XDG config directory, then `~/.config`.
pub fn path() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("AGENT_TOP_CONFIG") {
        return Some(PathBuf::from(p));
    }
    let dir = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(d) => PathBuf::from(d),
        None => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(dir.join("agent-top").join("config.toml"))
}

/// The config file and what was wrong with it. A missing file is the default
/// and says nothing; one that does not parse is ignored whole, with a warning.
pub fn load() -> (Config, Vec<String>) {
    let Some(path) = path() else { return Default::default() };
    match std::fs::read_to_string(&path) {
        Ok(text) => match parse(&text) {
            Ok(config) => (config, Vec::new()),
            Err(e) => (Config::default(), vec![format!("{}: ignored, {e}", path.display())]),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Default::default(),
        Err(e) => (Config::default(), vec![format!("{}: ignored, {e}", path.display())]),
    }
}

/// The parser's message on one line: what is wrong and the line it is on.
fn parse(text: &str) -> Result<Config, String> {
    toml::from_str(text).map_err(|e| {
        let line = e.span().map(|s| text[..s.start.min(text.len())].matches('\n').count() + 1);
        match line {
            Some(n) => format!("line {n}: {}", e.message()),
            None => e.message().to_string(),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_theme_name_and_the_users_own_tables() {
        let config = parse(
            r##"
            theme = "mine"
            refresh = "a key from a newer version"

            [themes.mine]
            base = "everforest-dark"
            accent = "#a7c080"
            purple = "#d699b6"
            ramp_load = ["#a7c080", "#dbbc7f", "#e67e80"]
            "##,
        )
        .unwrap();
        assert_eq!(config.theme.as_deref(), Some("mine"));
        assert_eq!(config.themes.keys().collect::<Vec<_>>(), ["mine"]);
        assert_eq!(parse("").unwrap(), Config::default());
    }

    #[test]
    fn a_bad_colour_or_a_misspelt_key_names_its_line() {
        let bad_colour = parse("[themes.mine]\naccent = \"green\"\n").unwrap_err();
        assert!(bad_colour.starts_with("line 2:") && bad_colour.contains("#rrggbb"), "{bad_colour}");
        let typo = parse("[themes.mine]\nbackgroud = \"#000000\"\n").unwrap_err();
        assert!(typo.starts_with("line 2:") && typo.contains("backgroud"), "{typo}");
        let short_ramp = parse("[themes.mine]\nramp_ok = [\"#000000\"]\n").unwrap_err();
        assert!(short_ramp.starts_with("line 2:"), "{short_ramp}");
    }
}
