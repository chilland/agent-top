//! Colours: four built-in palettes and any the user writes in `config.toml`,
//! chosen once before the TUI starts.
//!
//! Catppuccin Mocha and Latte: https://catppuccin.com/palette/ (checked
//! 2026-09-17). Everforest dark and light, medium contrast:
//! https://github.com/sainnhe/everforest/blob/master/palette.md (checked
//! 2026-12-02).
//!
//! `--theme` wins, then `AGENT_TOP_THEME`, then `theme` in the config file,
//! then `auto`. A name that pairs a dark and a light palette (`auto`,
//! `everforest`) asks the terminal which it is: OSC 10/11, then COLORFGBG,
//! then dark. A name that is one palette never asks. Nothing here runs in
//! non-interactive modes.

use ratatui::style::{Color, Style};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::io::{self, IsTerminal};
pub use terminal_colorsaurus::ThemeMode;

type Rgb = (u8, u8, u8);
type Stops = [Rgb; 3];

/// What `--theme`, `AGENT_TOP_THEME` and `theme = ` accept besides the names
/// of the user's own `[themes.<name>]` tables.
pub const BUILTIN_NAMES: &str = "auto, dark, light, mocha, latte, everforest, everforest-dark, everforest-light";

pub struct Theme {
    pub background: Color,
    pub text: Color,
    pub dim: Color,
    pub border: Color,
    pub selection: Color,
    pub accent: Color,
    pub green: Color,
    pub yellow: Color,
    pub red: Color,
    pub mauve: Color,
    pub blue: Color,
    pub peach: Color,
    pub advice: Color,
    pub track: Color,
    pub ramp_ok: Ramp,
    pub ramp_subagent: Ramp,
    pub ramp_open: Ramp,
    pub ramp_error: Ramp,
    pub ramp_inference: Ramp,
    pub ramp_load: Ramp,
    truecolor: bool,
}

/// A theme before it is fitted to the terminal's colour depth. The named
/// colours are for text; the ramps are the three stops of each meter.
#[derive(Debug, Clone, PartialEq)]
pub struct Palette {
    background: Rgb,
    text: Rgb,
    dim: Rgb,
    border: Rgb,
    selection: Rgb,
    track: Rgb,
    accent: Rgb,
    green: Rgb,
    yellow: Rgb,
    red: Rgb,
    mauve: Rgb,
    blue: Rgb,
    peach: Rgb,
    advice: Rgb,
    ramp_ok: Stops,
    ramp_subagent: Stops,
    ramp_open: Stops,
    ramp_error: Stops,
    ramp_inference: Stops,
    ramp_load: Stops,
}

impl Palette {
    fn catppuccin(mode: ThemeMode) -> Self {
        // Base, text, subtext, overlay1 borders, surface0 selection and
        // surface1 meter tracks. Latte uses subtext1 so secondary text stays
        // legible on selected rows even after 256-colour quantization.
        let pick = |mocha, latte| rgb(if mode == ThemeMode::Dark { mocha } else { latte });
        let dim = pick(0xa6adc8, 0x5c5f77);
        let border = pick(0x7f849c, 0x8c8fa1);
        let green = pick(0xa6e3a1, 0x40a02b);
        let yellow = pick(0xf9e2af, 0xdf8e1d);
        let red = pick(0xf38ba8, 0xd20f39);
        let maroon = pick(0xeba0ac, 0xe64553);
        let peach = pick(0xfab387, 0xfe640b);
        let blue = pick(0x89b4fa, 0x1e66f5);
        let teal = pick(0x94e2d5, 0x179299);
        let mauve = pick(0xcba6f7, 0x8839ef);
        let lavender = pick(0xb4befe, 0x7287fd);
        let rosewater = pick(0xf5e0dc, 0xdc8a78);
        let flamingo = pick(0xf2cdcd, 0xdd7878);
        Self {
            background: pick(0x1e1e2e, 0xeff1f5),
            text: pick(0xcdd6f4, 0x4c4f69),
            dim,
            border,
            selection: pick(0x313244, 0xccd0da),
            track: pick(0x45475a, 0xbcc0cc),
            accent: blue,
            // Shade Latte's brighter accents for small status text on both
            // base and selected rows. Meter stops keep the original colours.
            green: pick(0xa6e3a1, 0x2f7620),
            yellow: pick(0xf9e2af, 0xa16615),
            red,
            mauve: pick(0xcba6f7, 0x7c2fdc),
            blue,
            peach: pick(0xfab387, 0xc14c08),
            advice: mauve,
            ramp_ok: [green, yellow, peach],
            ramp_subagent: [blue, teal, mauve],
            ramp_open: [peach, yellow, rosewater],
            ramp_error: [red, maroon, flamingo],
            ramp_inference: [border, dim, lavender],
            ramp_load: [green, yellow, red],
        }
    }

    fn everforest(mode: ThemeMode) -> Self {
        // bg0, fg, grey2 secondary text, grey0 borders, bg2 selection and bg4
        // (bg5 on light) meter tracks. Aqua is the accent, purple is advice.
        let pick = |dark, light| rgb(if mode == ThemeMode::Dark { dark } else { light });
        let fg = pick(0xd3c6aa, 0x5c6a72);
        let border = pick(0x7a8478, 0x939f91);
        let green = pick(0xa7c080, 0x8da101);
        let yellow = pick(0xdbbc7f, 0xdfa000);
        let red = pick(0xe67e80, 0xf85552);
        let orange = pick(0xe69875, 0xf57d26);
        let blue = pick(0x7fbbb3, 0x3a94c5);
        let aqua = pick(0x83c092, 0x35a77c);
        let purple = pick(0xd699b6, 0xdf69ba);
        let grey2 = pick(0x9da9a0, 0x829181);
        Self {
            background: pick(0x2d353b, 0xfdf6e3),
            // The light palette's own colours are too pale for small text on
            // its cream background, so the light column is each colour
            // darkened until it clears the contrast floor the tests hold
            // every theme to. Meter stops keep the original colours.
            text: pick(0xd3c6aa, 0x566369),
            dim: pick(0x9da9a0, 0x63717a),
            border,
            selection: pick(0x3d484d, 0xefebd4),
            track: pick(0x4f585e, 0xbdc3af),
            accent: pick(0x83c092, 0x2a8361),
            green: pick(0xa7c080, 0x667501),
            yellow: pick(0xdbbc7f, 0x946a00),
            red: pick(0xe67e80, 0xc14240),
            mauve: pick(0xd699b6, 0x9a4880),
            blue: pick(0x7fbbb3, 0x2f78a0),
            peach: pick(0xe69875, 0xb85e1c),
            advice: pick(0xd699b6, 0x9a4880),
            ramp_ok: [green, yellow, orange],
            ramp_subagent: [blue, aqua, purple],
            ramp_open: [orange, yellow, pick(0xd3c6aa, 0xdf69ba)],
            ramp_error: [red, mix(red, orange), orange],
            ramp_inference: [border, grey2, fg],
            ramp_load: [green, yellow, red],
        }
    }

    /// A built-in palette by name. `mode` is asked only for the names that
    /// pair a dark and a light palette.
    fn builtin(name: &str, mode: &mut dyn FnMut() -> ThemeMode) -> Option<Self> {
        Some(match name.trim().to_ascii_lowercase().as_str() {
            "auto" => Self::catppuccin(mode()),
            "dark" | "mocha" => Self::catppuccin(ThemeMode::Dark),
            "light" | "latte" => Self::catppuccin(ThemeMode::Light),
            "everforest" => Self::everforest(mode()),
            "everforest-dark" => Self::everforest(ThemeMode::Dark),
            "everforest-light" => Self::everforest(ThemeMode::Light),
            _ => return None,
        })
    }

    /// A name from the flag, the variable or the config file: one of the
    /// user's `[themes.<name>]` tables first, then a built-in.
    fn named(name: &str, custom: &BTreeMap<String, ThemeTable>, mode: &mut dyn FnMut() -> ThemeMode) -> Result<Self, String> {
        let name = name.trim();
        let Some(table) = custom.get(name) else {
            return Self::builtin(name, mode).ok_or_else(|| format!("no theme named \"{name}\"; {}", known(custom)));
        };
        let base = table.base.as_deref().unwrap_or("auto");
        let base = Self::builtin(base, mode)
            .ok_or_else(|| format!("theme \"{name}\": base \"{base}\" is not a built-in theme ({BUILTIN_NAMES})"))?;
        Ok(table.over(base))
    }
}

fn known(custom: &BTreeMap<String, ThemeTable>) -> String {
    let own: Vec<&str> = custom.keys().map(String::as_str).collect();
    if own.is_empty() { format!("built in: {BUILTIN_NAMES}") } else { format!("yours: {}; built in: {BUILTIN_NAMES}", own.join(", ")) }
}

/// One `[themes.<name>]` table. Every key is optional: what is left out comes
/// from `base`, a built-in theme (`auto` when that is left out too).
#[derive(Deserialize, Debug, Clone, Default, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ThemeTable {
    base: Option<String>,
    background: Option<Hex>,
    text: Option<Hex>,
    dim: Option<Hex>,
    border: Option<Hex>,
    selection: Option<Hex>,
    track: Option<Hex>,
    accent: Option<Hex>,
    green: Option<Hex>,
    yellow: Option<Hex>,
    red: Option<Hex>,
    #[serde(alias = "purple")]
    mauve: Option<Hex>,
    blue: Option<Hex>,
    #[serde(alias = "orange")]
    peach: Option<Hex>,
    advice: Option<Hex>,
    ramp_ok: Option<[Hex; 3]>,
    ramp_subagent: Option<[Hex; 3]>,
    ramp_open: Option<[Hex; 3]>,
    ramp_error: Option<[Hex; 3]>,
    ramp_inference: Option<[Hex; 3]>,
    ramp_load: Option<[Hex; 3]>,
}

impl ThemeTable {
    /// This table laid over a built-in palette. A meter follows its colours:
    /// a ramp the table does not set is rebuilt from the named colours when
    /// the table changed one of the colours that ramp is made of, and is the
    /// base's own ramp otherwise. So setting `green` moves the meters that
    /// start green without the table having to spell out six ramps.
    fn over(&self, base: Palette) -> Palette {
        let set = |own: Option<Hex>, base: Rgb| own.map_or(base, |h| h.0);
        let p = Palette {
            background: set(self.background, base.background),
            text: set(self.text, base.text),
            dim: set(self.dim, base.dim),
            border: set(self.border, base.border),
            selection: set(self.selection, base.selection),
            track: set(self.track, base.track),
            accent: set(self.accent, base.accent),
            green: set(self.green, base.green),
            yellow: set(self.yellow, base.yellow),
            red: set(self.red, base.red),
            mauve: set(self.mauve, base.mauve),
            blue: set(self.blue, base.blue),
            peach: set(self.peach, base.peach),
            advice: set(self.advice, base.advice),
            ..base
        };
        let ramp = |own: Option<[Hex; 3]>, touched: &[Option<Hex>], derived: Stops, base: Stops| match own {
            Some(stops) => stops.map(|h| h.0),
            None if touched.iter().any(Option::is_some) => derived,
            None => base,
        };
        Palette {
            ramp_ok: ramp(self.ramp_ok, &[self.green, self.yellow, self.peach], [p.green, p.yellow, p.peach], p.ramp_ok),
            ramp_subagent: ramp(self.ramp_subagent, &[self.blue, self.mauve], [p.blue, mix(p.blue, p.mauve), p.mauve], p.ramp_subagent),
            ramp_open: ramp(self.ramp_open, &[self.peach, self.yellow], [p.peach, mix(p.peach, p.yellow), p.yellow], p.ramp_open),
            ramp_error: ramp(self.ramp_error, &[self.red, self.peach], [p.red, p.red, mix(p.red, p.peach)], p.ramp_error),
            ramp_inference: ramp(self.ramp_inference, &[self.border, self.dim, self.text], [p.border, p.dim, p.text], p.ramp_inference),
            ramp_load: ramp(self.ramp_load, &[self.green, self.yellow, self.red], [p.green, p.yellow, p.red], p.ramp_load),
            ..p
        }
    }
}

/// A colour in the config file: `"#rrggbb"`.
#[derive(Deserialize, Debug, Clone, Copy, PartialEq)]
#[serde(try_from = "String")]
struct Hex(Rgb);

impl TryFrom<String> for Hex {
    type Error = String;

    fn try_from(s: String) -> Result<Self, String> {
        let digits = s.trim().strip_prefix('#').filter(|d| d.len() == 6 && d.bytes().all(|b| b.is_ascii_hexdigit()));
        match digits.and_then(|d| u32::from_str_radix(d, 16).ok()) {
            Some(hex) => Ok(Hex(rgb(hex))),
            None => Err(format!("\"{s}\" is not a colour; write it as \"#rrggbb\"")),
        }
    }
}

/// The palette to draw with, and what to tell the user about the choices that
/// were skipped. A name on the command line that does not exist is an error,
/// since the user is there to read it. One in the variable or the config file
/// is a warning and the next choice down is used, so a typo in a shell
/// profile or a config file cannot stop agent-top from starting.
fn choose(
    flag: Option<&str>,
    env: Option<&str>,
    config: Option<&str>,
    custom: &BTreeMap<String, ThemeTable>,
    mode: &mut dyn FnMut() -> ThemeMode,
) -> Result<(Palette, Vec<String>), String> {
    if let Some(name) = flag {
        return Ok((Palette::named(name, custom, mode).map_err(|e| format!("--theme: {e}"))?, Vec::new()));
    }
    let mut warnings = Vec::new();
    for (source, name) in [("AGENT_TOP_THEME", env), ("config file theme", config)] {
        match name.map(|n| Palette::named(n, custom, mode)) {
            Some(Ok(palette)) => return Ok((palette, warnings)),
            Some(Err(e)) => warnings.push(format!("{source}: ignored, {e}")),
            None => {}
        }
    }
    Ok((Palette::catppuccin(mode()), warnings))
}

impl Theme {
    /// Pick the theme and fit it to the terminal. The terminal is asked for
    /// its background at most once, and only when the chosen name needs it.
    pub fn load(flag: Option<&str>, config: &crate::config::Config) -> Result<(Self, Vec<String>), String> {
        let truecolor = std::env::var("COLORTERM").is_ok_and(|v| v.contains("truecolor") || v.contains("24bit"));
        let mut detected = None;
        let mut mode = || *detected.get_or_insert_with(detect_mode);
        let env = std::env::var("AGENT_TOP_THEME").ok();
        let (palette, warnings) = choose(flag, env.as_deref(), config.theme.as_deref(), &config.themes, &mut mode)?;
        Ok((Self::from_palette(&palette, truecolor), warnings))
    }

    /// Catppuccin Mocha or Latte, the default theme.
    #[cfg(test)]
    pub fn new(mode: ThemeMode, truecolor: bool) -> Self {
        Self::from_palette(&Palette::catppuccin(mode), truecolor)
    }

    fn from_palette(p: &Palette, truecolor: bool) -> Self {
        let c = |rgb| terminal_color(rgb, truecolor);
        let ramp = |stops| Ramp { stops, truecolor };
        Self {
            background: c(p.background),
            text: c(p.text),
            dim: c(p.dim),
            border: c(p.border),
            selection: c(p.selection),
            accent: c(p.accent),
            green: c(p.green),
            yellow: c(p.yellow),
            red: c(p.red),
            mauve: c(p.mauve),
            blue: c(p.blue),
            peach: c(p.peach),
            advice: c(p.advice),
            track: c(p.track),
            ramp_ok: ramp(p.ramp_ok),
            ramp_subagent: ramp(p.ramp_subagent),
            ramp_open: ramp(p.ramp_open),
            ramp_error: ramp(p.ramp_error),
            ramp_inference: ramp(p.ramp_inference),
            ramp_load: ramp(p.ramp_load),
            truecolor,
        }
    }

    pub fn style(&self) -> Style {
        Style::default().fg(self.text).bg(self.background)
    }

    pub fn badge_style(&self, background: Color) -> Style {
        // Latte's saturated blue/mauve need light lettering, but yellow/peach
        // need dark lettering. A single inverse text colour cannot serve both.
        let bg = match background {
            Color::Rgb(r, g, b) => (r, g, b),
            Color::Indexed(i) => xterm_rgb(i),
            _ => return self.style(),
        };
        let dark = rgb(0x11111b); // Mocha crust
        // White rather than Latte base keeps small text on Latte blue above
        // 4.5:1 contrast; the slightly tinted base falls just below that.
        let light = rgb(0xffffff);
        let foreground = if contrast(dark, bg) >= contrast(light, bg) { dark } else { light };
        Style::default().fg(terminal_color(foreground, self.truecolor)).bg(background)
    }
}

fn detect_mode() -> ThemeMode {
    let queried = if io::stdin().is_terminal() && io::stdout().is_terminal() {
        // The library bounds the wait to one second and restores raw mode
        // before returning. No other input reader has started yet.
        terminal_colorsaurus::theme_mode(Default::default()).ok()
    } else {
        None
    };
    select_mode(queried, std::env::var("COLORFGBG").ok().as_deref())
}

fn mix(a: Rgb, b: Rgb) -> Rgb {
    let half = |x: u8, y: u8| ((x as u16 + y as u16) / 2) as u8;
    (half(a.0, b.0), half(a.1, b.1), half(a.2, b.2))
}

fn select_mode(queried: Option<ThemeMode>, colorfgbg: Option<&str>) -> ThemeMode {
    queried.or_else(|| colorfgbg.and_then(mode_from_colorfgbg)).unwrap_or(ThemeMode::Dark)
}

fn mode_from_colorfgbg(value: &str) -> Option<ThemeMode> {
    // Both "foreground;background" and rxvt's "foreground;default;background".
    let (_, background) = value.rsplit_once(';')?;
    let index = background.parse::<u8>().ok()?;
    Some(if luminance(xterm_rgb(index)) > 0.179 { ThemeMode::Light } else { ThemeMode::Dark })
}

fn rgb(hex: u32) -> Rgb {
    ((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn luminance((r, g, b): Rgb) -> f64 {
    let linear = |v: u8| {
        let v = v as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b)
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// A three-stop colour ramp, interpolated across a meter's length.
pub struct Ramp {
    stops: Stops,
    truecolor: bool,
}

impl Ramp {
    pub fn rgb_at(&self, t: f64) -> Rgb {
        let t = t.clamp(0.0, 1.0);
        let (a, b, local) = if t < 0.5 { (self.stops[0], self.stops[1], t * 2.0) } else { (self.stops[1], self.stops[2], (t - 0.5) * 2.0) };
        let mix = |x: u8, y: u8| (x as f64 + (y as f64 - x as f64) * local).round() as u8;
        (mix(a.0, b.0), mix(a.1, b.1), mix(a.2, b.2))
    }

    pub fn at(&self, t: f64) -> Color {
        terminal_color(self.rgb_at(t), self.truecolor)
    }
}

fn terminal_color(rgb: Rgb, truecolor: bool) -> Color {
    if truecolor { Color::Rgb(rgb.0, rgb.1, rgb.2) } else { Color::Indexed(xterm256(rgb)) }
}

const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];

fn xterm_rgb(index: u8) -> Rgb {
    match index {
        0..=15 => rgb([
            0x000000, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xc0c0c0, 0x808080, 0xff0000, 0x00ff00, 0xffff00,
            0x0000ff, 0xff00ff, 0x00ffff, 0xffffff,
        ][index as usize]),
        16..=231 => {
            let i = (index - 16) as usize;
            (CUBE[i / 36], CUBE[(i / 6) % 6], CUBE[i % 6])
        }
        _ => {
            let grey = 8 + (index - 232) * 10;
            (grey, grey, grey)
        }
    }
}

/// Closest fixed xterm colour: compare the nearest cube entry with the nearest
/// grey. Never use ANSI indices 0..15, which the terminal theme can redefine.
fn xterm256(color: Rgb) -> u8 {
    let axis = |v: u8| (0..6).min_by_key(|&i| CUBE[i].abs_diff(v)).unwrap() as u8;
    let (r, g, b) = color;
    let cube = 16 + 36 * axis(r) + 6 * axis(g) + axis(b);
    let mean = (r as f64 + g as f64 + b as f64) / 3.0;
    let grey = 232 + ((mean - 8.0) / 10.0).round().clamp(0.0, 23.0) as u8;
    let distance = |index| {
        let (r2, g2, b2) = xterm_rgb(index);
        (r as i32 - r2 as i32).pow(2) + (g as i32 - g2 as i32).pow(2) + (b as i32 - b2 as i32).pow(2)
    };
    if distance(grey) < distance(cube) { grey } else { cube }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_question() -> ThemeMode {
        panic!("a theme that is one palette asked the terminal for its background")
    }

    fn tables(toml: &str) -> BTreeMap<String, ThemeTable> {
        toml::from_str(toml).unwrap()
    }

    #[test]
    fn the_flag_wins_then_the_variable_then_the_config_file() {
        let none = BTreeMap::new();
        let pick = |flag, env, config| choose(flag, env, config, &none, &mut no_question).unwrap();
        let (mocha, latte) = (Palette::catppuccin(ThemeMode::Dark), Palette::catppuccin(ThemeMode::Light));
        let forest = Palette::everforest(ThemeMode::Dark);
        assert_eq!(pick(Some("light"), Some("dark"), Some("everforest-dark")), (latte.clone(), vec![]));
        assert_eq!(pick(None, Some(" Mocha "), Some("everforest-dark")), (mocha.clone(), vec![]));
        assert_eq!(pick(None, Some("latte"), None), (latte, vec![]));
        assert_eq!(pick(None, None, Some("Everforest-Dark")), (forest.clone(), vec![]));
        assert_eq!(pick(Some("everforest-light"), None, None).0, Palette::everforest(ThemeMode::Light));
        // With nothing set, and for the names that pair two palettes, the
        // terminal's answer decides.
        let asked = |flag, config, mode| choose(flag, None, config, &none, &mut || mode).unwrap().0;
        assert_eq!(asked(None, None, ThemeMode::Light), Palette::catppuccin(ThemeMode::Light));
        assert_eq!(asked(Some("auto"), None, ThemeMode::Dark), mocha);
        assert_eq!(asked(None, Some("everforest"), ThemeMode::Light), Palette::everforest(ThemeMode::Light));
        assert_eq!(asked(None, Some("everforest"), ThemeMode::Dark), forest);
    }

    #[test]
    fn a_typo_is_an_error_on_the_flag_and_a_warning_anywhere_else() {
        let own = tables("[mine]\nbase = \"dark\"\n");
        let error = choose(Some("solarized"), None, None, &own, &mut no_question).unwrap_err();
        assert!(error.starts_with("--theme: no theme named \"solarized\"; yours: mine; built in: auto, dark"), "{error}");
        // The variable's typo falls through to the config file, and the
        // config file's to detection.
        let (palette, warnings) = choose(None, Some("solarized"), Some("everforest-dark"), &own, &mut no_question).unwrap();
        assert_eq!(palette, Palette::everforest(ThemeMode::Dark));
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].starts_with("AGENT_TOP_THEME: ignored, no theme named \"solarized\""), "{warnings:?}");
        let (palette, warnings) = choose(None, Some("nope"), Some("nor-this"), &own, &mut || ThemeMode::Light).unwrap();
        assert_eq!(palette, Palette::catppuccin(ThemeMode::Light));
        assert_eq!(warnings.len(), 2);
        assert!(warnings[1].starts_with("config file theme: ignored"), "{warnings:?}");
    }

    #[test]
    fn a_users_table_overrides_its_base_one_key_at_a_time() {
        let own = tables(
            r##"
            [mine]
            base = "everforest-dark"
            background = "#232a2e"
            purple = "#ff00ff"

            [bare]
            accent = "#010203"

            [dark]
            background = "#000000"

            [lost]
            base = "mine"
            "##,
        );
        let named = |name: &str, mode: ThemeMode| Palette::named(name, &own, &mut || mode);
        let forest = Palette::everforest(ThemeMode::Dark);
        let mine = named("mine", ThemeMode::Light).unwrap();
        assert_eq!(mine, Palette { background: rgb(0x232a2e), mauve: rgb(0xff00ff), ramp_subagent: mine.ramp_subagent, ..forest.clone() });
        // No base is `auto`: the terminal decides which Catppuccin it is laid over.
        let bare = named("bare", ThemeMode::Light).unwrap();
        assert_eq!(bare, Palette { accent: rgb(0x010203), ..Palette::catppuccin(ThemeMode::Light) });
        // The user's own table wins over a built-in of the same name.
        assert_eq!(named("dark", ThemeMode::Dark).unwrap().background, rgb(0x000000));
        let lost = named("lost", ThemeMode::Dark).unwrap_err();
        assert!(lost.starts_with("theme \"lost\": base \"mine\" is not a built-in theme"), "{lost}");
    }

    #[test]
    fn a_meter_follows_the_colours_it_is_made_of() {
        let own = tables(
            r##"
            [untouched]
            base = "everforest-dark"
            background = "#000000"

            [recoloured]
            base = "everforest-dark"
            green = "#00ff00"
            orange = "#ff8800"

            [explicit]
            base = "everforest-dark"
            green = "#00ff00"
            ramp_ok = ["#111111", "#222222", "#333333"]
            "##,
        );
        let named = |name: &str| Palette::named(name, &own, &mut no_question).unwrap();
        let forest = Palette::everforest(ThemeMode::Dark);
        let untouched = named("untouched");
        assert_eq!(
            (untouched.ramp_ok, untouched.ramp_error, untouched.ramp_inference),
            (forest.ramp_ok, forest.ramp_error, forest.ramp_inference)
        );
        let p = named("recoloured");
        assert_eq!(p.ramp_ok, [rgb(0x00ff00), forest.yellow, rgb(0xff8800)]);
        assert_eq!(p.ramp_load, [rgb(0x00ff00), forest.yellow, forest.red]);
        assert_eq!(p.ramp_open, [rgb(0xff8800), mix(rgb(0xff8800), forest.yellow), forest.yellow]);
        assert_eq!(p.ramp_error, [forest.red, forest.red, mix(forest.red, rgb(0xff8800))]);
        assert_eq!((p.ramp_subagent, p.ramp_inference), (forest.ramp_subagent, forest.ramp_inference));
        let p = named("explicit");
        assert_eq!(p.ramp_ok, [rgb(0x111111), rgb(0x222222), rgb(0x333333)]);
        assert_eq!(p.ramp_load[0], rgb(0x00ff00));
    }

    #[test]
    fn colours_are_six_hex_digits_after_a_hash() {
        assert_eq!(Hex::try_from("#2D353b".to_string()), Ok(Hex((0x2d, 0x35, 0x3b))));
        assert_eq!(Hex::try_from(" #ffffff ".to_string()), Ok(Hex((255, 255, 255))));
        for bad in ["", "#fff", "2d353b", "#2d353", "#2d353bff", "#gggggg", "#+12345", "red"] {
            assert!(Hex::try_from(bad.to_string()).is_err(), "{bad}");
        }
    }

    #[test]
    fn everforest_uses_its_own_background_text_and_meter_colours() {
        let dark = Theme::from_palette(&Palette::everforest(ThemeMode::Dark), true);
        let light = Theme::from_palette(&Palette::everforest(ThemeMode::Light), true);
        assert_eq!(dark.background, Color::Rgb(0x2d, 0x35, 0x3b));
        assert_eq!(dark.text, Color::Rgb(0xd3, 0xc6, 0xaa));
        assert_eq!(dark.accent, Color::Rgb(0x83, 0xc0, 0x92));
        assert_eq!(dark.ramp_ok.rgb_at(0.0), rgb(0xa7c080));
        assert_eq!(light.background, Color::Rgb(0xfd, 0xf6, 0xe3));
        assert_eq!(light.ramp_load.rgb_at(1.0), rgb(0xf85552));
    }

    /// Every built-in palette, for the checks each one has to pass.
    fn builtins() -> Vec<(&'static str, Palette)> {
        vec![
            ("mocha", Palette::catppuccin(ThemeMode::Dark)),
            ("latte", Palette::catppuccin(ThemeMode::Light)),
            ("everforest-dark", Palette::everforest(ThemeMode::Dark)),
            ("everforest-light", Palette::everforest(ThemeMode::Light)),
        ]
    }

    #[test]
    fn every_listed_name_is_a_built_in() {
        for name in BUILTIN_NAMES.split(", ") {
            assert!(Palette::builtin(name, &mut || ThemeMode::Dark).is_some(), "{name}");
        }
        assert!(Palette::builtin("solarized", &mut no_question).is_none());
    }

    #[test]
    fn terminal_response_wins_over_environment_and_unknown_defaults_dark() {
        assert_eq!(select_mode(Some(ThemeMode::Light), Some("15;0")), ThemeMode::Light);
        assert_eq!(select_mode(Some(ThemeMode::Dark), Some("0;15")), ThemeMode::Dark);
        assert_eq!(select_mode(None, Some("0;15")), ThemeMode::Light);
        assert_eq!(select_mode(None, Some("15;0")), ThemeMode::Dark);
        assert_eq!(select_mode(None, None), ThemeMode::Dark);
        assert_eq!(select_mode(None, Some("invalid")), ThemeMode::Dark);
    }

    #[test]
    fn colorfgbg_uses_the_last_field_and_understands_256_colors() {
        for value in ["0;15", "0;7", "0;default;15", "0;231", "0;255"] {
            assert_eq!(mode_from_colorfgbg(value), Some(ThemeMode::Light), "{value}");
        }
        for value in ["15;0", "15;default;0", "15;16", "15;232", "15;235"] {
            assert_eq!(mode_from_colorfgbg(value), Some(ThemeMode::Dark), "{value}");
        }
        for value in ["", "15", "0;", "0;default", "0;256", "0;-1", "0;light"] {
            assert_eq!(mode_from_colorfgbg(value), None, "{value}");
        }
    }

    #[test]
    fn palettes_use_catppuccin_base_text_and_accent() {
        let mocha = Theme::new(ThemeMode::Dark, true);
        let latte = Theme::new(ThemeMode::Light, true);
        assert_eq!(mocha.background, Color::Rgb(30, 30, 46));
        assert_eq!(mocha.text, Color::Rgb(205, 214, 244));
        assert_eq!(mocha.accent, Color::Rgb(137, 180, 250));
        assert_eq!(latte.background, Color::Rgb(239, 241, 245));
        assert_eq!(latte.text, Color::Rgb(76, 79, 105));
        assert_eq!(latte.accent, Color::Rgb(30, 102, 245));
    }

    fn color_rgb(color: Color) -> Rgb {
        match color {
            Color::Rgb(r, g, b) => (r, g, b),
            Color::Indexed(i) => xterm_rgb(i),
            _ => panic!("theme leaked an ANSI/default colour: {color:?}"),
        }
    }

    #[test]
    fn text_selections_and_badges_contrast_in_both_color_depths() {
        for (name, palette) in builtins() {
            for truecolor in [true, false] {
                let theme = Theme::from_palette(&palette, truecolor);
                for bg in [theme.background, theme.selection] {
                    assert!(contrast(color_rgb(theme.text), color_rgb(bg)) >= 4.5, "{name}: text on {bg:?}");
                    assert!(contrast(color_rgb(theme.dim), color_rgb(bg)) >= 3.0, "{name}: {:?} on {bg:?}", theme.dim);
                    for fg in [theme.accent, theme.green, theme.yellow, theme.peach, theme.red, theme.mauve, theme.blue] {
                        assert!(contrast(color_rgb(fg), color_rgb(bg)) >= 3.0, "{name}: {fg:?} on {bg:?}");
                    }
                }
                for bg in [theme.accent, theme.yellow, theme.peach, theme.red, theme.mauve, theme.dim] {
                    let fg = theme.badge_style(bg).fg.unwrap();
                    assert!(contrast(color_rgb(fg), color_rgb(bg)) >= 4.5, "{name}: {fg:?} on {bg:?}");
                }
            }
        }
    }

    #[test]
    fn ramps_interpolate_catppuccin_stops_and_clamp() {
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            let theme = Theme::new(mode, true);
            let ramp = &theme.ramp_ok;
            let stops = match mode {
                ThemeMode::Dark => [0xa6e3a1, 0xf9e2af, 0xfab387],
                ThemeMode::Light => [0x40a02b, 0xdf8e1d, 0xfe640b],
            };
            for (t, stop) in [0.0, 0.5, 1.0].into_iter().zip(stops) {
                assert_eq!(ramp.rgb_at(t), rgb(stop));
            }
            assert_eq!(ramp.rgb_at(-1.0), ramp.rgb_at(0.0));
            assert_eq!(ramp.rgb_at(4.0), ramp.rgb_at(1.0));
            assert_ne!(ramp.at(0.1), ramp.at(0.9));
        }
        for (name, palette) in builtins() {
            let theme = Theme::from_palette(&palette, true);
            for i in 0..=10 {
                let (r, g, b) = theme.ramp_error.rgb_at(i as f64 / 10.0);
                assert!(r > g && r > b, "{name}: error ramp left the red family");
            }
        }
    }

    #[test]
    fn fixed_256_palette_preserves_exact_entries_and_avoids_ansi() {
        for i in 16..=255 {
            assert_eq!(xterm_rgb(xterm256(xterm_rgb(i))), xterm_rgb(i));
        }
        for (_, palette) in builtins() {
            let theme = Theme::from_palette(&palette, false);
            for ramp in [&theme.ramp_ok, &theme.ramp_subagent, &theme.ramp_open, &theme.ramp_error, &theme.ramp_inference, &theme.ramp_load]
            {
                for i in 0..=20 {
                    assert!(matches!(ramp.at(i as f64 / 20.0), Color::Indexed(16..=255)));
                }
            }
        }
    }
}
