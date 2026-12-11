# Billo Record Tracker

Forensic file on one song. Live: https://billysorrells.com/billotech/apps/record-tracker/

- Data lives in Billo OS (Supabase hnzekejoaamsnmtqtwie): `music.rt_tracks`, `music.rt_snapshots` (every number with time, method, grade A/B/C), `music.rt_events`.
- Public read: `select public.record_tracker('<slug>')` (RPC, anon key). Only rows with `is_public` go out.
- Hourly capture: cron `record-tracker-deezer-hourly` runs `music.rt_capture_deezer()` for every Deezer id in `rt_tracks.ids`.
- Page: `src/page.template.html` + `__DATA__` baked from the RPC (fallback when Billo OS is unreachable). Deploy with `os.publish_site_files('billysorrells.com', ...)`.
- First track: Mike Mayjor "No Chill" (ISRC USXQS2332440), slug `mike-mayjor-no-chill`.

## v2 (11 Dec 2026)
- `music.rt_watch` + `music.rt_capture_all()` (cron `record-tracker-capture-hourly`): YouTube views + likes, Spotify plays + monthly listeners, Deezer rank, read hourly from public pages. Spotify counts are only in the server HTML for tracks in the artist's popular list; others are read on demand with Firecrawl (Composio).
- Page adds: verdict cards, lift map (every release by date), engagement check (views vs likes), money check (rate/RPM/spend knobs), action board (copy-ready asks), store links, Spotify neighbors, live watch status.

## Command board (11 Dec 2026)
- Live: https://billysorrells.com/billotech/apps/record-tracker/board/
- Reads `record_tracker` + `record_tracker_network` RPCs (fallback: baked JSON). `music.rt_network` holds the audience graph (related artists, Mutants combo profile, neighbor tracks, radio cluster, places, companies).
- Panels: KPI strip, replay (window modeled with a logistic, endpoints captured), verdict feed, force-directed audience network, flow of plays, return gauge, catalog heat, places, tool arsenal.
