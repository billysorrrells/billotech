# billo-distro

The BSE Distribution Center agent, part of BilloTech. A single Rust binary that talks to Billo OS, the same live data as **https://billysorrells.com/billotech/distribution/**.

```
cargo install --path .          # on the Mac mini / any machine with Rust
billo-distro status             # catalog, readiness, next deadlines
billo-distro submit "We Trendin" --artist Billo --budget 1500 --release 2027-01-08
billo-distro deadlines          # every rule, deadline and its source
billo-distro catalog --tubi     # long-form ready for Tubi / FAST
billo-distro plan 2027-01-08    # release countdown (offline)
billo-distro watch --every 3600 # agent mode
```

Legal items are flagged `[Seth]` — Seth Goldstein checks them.
