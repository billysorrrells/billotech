# BilloTech commercial launch / Audio engineering review — 2026-12-15

## Evidence and scope
- Live homepage text retrieved at https://billysorrells.com/billotech/ ; visual live inspection not completed. Current public page and billo-os/billotech/index.html differ, so do not overwrite production homepage from an older checkout.
- Recovered staged Soul source at blob 351014aa77baeca3bd7e1f642f742417c79f5834.
- New engine blob 348bc4f77c75180d54b002d5d94cdb91c1148b9f; SHA-256 5af89451bdec27d144359f2684b425e3677b414107036d710d2d3c989861a637.
- 22/22 Chromium synthetic offline tests at 44.1 and 48 kHz; 9 dB EQ request measured 8.914617/8.914403 dB; dry float buffer identity max error 0; seeded reverb max difference 0; mono collapse max difference 0; sample peak trim -1.0000000013 dBFS before PCM quantization. Not BS.1770 compliance.
- studio-preview.html blob 70c0efe5274290fe49534ffbc208ee5e719099fe tested in Chromium: play, wet/dry, actual meters, WAV download, two-track mix download, exact 480-sample 10 ms offset at 48k, no page errors, no 390px overflow. Browser decoding resampled input at context sample rate; final one-second mix was 44099 frames at 44100Hz. Full integrated Soul index UI not executed; no real recording auditioned.
- Stage only. No production deployment, payment activation, model downloads or user media upload.

## Market and positioning
Use a simple flagship front door: Sound (Soul), Live comedy (Laugh/Comedy Restore), Video (Clip/Cut). Show the job, open a working demo, show real examples, then offer the deeper toolkit. Keep existing visual identity: dark neutral, one lime accent, strong typography, original Billy footage, no invented accolades, no crown, no clutter. The studio preview is a working commercial UI prototype, not a replacement for the full portal.

Competitive references:
- https://www.descript.com/pricing — free tier and usage-based paid plans; Hobbyist listed $16 annual-equivalent/$24 monthly, Creator $24/$35.
- https://us.auphonic.com/pricing — two processing hours free per month.
- https://podcast.adobe.com/plans — free Enhance Speech and paid premium.
- https://www.accentize.com/dxrevive/ — local speech repair, €99 listed, seven-day trial and interactive audio comparison.
- https://izotope.com/products/rx-standard — specialized audio repair editor and DAW plugins.
These are vendor descriptions, not independent performance benchmarks.

Commercial hypothesis (not committed pricing): retain free local tools. Existing site title advertises Pro $8/month; verify actual billing and entitlements before marketing. Test paid cloud compute, saved projects, batch jobs, team collaboration, venue/creator-specific workflows, licensed integrations, support. Do not imply charges or account entitlements before backend verification. Measure first export rate, time to first successful export, repeat use, paid conversion, retention, contribution margin per processed minute.

Small homepage changes to A/B test:
1. One lead message and one primary CTA: open a working demo without signup.
2. Three flagship job cards before the full catalog; category navigation below.
3. Short original-footage case study with accurate cut/version/runtime; remove contradictory headline statistics.
4. Actual interactive audio before/after with gain match and rights-cleared clips; no generated testimonials.
5. Explicit release states, keyboard/mobile support, private local-processing label only where true.
6. Transparent free/paid comparison, signup and pricing route only after verified entitlement plumbing.
7. Separate archive and engineering architecture into linked sections rather than forcing visitors through the whole catalog.
8. Track meaningful funnel events without collecting raw audio, filenames or transcripts by default.

## Open-source implementation candidates and release gates
- Existing Billo Laugh Amplifier and NLE bridge first; compare against real same-show ground truth. Fix mono fallback, sample-rate mismatch and hidden exception behavior; never invent audience events in restoration mode.
- https://github.com/Rikorose/DeepFilterNet and https://github.com/xiph/rnnoise — compare speech enhancement on consented recordings.
- https://github.com/facebookresearch/sam-audio — evaluate prompted source separation only after access/license/hardware review.
- https://github.com/m-bain/whisperX and https://github.com/jrgillick/laughter-detection — timestamps and reaction proposals, require manual review.
- https://github.com/Signalsmith-Audio/signalsmith-stretch — pitch/time implementation candidate; inspect latency, formants and rights before integration.
- https://github.com/SamiPerttu/fundsp and https://github.com/HEnquist/rubato — Rust DSP/resampling candidates.
- https://ffmpeg.org/ffmpeg-filters.html — independent loudnorm/ebur128 reference. Validate using ITU BS.1770-5 and EBU test files before showing LUFS/true peak.
- https://www.w3.org/TR/webaudio/ — shared browser graph, AudioWorklet for RT path as needed.

## Next gates, in dependency order
A. Recover exact current Netlify output zip and original source, compare checksums to staged app. Do not overwrite current routes/presets.
B. Run integrated index UI with Playwright and real file export; run mobile, Safari, Firefox, permissions, accessibility, and long-session memory checks. Live analyser is mono downmix, not per-channel peak. Dry is unaligned to wet compressor latency; implement level/latency matched A/B separately. Offline WAV is 16-bit PCM, sample peak trim not true peak; long recordings split or worker process.
C. Add calibrated multichannel metering + offline BS.1770/true-peak, de-ess and dynamics tests, reliable playback/live vs render parity, explicit sample-rate behavior and 24-bit export.
D. Implement pitch/harmony with approved dependency and validated tests (unvoiced handling, formants, latency and artifacts). Do not turn on placeholder controls first.
E. Reuse existing Laugh Amplifier with actual same-show authorized pilot, clean dialogue/room stems, alignment/drift and confidence annotations. Extend manual mixer to verified worker APIs and editing timeline. No synthetic audience publication without consent.
F. Add session revisions, originals immutable, rights/provenance, authentication, signed private media storage and retryable worker jobs.
G. Customer beta: 5-10 consenting comics/editors, compare before/after blind, measure real export and repeat usage, test willingness to pay; then phased deployment and rollback after approval.
