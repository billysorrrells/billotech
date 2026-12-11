# Billo Record Tracker

Forensic file on one song. Live: https://billysorrells.com/billotech/apps/record-tracker/

- Data lives in Billo OS (Supabase hnzekejoaamsnmtqtwie): `music.rt_tracks`, `music.rt_snapshots` (every number with time, method, grade A/B/C), `music.rt_events`.
- Public read: `select public.record_tracker('<slug>')` (RPC, anon key). Only rows with `is_public` go out.
- Hourly capture: cron `record-tracker-deezer-hourly` runs `music.rt_capture_deezer()` for every Deezer id in `rt_tracks.ids`.
- Page: `src/page.template.html` + `__DATA__` baked from the RPC (fallback when Billo OS is unreachable). Deploy with `os.publish_site_files('billysorrells.com', ...)`.
- First track: Mike Mayjor "No Chill" (ISRC USXQS2332440), slug `mike-mayjor-no-chill`.
