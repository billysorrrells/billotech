# BSE DIRECTOR — Analysis: how to make the edits surgical (and better)

## Thesis
Surgical ≠ fast. Surgical = **measured grammar + script-driven cuts + a deterministic engine + a numeric QC gate.**
The BILLO OS already has all four. The director's job is to enforce the order and never let a cut ship unmeasured.

## The five pillars already in BILLO OS
1. **Measured grammar** — `_INDEX/EDIT_STYLES_MASTER.md`: 20 styles, every move has a rate-vs-chance. `derived` moves (no measurement) do NOT ship.
2. **Script-driven cut list** — `jt21_cut`: 93 beats, each `pos → act → beat → script_ref → take_id → master_key → state`. The cut follows the script, not the timeline.
3. **Sync engine** — `xcorr.py` (audio FFT cross-correlation) + `vsync.py` (lighting-signature video sync). Per-show sync law, never guessed.
4. **Laugh/beat detection** — `laughmap.py` (LAUGH vs APPLAUSE by spectral flatness) + `laughfind.py` + `skor_cut.py` (deterministic, no LLM cuts a frame).
5. **QC gate** — `promo-autopsy` (motion/energy/tempo) + `frame_pass` + ebur128. 7 failure patterns that must block a render.

## The three moves that make it BETTER (director's innovation)
1. **Cut list is the single source of truth.** Lock `jt21_cut`-style rows FIRST (beats from script), then sync/probe to find which take plays each beat, then cut. Never cut footage and back-fill a script. BAD TURKEYS already proved this: 291 takes → 93 coded beats → 397 fx_plan → a finished 7-part movie.
2. **Cross-correlate BOTH axes.** Audio xcorr is the first sync; `vsync.py` lighting-signature is the second — when they agree within tolerance the sync is locked, when they disagree that's a flag, not a guess. Confidence (peak-vs-2nd-peak) is stored, never discarded.
3. **QC is a gate, not a report.** A render that fails the numbers (motion <8 dead, first cut >3s, cuts-on-transient ≤chance, LRA <2, >−14 LUFS) does not leave the bay. The 7 failure patterns are named and each has a rebuild spec.

## Swarm dispatch (parallel the mechanical, keep ONE director)
- **Fan out** per-angle: probe / sync / proxy / transcribe are embarrassingly parallel → `workflow` (JS pipeline/parallel), `list_agents`/`send_message`, or `ruflo-swarm-*` (swarm-init / hive-mind / queen-coordinator).
- **One director merges** the cut list. Swarms do NOT vote on the cut — they produce measured candidates, the director (this skill) assembles.
- **Reference swarm**: BILLOZORD (DEMIGOD) — Claude Code + Grok + DeepSeek + `binder.cine_compile()`, live site + Render Wall. The pattern to replicate.
- **Router/mirror**: `bse-mirror` (`09 TOOLS, CODE & APPS/bse-mirror/`) — multi-agent routing over chat/gmail/notes → classify → insights.

## Wiring (where it lands)
- **BILLO**: `bse_knowledge` (this skill) · `nle_timeline_project/version` (the edit) · `media.asset` (sources) · `jt21_cut`-style rows (the cut list).
- **GitHub**: `billysorrrells/billotech` + `billo-tech` (the tool hive). Four backups: GitHub + Drive + Five Drive + one more.
- **Live**: billysorrells.com/billotech — BAD TURKEYS is the proof this method ships.

Sign off: **Yes sir, captain.**
