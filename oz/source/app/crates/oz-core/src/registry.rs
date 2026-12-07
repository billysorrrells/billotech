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
}

#[derive(Clone, PartialEq, Debug)]
pub enum Status { Ready, NeedsKey(Vec<&'static str>), NotBuilt }

impl Comp {
    fn new(name: &'static str, group: &'static str, kind: Kind, program: &'static str, pre: &'static [&'static str]) -> Self {
        Self { name, group, kind, program, pre, cwd: None, defaults: &[], keys: &[], init: None, interactive: false, built: None, hint: "", active: false }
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

    pub fn program_path(&self, h: &Home) -> PathBuf {
        if self.program.contains('/') { h.p(self.program) } else { PathBuf::from(self.program) }
    }

    pub fn status(&self, h: &Home) -> Status {
        let built = match self.built {
            Some(p) => h.p(p).exists(),
            None => !self.program.contains('/') || h.p(self.program).exists(),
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

pub fn find(name: &str) -> Option<Comp> { all().into_iter().find(|c| c.name == name) }

/// Every Oz component, in display order.
pub fn all() -> Vec<Comp> {
    use Kind::*;
    const TOOLS: &str = "@oz_tools.py";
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
        Comp::new("masscan", "Network", Engine, "vendor/masscan/bin/masscan", &[]).active().hint("-p80,443 10.0.0.0/24 --rate 1000"),
        Comp::new("shodan", "Network", Engine, "envs/core/bin/shodan", &[])
            .keys(&["SHODAN_API_KEY"]).init(&["init"], "SHODAN_API_KEY").hint("host 8.8.8.8"),
        Comp::new("censys", "Network", Engine, "envs/core/bin/censys", &[])
            .keys(&["CENSYS_API_ID", "CENSYS_API_SECRET"]).hint("search \"services.service_name: HTTP\""),
        Comp::new("zoomeye", "Network", Engine, "envs/zoomeye/bin/zoomeye", &[])
            .keys(&["ZOOMEYE_API_KEY"]).init(&["init", "-apikey"], "ZOOMEYE_API_KEY").hint("search \"app:nginx\""),

        Comp::new("exif", "Files", Engine, "perl", &["@vendor/exiftool/exiftool"])
            .built("vendor/exiftool/exiftool").hint("photo.jpg"),

        Comp::new("planet", "Earth", Engine, "envs/core/bin/planet", &[]).keys(&["PL_API_KEY"]).hint("data search PSScene"),
        Comp::new("sentinel", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "sentinel"])
            .keys(&["SH_CLIENT_ID", "SH_CLIENT_SECRET"]).hint("-95.36 29.76 30"),
        Comp::new("flights", "Earth", Engine, "envs/core/bin/python", &[TOOLS, "flights"]).hint("UAL"),
        Comp::new("worldview", "Earth", Web(3000), "bash",
            &["-c", "[ -d node_modules ] || npm ci; [ -d web/build ] || npm run build; npm start"])
            .cwd("vendor/worldview").built("vendor/worldview/package.json").hint("(first run builds it)"),
        Comp::new("w3w", "Earth", Native, "", &[]).keys(&["W3W_API_KEY"]).hint("29.7604,-95.3698  or  ///index.home.raft"),

        Comp::new("hibp", "Leaks", Native, "", &[]).keys(&["HIBP_API_KEY"]).hint("name@example.com"),
        Comp::new("intelx", "Leaks", Engine, "envs/core/bin/python", &[TOOLS, "intelx"]).keys(&["INTELX_API_KEY"]).hint("example.com"),
        Comp::new("onion", "Leaks", Engine, "envs/onion/bin/onionsearch", &[]).hint("\"search words\" --limit 3"),
        Comp::new("ahmia", "Leaks", Native, "", &[]).hint("search words"),
        Comp::new("dork", "Leaks", Native, "", &[]).hint("example.com"),

        Comp::new("ghidra", "Reverse", Engine, "vendor/ghidra/ghidraRun", &[]).hint("(opens Ghidra)"),
        Comp::new("ghidra-headless", "Reverse", Engine, "vendor/ghidra/support/analyzeHeadless", &[])
            .hint("~/oz-re Proj -import ./app.bin -overwrite"),
        Comp::new("grassmarlin", "Reverse", Engine, "runtime/jdk8fx/bin/java", &["-jar", "GrassMarlin.jar"])
            .cwd("vendor/GRASSMARLIN/GM3/build/app").built("vendor/GRASSMARLIN/GM3/build/app/GrassMarlin.jar")
            .hint("(opens the map — File › Import a .pcap)"),

        Comp::new("craft", "Suite", Engine, "vendor/craft-launcher/target/release/artcraft-launcher", &[])
            .hint("(opens the Craft launcher)"),

        Comp::link("maltego", "https://www.maltego.com/downloads/"),
        Comp::link("earth", "https://www.google.com/earth/about/versions/#earth-pro"),
        Comp::link("fr24", "https://www.flightradar24.com"),
        Comp::link("marinetraffic", "https://www.marinetraffic.com"),
        Comp::link("worldview-web", "https://worldview.earthdata.nasa.gov"),
        Comp::link("sentinel-web", "https://apps.sentinel-hub.com/eo-browser/"),
        Comp::link("bellingcat", "https://bellingcat.gitbook.io/toolkit"),
    ]
}
