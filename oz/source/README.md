# Oz

One Rust app that holds and runs every Oz component.

## Install (Mac or Linux)
```
unzip Oz.zip && cd Oz
./install.sh
export PATH="$PWD/bin:$PATH"
```
`install.sh` fetches every engine from its official source at the exact commit pinned in `engines.lock`, builds the native ones, gives each Python engine its own isolated environment, installs the web parts, then compiles the Rust app and the Craft launcher. Every result lands in `logs/`; `oz doctor` tells you what (if anything) needs fixing. On a Mac it also makes **Oz.app** in the folder.

## Cases, scope, playbooks, reports, API
- **Cases** — every run is filed under a case: `oz --case acme …`, or the case box in Oz Desk. `oz cases` lists them.
- **Scope** — components that touch a target directly only run against targets in `oz.scope`: `oz scope add 10.0.0.0/24`, `oz scope test host`, or Settings in Oz Desk.
- **Playbooks** — one target, several steps, one case: `oz play domain example.com` (also host, breach, file). `oz play` lists them.
- **Reports** — `oz export --case acme --format html -o acme.html` (also md, json, csv), or **Export report** in History.
- **API** — `oz serve` opens a local API on 127.0.0.1:7777 for agents and Billo OS. Set `OZ_API_TOKEN` in Settings first; endpoints are listed in `app/apps/oz/src/serve.rs`.

## Three ways to run Oz with Rust

All three are the same Rust core (`app/crates/oz-core`): one component registry, one process runner, one run log (`data/oz.db`, SQLite), one keys file. A run started in any of them shows up in the history of all of them.

### 1. Oz Desk — the desktop app
`oz-desk`, or double-click **Oz.app** on a Mac.
Native window built with egui, the same Rust toolkit as the Craft App Suite. Components down the left with live status dots (green ready, yellow needs a key, red not built, blue running). Pick one, type arguments, **Run / Stop / Open / Clear**. **History** tab: every run, click one to read its full output. **Keys** tab: fill in and save API keys without touching a file. Components that need a console of their own open in a real terminal window.

### 2. Oz in the terminal — the full-screen app
`oz`
Same layout inside the terminal (ratatui): ↑↓ pick · Tab type args · Enter run · x stop · o open the web page · h history · c clear · q quit. Several components can run at once; each keeps its own output. Works over SSH, so it runs on the Mac mini or any server with no screen.

### 3. Oz as one command — scripts and agents
`oz <component> ARGS`, e.g. `oz nmap -sV host`, `oz harvester -d site.com -b all`, `oz dork site.com`
Output streams straight to the terminal and every run is saved and numbered. `oz check` (status), `oz history`, `oz show ID` (full saved output), `oz keys`. This is the mode for scheduled jobs, Grok/Claude agents and Billo OS scripts: plain text in, plain text out, exit codes that mean something.

## Reverse engineering
- `oz ghidra` opens Ghidra. `oz ghidra-headless <project-dir> <name> -import <file>` runs the same analysis with no window, for scripts and agents. That's the mode REA plugs into.
- `oz grassmarlin` opens GRASSMARLIN 3.2.1: File › Import a .pcap capture and it draws the industrial network map. It reads captures passively and does not scan anything.

## Builder stack (for Claude Code, not inside Oz)
`./stack/builder-stack.sh` sets up the 15 tools from the bestapps.ai post: 5 MCP servers, 5 skills and 5 repos. They make the AI that builds and extends Oz sharper. PocketBase lands in `runtime/pocketbase`.

## What runs where
- **Native Rust inside Oz:** dork, ahmia, hibp, w3w
- **Engines Oz drives:** everything in `vendor/`, compiled or installed by `install.sh`
- **Craft launcher:** the `craft` component opens the Craft App Suite launcher (`vendor/craft-launcher`)
- **Outside:** maltego, earth, fr24, marinetraffic, worldview-web, sentinel-web, bellingcat open in the browser

## Layout
- `app/` — the Rust workspace: `crates/oz-core`, `apps/oz`, `apps/oz-desk`
- `vendor/` — all engine source, unmodified, with each project's own license
- `oz_tools.py` — the remaining Python bridges (sentinel, flights, intelx)
- `oz.sh` — the old shell launcher, kept as a fallback
- `envs/`, `bin/`, `data/`, `logs/` — made by the installer
