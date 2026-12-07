use crate::home::Home;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    /// A command-line engine; output streams back.
    Engine,
    /// A local server with its own page on this port.
    Web(u16),
    /// Written in Rust inside Oz.
    Native,
    /// An outside destination opened in the browser.
    Link(&'static str),
}

#[derive(Clone, Debug)]
pub struct Comp {
    pub name: &'static str,
    pub group: &'static str,
    pub kind: Kind,
    /// Relative to the Oz folder when it contains '/', otherwise found on PATH.
    pub program: &'static str,
    /// Fixed leading args; a leading '@' means "path inside the Oz folder".
    pub pre: &'static [&'static str],
    pub cwd: Option<&'static str>,
    pub defaults: &'static [&'static str],
    pub keys: &'static [&'static str],
    /// One-time setup command run before each launch: (args, key appended).
    pub init: Option<(&'static [&'static str], &'static str)>,
    /// Needs the real terminal (a console of its own).
    pub interactive: bool,
    /// File that proves the component is built, when `program` is not enough.
    pub built: Option<&'static str>,
    pub hint: &'static str,
    /// Touches a target directly: only runs against targets in oz.scope.
    pub active: bool,
    /// Needs admin rights (raw packets): runs in a terminal under sudo.
    pub admin: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Status { Ready, NeedsKey(Vec<&'static str>), NotBuilt }

impl Comp {
    fn new(name: &'static str, group: &'static str, kind: Kind, program: &'static str, pre: &'static [&'static str]) -> Self {
        Self { name, group, kind, program, pre, cwd: None, defaults: &[], keys: &[], init: None, interactive: false, built: None, hint: "", active: false, admin: false }
    }
    fn link(name: &'static str, url: &'static str) -> Self { Self::new(name, "Outside", Kind::Link(url), "", &[]) }
    fn cwd(mut self, d: &'static str) -> Self { self.cwd = Some(d); self }
    fn defaults(mut self, a: &'static [&'static str]) -> Self { self.defaults = a; self }
    fn keys(mut self, k: &'static [&'static str]) -> Self { self.keys = k; self }
    fn init(mut self, a: &'static [&'static str], k: &'static str) -> Self { self.init = Some((a, k)); self }
    fn interactive(mut self) -> Self { self.interactive = true; self }
    fn built(mut self, p: &'static str) -> Self { self.built = Some(p); self }
    fn hint(mut self, h: &'static str) -> Self { self.hint = h; self }
    fn active(mut self) -> Self { self.active = true; self }
    fn admin(mut self) -> Self { self.admin = true; self.interactive = true; self }

    pub fn program_path(&self, h: &Home) -> PathBuf {
        if self.program.contains('/') { h.p(self.program) } else { PathBuf::from(self.program) }
    }

    pub fn status(&self, h: &Home) -> Status {
        let built = match self.built {
            Some(p) => h.p(p).exists(),
            None if self.program.is_empty() => true,
            None if !self.program.contains('/') => on_path(self.program),
            None => h.p(self.program).exists(),
        };
        if !built { return Status::NotBuilt; }
        let missing: Vec<_> = self.keys.iter().copied().filter(|k| h.key(k).is_none()).collect();
        if missing.is_empty() { Status::Ready } else { Status::NeedsKey(missing) }
    }

    pub fn kind_label(&self) -> String {
        match self.kind {
            Kind::Engine if self.interactive => "console".into(),
            Kind::Engine => "engine".into(),
            Kind::Web(p) => format!("web · :{p}"),
            Kind::Native => "native rust".into(),
            Kind::Link(_) => "outside".into(),
        }
    }
}

/// Is a program on PATH?
pub fn on_path(prog: &str) -> bool {
    std::env::var_os("PATH").map(|p| std::env::split_paths(&p).any(|d| d.join(prog).is_file())).unwrap_or(false)
}

pub fn find(name: &str) -> Option<Comp> { all().into_iter().find(|c| c.name == name) }

/// Every Oz component, in display order.
pub fn all() -> Vec<Comp> {
    use Kind::*;
    const TOOLS: &str = "@oz_tools.py";
    #[cfg(target_os = "macos")] const OPEN: &str = "open";
    #[cfg(target_os = "macos")] const MALTEGO: [&str; 2] = ["-a", "Maltego"];
    #[cfg(target_os = "macos")] const EARTH: [&str; 2] = ["-a", "Google Earth Pro"];
    #[cfg(target_os = "macos")] const MALTEGO_BUILT: &str = "/Applications/Maltego.app";
    #[cfg(target_os = "macos")] const EARTH_BUILT: &str = "/Applications/Google Earth Pro.app";
    #[cfg(not(target_os = "macos"))] const OPEN: &str = "sh";
    #[cfg(not(target_os = "macos"))] const MALTEGO: [&str; 2] = ["-c", "exec maltego"];
    #[cfg(not(target_os = "macos"))] const EARTH: [&str; 2] = ["-c", "exec google-earth-pro"];
    #[cfg(not(target_os = "macos"))] const MALTEGO_BUILT: &str = "/usr/bin/maltego";
    #[cfg(not(target_os = "macos"))] const EARTH_BUILT: &str = "/opt/google/earth/pro/googleearth";
    vec![
        Comp::new("harvester", "Recon", Engine, "envs/harvester/bin/theHarvester", &[]).hint("-d example.com -b all"),
        Comp::new("spiderfoot", "Recon", Web(5001), "envs/spiderfoot/bin/python", &["sf.py"])
            .cwd("vendor/spiderfoot").defaults(&["-l", "127.0.0.1:5001"]).hint("(no args = web app)"),
        Comp::new("recon", "Recon", Engine, "envs/recon/bin/python", &["recon-ng"])
            .cwd("vendor/recon-ng").interactive().hint("(opens its console)"),
        Comp::new("metagoofil", "Recon", Engine, "envs/metagoofil/bin/python", &["metagoofil.py"])
            .cwd("vendor/metagoofil").hint("-d example.com -t pdf,docx -o out"),
        Comp::new("framework", "Recon", Web(8000), "npm", &["start"])
            .cwd("vendor/OSINT-Framework").built("vendor/OSINT-Framework/node_modules").hint("(no args = web app)"),

        Comp::new("nmap", "Network", Engine, "vendor/nmap/nmap", &["--datadir", "@vendor/nmap"]).active().hint("-sV -Pn 127.0.0.1"),
        Comp::new("masscan", "Network", Engine, "vendor/masscan/bin/masscan", &[]).active().admin().hint("-p80,443 10.0.0.0/24 --rate 1000"),
        Comp::new("cve", "Network", Native, "", &[]).hint("CVE-2024-3094   or   nginx 1.24"),
        Comp::new("shodan", "Network", Engine, "envs/core/bin/shodan", &[])
            .keys(&["SHODAN_API_KEY"]).init(&["init"], "SHODAN_API_KEY").hint("host 8.8.8.8"),
        Comp::new("censys", "Network", Engine, "envs/core/bin/censys", &[])
            .keys(&["CENSYS_API_ID", "CENSYS_API_SECRET"]).hint("search \"services.service_name: HTTP\""),
        Comp::new("zoomeye", "Network", Engine, "envs/zoomeye/bin/zoomeye", &[])
            .keys(&["ZOOMEYE_API_KEY"]).init(&["init", "-apikey"], "ZOOMEYE_API_KEY").hint("search \"app:nginx\""),

        Comp::new("exif", "Files", Engine, "perl", &["@vendor/exiftool/exiftool"])
            .built("vendor/exiftool/exiftool").hint("photo.jpg"),
        Comp::new("foca", "Files", Native, "", &[]).built("vendor/exiftool/exiftool").hint("example.com --limit 30   or   --dir ./documents"),

        Comp::new("planet", "Earth", Engine, "envs/core/bin/planet", &[]).keys(&["PL_API_KEY"]).hint("data search PSScene"),
        Comp::new("sentinel", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "sentinel"])
            .keys(&["SH_CLIENT_ID", "SH_CLIENT_SECRET"]).hint("-95.36 29.76 30"),
        Comp::new("sentinel-image", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "sentinel_image"])
            .keys(&["SH_CLIENT_ID", "SH_CLIENT_SECRET"]).hint("-95.36 29.76 30   (saves a true-color image)"),
        Comp::new("flights", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "flights"]).hint("UAL"),
        Comp::new("ships", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "ships"]).keys(&["AISSTREAM_API_KEY"]).hint("29.0 -95.5 30.0 -94.5 60   (box + seconds)"),
        Comp::new("worldview", "Earth", Web(3000), "bash",
            &["-c", "export PATH=\"$OZ_HOME/runtime/node24/bin:$PATH\"; [ -d node_modules ] || npm install --no-audit --no-fund; [ -d build ] || [ -d web/build ] || npm run build; exec npm start"])
            .cwd("vendor/worldview").built("vendor/worldview/node_modules").hint("(no args = NASA Worldview on :3000)"),
        Comp::new("w3w", "Earth", Native, "", &[]).keys(&["W3W_API_KEY"]).hint("29.7604,-95.3698  or  ///index.home.raft"),

        Comp::new("hibp", "Leaks", Native, "", &[]).keys(&["HIBP_API_KEY"]).hint("name@example.com"),
        Comp::new("intelx", "Leaks", Engine, "envs/core/bin/python", &[TOOLS, "intelx"]).keys(&["INTELX_API_KEY"]).hint("example.com"),
        Comp::new("onion", "Leaks", Engine, "envs/onion/bin/onionsearch", &[]).hint("\"search words\" --limit 3"),
        Comp::new("ahmia", "Leaks", Native, "", &[]).hint("search words"),
        Comp::new("dork", "Leaks", Native, "", &[]).hint("example.com   or   'site:x.com filetype:pdf'"),

        Comp::new("socmint", "Social", Engine, "envs/reach/bin/agent-reach", &[]).hint("read https://x.com/user/status/123"),
        Comp::new("telegram", "Social", Engine, "envs/telepathy/bin/python", &["-c", "from src.telepathy.telepathy import cli; cli()"])
            .cwd("vendor/Telepathy-Community").interactive().hint("-t channelname"),
        Comp::new("archive", "Social", Engine, "envs/archiver/bin/auto-archiver", &[]).hint("--help"),
        Comp::new("octosuite", "Social", Engine, "envs/octosuite/bin/octosuite", &[]).interactive().hint("(opens its console)"),
        Comp::new("edgar", "Social", Engine, "envs/edgar/bin/edgar-tool", &[]).hint("text-search \"company name\""),

        Comp::new("tor", "OPSEC", Engine, "tor", &["--SocksPort", "9050"]).hint("(no args = start Tor; Settings › Route through Tor)"),

        Comp::new("ghidra", "Reverse", Engine, "vendor/ghidra/ghidraRun", &[]).hint("(opens Ghidra)"),
        Comp::new("ghidra-headless", "Reverse", Engine, "vendor/ghidra/support/analyzeHeadless", &[])
            .hint("~/oz-re Proj -import ./app.bin -overwrite"),
        Comp::new("grassmarlin", "Reverse", Engine, "runtime/jdk8fx/bin/java", &["-jar", "GrassMarlin.jar"])
            .cwd("vendor/GRASSMARLIN/GM3/build/app").built("vendor/GRASSMARLIN/GM3/build/app/GrassMarlin.jar")
            .hint("(opens the map — File › Import a .pcap)"),

        Comp::new("craft", "Suite", Engine, "vendor/craft-launcher/target/release/artcraft-launcher", &[])
            .hint("(opens the Craft launcher)"),

        Comp::new("maltego", "Desktop", Engine, OPEN, &MALTEGO).built(MALTEGO_BUILT).hint("(opens Maltego)"),
        Comp::new("earth", "Desktop", Engine, OPEN, &EARTH).built(EARTH_BUILT).hint("(opens Google Earth Pro)"),
        Comp::link("osm-search", "https://osm-search.bellingcat.com/"),
        Comp::link("maltego-web", "https://www.maltego.com/downloads/"),
        Comp::link("fr24", "https://www.flightradar24.com"),
        Comp::link("marinetraffic", "https://www.marinetraffic.com"),
        Comp::link("worldview-web", "https://worldview.earthdata.nasa.gov"),
        Comp::link("sentinel-web", "https://apps.sentinel-hub.com/eo-browser/"),
        Comp::link("bellingcat", "https://bellingcat.gitbook.io/toolkit"),
    ]
}
