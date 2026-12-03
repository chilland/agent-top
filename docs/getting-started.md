---
description: "Install agent-top with Homebrew or cargo, start it in a terminal, and learn the keys: move, sort, the tool trace, the advice panel."
---

# Getting started

## Install

| Route | Command | Notes |
|---|---|---|
| Homebrew | `brew install kannandreams/tap/agent-top` | macOS and Linux, prebuilt; installs shell completions |
| Cargo, prebuilt | `cargo binstall agent-top` | downloads the release binary, no compiler needed |
| Cargo, from source | `cargo install --locked agent-top` | builds from crates.io; needs Rust 1.89 or newer |
| By hand | [the releases page](https://github.com/kannandreams/agent-top/releases) | tarballs and `sha256` for macOS and Linux, x86_64 and arm64 |

Every route ends at the same single binary: no Python, no Node, no daemon. Without Homebrew, `agent-top --completions zsh` (or `bash`, `fish`) prints a completion script to source from your shell's startup file.

## First run

```sh
agent-top
```

That is the whole setup. Start it in any terminal while your agents run. It finds Claude Code, Codex, Gemini CLI and OpenCode sessions on its own, from the process table and the transcripts each harness writes.

If the table is empty, no supported agent is running or has written a transcript in the last 30 minutes. `agent-top --json` prints everything it found, which is the quickest way to see why a session is missing.

## Keys

| Key | What it does |
|---|---|
| `j` `k` or arrows | move the selection; the detail pane follows |
| `Tab` or `v` | switch the detail pane between the process tree and the tool trace |
| `t` or `Enter` | show or hide the detail pane |
| `s` `r` | cycle the sort column, reverse it |
| `x` | hide stopped sessions (shown only when there are some) |
| `p` or `Space` | pause refresh |
| `l` | slowest tools, across every agent |
| `f` | failed tool calls |
| `a` | advice: oversized results, idle and growing MCP servers |
| `m` | MCP servers under every agent, and the orphans |
| `c` | the selected agent's context timeline: prompt size per response and every compaction; `s` splits it by source, `Tab` steps to each subagent's, `Esc` closes it |
| `Enter` on a popup | fill the terminal with that panel; `Esc` goes back |
| `o` on a popup | open that panel in a new tmux, zellij, WezTerm or kitty pane |
| `?` | help, the version and how to upgrade |
| `q` | quit |

## Other ways to run it

```sh
agent-top --once                  # print the table once and exit
agent-top --json                  # one snapshot as JSON, for scripts and bug reports
agent-top --replay snap.json      # render a saved snapshot, keys and all
agent-top mcp                     # start on the MCP servers panel; also slow, fails, advice
agent-top report --since 7d       # what every harness cost this week
agent-top trace --session 9f2c -o trace.json   # one session as a Perfetto trace
agent-top --interval-ms 500       # faster refresh
agent-top --stopped-window-min 120   # keep stopped sessions visible for two hours
agent-top --theme everforest      # or dark, light, auto, or a theme from your config file
agent-top --prices                # the price table in use, with your overrides marked
agent-top --whats-new             # this build's changelog, no network call
```

## Colours

agent-top uses Catppuccin Mocha on a dark terminal and Catppuccin Latte on a light one. At startup it asks the terminal for its background colour; if the terminal does not answer it reads `COLORFGBG`, and failing that it uses Mocha. The theme is chosen once at startup, so restart agent-top after changing your terminal's colours.

To pick a theme, name it in any of three places. The first one set wins:

1. `--theme <name>` on the command line.
2. `AGENT_TOP_THEME=<name>` in your shell profile.
3. `theme = "<name>"` in `~/.config/agent-top/config.toml`.

| Name | Colours |
| --- | --- |
| `auto` | Mocha or Latte, by the terminal's background. The default. |
| `dark`, `mocha` | Catppuccin Mocha. |
| `light`, `latte` | Catppuccin Latte. |
| `everforest` | Everforest dark or light, by the terminal's background. |
| `everforest-dark`, `everforest-light` | Everforest, medium contrast. |

A name that is one palette never asks the terminal anything.

### Your own theme

Add a `[themes.<name>]` table to the config file and name it in `theme`. Every key is optional. What you leave out comes from `base`, a built-in theme, which is `auto` if you leave that out too.

```toml
# ~/.config/agent-top/config.toml
theme = "forest-hard"

[themes.forest-hard]
base = "everforest-dark"
background = "#272e33"
selection  = "#374145"
accent     = "#a7c080"
```

Colours are written `"#rrggbb"`. The keys:

| Key | Used for |
| --- | --- |
| `background`, `text` | The screen and ordinary text. |
| `dim` | Secondary text and key hints. |
| `border` | Panel borders. |
| `selection` | The background of the selected row. |
| `track` | The unfilled part of a meter. |
| `accent` | Panel titles, column headings and key badges. |
| `green`, `yellow`, `red`, `blue`, `purple`, `orange` | Status text and badges. |
| `advice` | The advice panel. |
| `ramp_ok`, `ramp_subagent`, `ramp_open`, `ramp_error`, `ramp_inference`, `ramp_load` | The three colours a meter runs through, as a list of three. |

You rarely need the `ramp_*` keys. A meter follows the colours it is made of, so setting `green` also moves the start of the meters that begin green. Set a ramp only to give a meter colours of its own.

A table named like a built-in theme replaces it. A config file that does not parse is ignored and agent-top says why on standard error, with the line number; the same goes for a name in the variable or the file that matches no theme. A name on `--theme` that matches no theme is an error. `AGENT_TOP_CONFIG` points at a config file somewhere else.

## Upgrading

agent-top checks crates.io once a day for a newer version. Set `AGENT_TOP_NO_UPDATE_CHECK=1` to turn the check off. When one is out, the footer badge turns amber and, once per run, a popup asks:

- `u` upgrades now, with the installer that put agent-top here: `brew update && brew upgrade agent-top`, `cargo binstall -y agent-top` or `cargo install --locked agent-top`, judged from where the binary is. The exact command is shown before you press anything. When it finishes, agent-top starts again on the new version with the same arguments.
- `n` or `Esc` is "not now": that version is not asked about again, the badge stays amber, and the next release asks afresh.

A binary installed by hand is not guessed at: the popup lists the routes and leaves the command to you. This upgrade is the one command agent-top ever runs that changes the machine. It changes only agent-top, and only on that keypress.
