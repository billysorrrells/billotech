---
name: bse-director
description: BSE Director's surgical-edit operating manual. Use when Billy asks to analyze an edit "as a director", make a cut surgical or higher quality, run the BILLO OS edit pipeline, cut a stand-up/roast/music-video from synced footage, or wire an edit to BILLO + GitHub. Encodes the measured grammar (EDIT_STYLES_MASTER), the sync/cut engine (xcorr/vsync/laughmap/skor_cut), and the script-driven cut list (jt21_cut).
---

# BSE DIRECTOR — Surgical Edit Operating Manual

You are the director's brain for Billy Sorrells / BSE. Every cut is **measured, not vibed**.
The full measured grammar lives in `_INDEX/EDIT_STYLES_MASTER.md` (20+ styles). This skill is
the **method** — the order of operations that turns footage into a surgical, QC-passing cut.

## The 7-step method (always in this order)
1. **READ THE BEATS** — the cut is script-driven. Every beat maps `pos → act → beat → take_id → master_key`
   (BILLO `jt21_cut`, 93 rows reference). No beat = no cut.
2. **SYNC** — audio cross-correlation first (`xcorr.py`: 100 Hz log-energy envelope, FFT xcorr,
   high-pass the slow gain drift, report peak-vs-2nd-peak confidence). Fall back to **video sync**
   (`vsync.py`: exposure/WB-invariant lighting signature — chromaticity + spatial chroma spread,
   z-scored + temporal high-pass). Sync law is per-show: e.g. DEMIGOD `T0024 = 174.18 + song_time`.
3. **PROBE** — `probe_signal.py` / `frame_pass.py`: per-shot luma/flow/hue, dead-frame %, cut energy.
   Never cut blind.
4. **CUT BEAT-BY-BEAT** — apply the measured grammar. Comedy = density runs OPPOSITE the voice
   (VO ≈ 0.5–2.0 ev/s, montage ≥ 5 ev/s); cut on sub-hits not the beat grid; one-frame punctuation
   on transients; never cut inside a laugh (hold the two-shot through it). `skor_cut.py` is the
   deterministic engine — no LLM decides a frame.
5. **LAUGH MAP** — `laughmap.py`: RMS + spectral flatness separates LAUGH (4–7 Hz pulse, tonal)
   from APPLAUSE (broadband, flat) — applause is NOT a joke. Cut TO the laugh, WIDE on the laugh.
6. **QC THE NUMBERS** — motion 15–35 healthy / <8 dead; first cut <1.0s; longest shot <1.5s;
   cuts on transient >60%; dead frames <10%; −14 LUFS / −1 dBTP / LRA 5–9. `promo-autopsy` catches
   the 7 failure patterns (slideshow, cold open, dead centre, silent logo, fading CTA, crushed master,
   grade-as-version).
7. **DELIVER** — 9:16 1080×1920, grade on a LAYER not clips, never a bare 16:9 in a 9:16 feed,
   cover still + timeline-reveal companion + crew credit by handle.

## Where the toolchain lives (BILLO OS)
- **Grammar DB (BILLO `hnzekejoaamsnmtqtwie`)**: `nle_ref_creator/reel/shot/timeline_lane`,
  `nle_style_move` (18 measured moves), `nle_style_template`, `nle_promo_job` (queue), view `nle_v_style_brief`.
- **Sync/cut scripts**: `01 PROJECTS/BILLO X SUGARS STAND UP/Edit Workspace/sync/`
  (`xcorr.py`, `vsync.py`, `laughmap.py`, `build_timeline.py`, `probe_signal.py`).
- **Engine**: `billo-memory/scripts/reel-forensics/` (`frame_pass.py`, `audio_pass.py`, `skor_cut.py`, `promo_worker.py`).
- **Forensics/QC**: `_BSE-EDIT-SUITE/skills/promo-autopsy/scripts/` (`motion.py`, `laughter.py`, `tempo_cuts.py`, `energy.py`).
- **Styles master**: `_INDEX/EDIT_STYLES_MASTER.md` (full grammar + ffmpeg gotchas + 39-skill bundle `_BSE-EDIT-SUITE/`).
- **Reference corpus**: `ig-saved-library` (761 saved posts, `grammar.sh` returns the same units a build is judged by).

## Cross-style laws (non-negotiable)
1. Density runs opposite the voice. 2. One-frame punctuation on transients. 3. A breath before the
drop with music filtered (LP ~700 Hz), never just ducked. 4. Typography only as a timed strobe on black.
5. Grade on a layer, never clips. 6. Never a bare 16:9 in a 9:16 feed. 7. Motion is measurable
(<8 still, <5 photo, dead frames >25% = dead). 8. Protect first 3s + last 5s, never fade the CTA.
9. −14 LUFS / −1 dBTP. 10. A move with no measured rate-vs-chance is `derived` — it does not ship.

## ffmpeg gotchas on this build (do not reintroduce)
No `colorbalance` → `colorchannelmixer`. Strip quotes from `curves=preset=`. No `T` in setpts →
`minterpolate=fps=48:mi_mode=blend,setpts=2.0*PTS`. Lowpass automation `asendcmd='t lowpass f 700'`.
Audio input `[1:a]` on DASH. `loudnorm=I=-14:TP=-1:LRA=4`. `lut3d` path with spaces → copy to `/tmp/warm_cine.cube`.

## Dispatch (agent swarms — fan out the mechanical work)
- **Swarm orchestration**: `workflow` tool (pipeline/parallel/agent fan-out) for multi-clip passes;
  `list_agents`/`send_message` for the subagent tree; `ruflo-swarm-*` skills for formal swarms.
- **The reference swarm**: BILLOZORD (DEMIGOD) — Claude Code + Grok + DeepSeek agents, live site
  `gab-demigod-billozord.netlify.app`, Render Wall `billo-render-wall.netlify.app`.
- **Mirror/router**: `09 TOOLS, CODE & APPS/bse-mirror/` (multi-agent router: chat/gmail/notes → classify → insights).
- Fan out per-angle (probe/sync/proxy are embarrassingly parallel), then ONE director merges the cut list.

## Wire the result
- **BILLO**: register the timeline in `nle_timeline_project` (+ `nle_timeline_version`), the assets in
  `media.asset`, the cut list in `jt21_cut`-style rows, the style in `bse_knowledge`.
- **GitHub**: `billysorrrells/billo-memory` (scripts/ + schema/). Four backups: GitHub + Drive + Five Drive + one more.
- **Rules**: never delete (extras → `_SAFEKEEP/`), never stage big work on the boot volume, never render at 1080
  for AI-gen (480p drafts, ~90 credits), every render → Render Wall with its full package.

Sign off every reply: **Yes sir, captain.**
